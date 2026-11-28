import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";

export const FAKE_REPOSITORY_URL = "https://example.test/demo";
export const SKILL_NAME = "demo-skill";

export const skillMarkdown = (body) =>
  `---\nname: ${SKILL_NAME}\ndescription: Demo skill for tests.\n---\n${body}\n`;

const ENVIRONMENT_KEYS = [
  "GIT_CONFIG_COUNT",
  "GIT_CONFIG_KEY_0",
  "GIT_CONFIG_VALUE_0",
];

/**
 * A local "upstream" git repository plus a knowledge-base folder, all inside a temp directory.
 * The fake https URL is mapped to the local repository, so no network is used.
 */
export function createFixture({ rootPadding = [] } = {}) {
  const workDirectory = mkdtempSync(path.join(os.tmpdir(), "kb-adversarial-"));
  const upstreamDirectory = path.join(workDirectory, "upstream");
  const knowledgeBaseRoot = path.join(workDirectory, "kb", ...rootPadding);
  const vendorDirectory = path.join(knowledgeBaseRoot, "skills", "vendor");
  const skillDirectory = path.join(upstreamDirectory, "skills", SKILL_NAME);
  const savedEnvironment = Object.fromEntries(
    ENVIRONMENT_KEYS.map((key) => [key, process.env[key]]),
  );

  mkdirSync(skillDirectory, { recursive: true });
  mkdirSync(vendorDirectory, { recursive: true });

  const git = (gitArguments) =>
    execFileSync(
      "git",
      [
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.test",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "tag.gpgsign=false",
        ...gitArguments,
      ],
      { cwd: upstreamDirectory, encoding: "utf8" },
    ).trim();

  git(["init", "-q", "-b", "main"]);
  writeFileSync(path.join(upstreamDirectory, "LICENSE"), "MIT License\n");
  writeFileSync(
    path.join(skillDirectory, "SKILL.md"),
    skillMarkdown("version one"),
  );

  process.env.GIT_CONFIG_COUNT = "1";
  process.env.GIT_CONFIG_KEY_0 = `url.${upstreamDirectory}.insteadOf`;
  process.env.GIT_CONFIG_VALUE_0 = FAKE_REPOSITORY_URL;

  const commit = (message) => {
    git(["add", "-A"]);
    git(["commit", "-q", "-m", message]);
    return git(["rev-parse", "HEAD"]);
  };

  return {
    workDirectory,
    upstreamDirectory,
    skillDirectory,
    knowledgeBaseRoot,
    vendorDirectory,
    git,
    commit,
    /** Commits the upstream as it is now and points the manifest at that commit. */
    commitBaselineAndWriteManifest() {
      const baselineCommit = commit("baseline");
      writeFileSync(
        path.join(vendorDirectory, "manifest.json"),
        JSON.stringify({
          skills: [
            {
              name: SKILL_NAME,
              repository: FAKE_REPOSITORY_URL,
              ref: "HEAD",
              path: `skills/${SKILL_NAME}`,
              licensePath: "LICENSE",
              license: "MIT",
              commit: baselineCommit,
            },
          ],
        }),
      );
      return baselineCommit;
    },
    /** Simulates an earlier, trusted install of the skill. */
    installPreviousVersion() {
      const installedDirectory = path.join(vendorDirectory, SKILL_NAME);
      mkdirSync(installedDirectory, { recursive: true });
      writeFileSync(
        path.join(installedDirectory, "SKILL.md"),
        skillMarkdown("installed"),
      );
      return installedDirectory;
    },
    readManifestCommit() {
      const manifest = JSON.parse(
        readFileSync(path.join(vendorDirectory, "manifest.json"), "utf8"),
      );
      return manifest.skills[0].commit;
    },
    replaceWithSymlink({ relativePath, target }) {
      git(["rm", "-rq", "--ignore-unmatch", relativePath]);
      const absolutePath = path.join(upstreamDirectory, relativePath);
      rmSync(absolutePath, { recursive: true, force: true });
      mkdirSync(path.dirname(absolutePath), { recursive: true });
      symlinkSync(target, absolutePath);
    },
    cleanup() {
      for (const key of ENVIRONMENT_KEYS) {
        if (savedEnvironment[key] === undefined) delete process.env[key];
        else process.env[key] = savedEnvironment[key];
      }
      rmSync(workDirectory, { recursive: true, force: true });
    },
  };
}
