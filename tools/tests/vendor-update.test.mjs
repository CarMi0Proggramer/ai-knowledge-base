import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import { validateManifestEntry } from "../lib/vendor-manifest.mjs";
import { UpdateStatus, updateVendoredSkills } from "../lib/vendor-update.mjs";

const FAKE_REPOSITORY_URL = "https://example.test/demo";
const SKILL_NAME = "demo-skill";

const validEntry = {
  name: SKILL_NAME,
  repository: FAKE_REPOSITORY_URL,
  ref: "HEAD",
  path: `skills/${SKILL_NAME}`,
  licensePath: "LICENSE",
  license: "MIT",
  commit: "a".repeat(40),
};

const skillMarkdown = (body) =>
  `---\nname: ${SKILL_NAME}\ndescription: Demo skill for tests.\n---\n${body}\n`;

describe("validateManifestEntry", () => {
  it("accepts a valid entry", () => {
    assert.doesNotThrow(() => validateManifestEntry(validEntry));
  });

  it("rejects non-https repositories", () => {
    assert.throws(
      () => validateManifestEntry({ ...validEntry, repository: "/tmp/local" }),
      /https/,
    );
    assert.throws(
      () =>
        validateManifestEntry({
          ...validEntry,
          repository: "git@github.com:a/b.git",
        }),
      /https/,
    );
  });

  it("rejects path traversal and absolute paths", () => {
    assert.throws(
      () => validateManifestEntry({ ...validEntry, path: "../outside" }),
      /inside the repository/,
    );
    assert.throws(
      () =>
        validateManifestEntry({ ...validEntry, licensePath: "/etc/passwd" }),
      /inside the repository/,
    );
  });

  it("rejects names that could escape the vendor folder", () => {
    assert.throws(
      () => validateManifestEntry({ ...validEntry, name: "../evil" }),
      /kebab-case/,
    );
  });

  it("rejects refs that look like git options", () => {
    assert.throws(
      () => validateManifestEntry({ ...validEntry, ref: "--upload-pack=evil" }),
      /git ref/,
    );
  });

  it("rejects short commit hashes", () => {
    assert.throws(
      () => validateManifestEntry({ ...validEntry, commit: "abc123" }),
      /40-character/,
    );
  });
});

describe("updateVendoredSkills", () => {
  let workDirectory;
  let upstreamDirectory;
  let knowledgeBaseRoot;
  let vendorDirectory;
  let previousEnvironment;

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
        ...gitArguments,
      ],
      { cwd: upstreamDirectory, encoding: "utf8" },
    ).trim();

  const commitUpstream = (message) => {
    git(["add", "-A"]);
    git(["commit", "-q", "-m", message]);
    return git(["rev-parse", "HEAD"]);
  };

  const writeManifest = (commit) => {
    writeFileSync(
      path.join(vendorDirectory, "manifest.json"),
      JSON.stringify({ skills: [{ ...validEntry, commit }] }),
    );
  };

  beforeEach(() => {
    workDirectory = mkdtempSync(path.join(os.tmpdir(), "kb-vendor-test-"));
    upstreamDirectory = path.join(workDirectory, "upstream");
    knowledgeBaseRoot = path.join(workDirectory, "kb");
    vendorDirectory = path.join(knowledgeBaseRoot, "skills", "vendor");
    mkdirSync(path.join(upstreamDirectory, "skills", SKILL_NAME), {
      recursive: true,
    });
    mkdirSync(vendorDirectory, { recursive: true });
    git(["init", "-q"]);
    writeFileSync(path.join(upstreamDirectory, "LICENSE"), "MIT License\n");
    writeFileSync(
      path.join(upstreamDirectory, "skills", SKILL_NAME, "SKILL.md"),
      skillMarkdown("version one"),
    );
    writeFileSync(
      path.join(upstreamDirectory, "skills", SKILL_NAME, "old.md"),
      "stale\n",
    );

    previousEnvironment = {
      count: process.env.GIT_CONFIG_COUNT,
      key: process.env.GIT_CONFIG_KEY_0,
      value: process.env.GIT_CONFIG_VALUE_0,
    };
    // Maps the fake https URL to the local upstream repository, so no network is used.
    process.env.GIT_CONFIG_COUNT = "1";
    process.env.GIT_CONFIG_KEY_0 = `url.${upstreamDirectory}.insteadOf`;
    process.env.GIT_CONFIG_VALUE_0 = FAKE_REPOSITORY_URL;
  });

  afterEach(() => {
    for (const [variableName, savedValue] of [
      ["GIT_CONFIG_COUNT", previousEnvironment.count],
      ["GIT_CONFIG_KEY_0", previousEnvironment.key],
      ["GIT_CONFIG_VALUE_0", previousEnvironment.value],
    ]) {
      if (savedValue === undefined) delete process.env[variableName];
      else process.env[variableName] = savedValue;
    }
    rmSync(workDirectory, { recursive: true, force: true });
  });

  it("reports up to date when the commit has not changed", () => {
    const firstCommit = commitUpstream("v1");
    writeManifest(firstCommit);
    const [result] = updateVendoredSkills({ knowledgeBaseRoot });
    assert.equal(result.status, UpdateStatus.UpToDate);
  });

  it("reports outdated without changing anything in check mode", () => {
    const firstCommit = commitUpstream("v1");
    writeManifest(firstCommit);
    writeFileSync(
      path.join(upstreamDirectory, "skills", SKILL_NAME, "SKILL.md"),
      skillMarkdown("version two"),
    );
    const secondCommit = commitUpstream("v2");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot,
      checkOnly: true,
    });

    assert.equal(result.status, UpdateStatus.Outdated);
    assert.equal(result.to, secondCommit);
    assert.equal(existsSync(path.join(vendorDirectory, SKILL_NAME)), false);
    assert.match(
      readFileSync(path.join(vendorDirectory, "manifest.json"), "utf8"),
      new RegExp(firstCommit),
    );
  });

  it("replaces the skill, removes stale files and records the new commit", () => {
    const firstCommit = commitUpstream("v1");
    writeManifest(firstCommit);
    mkdirSync(path.join(vendorDirectory, SKILL_NAME));
    writeFileSync(
      path.join(vendorDirectory, SKILL_NAME, "leftover.md"),
      "from an older install\n",
    );
    git(["rm", "-q", "skills/demo-skill/old.md"]);
    writeFileSync(
      path.join(upstreamDirectory, "skills", SKILL_NAME, "SKILL.md"),
      skillMarkdown("version two"),
    );
    const secondCommit = commitUpstream("v2");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot,
      updatedOn: "2026-01-01",
    });

    const installedDirectory = path.join(vendorDirectory, SKILL_NAME);
    assert.equal(result.status, UpdateStatus.Updated);
    assert.match(
      readFileSync(path.join(installedDirectory, "SKILL.md"), "utf8"),
      /version two/,
    );
    assert.equal(
      existsSync(path.join(installedDirectory, "leftover.md")),
      false,
    );
    assert.equal(existsSync(path.join(installedDirectory, "old.md")), false);
    assert.equal(
      readFileSync(path.join(installedDirectory, "LICENSE"), "utf8"),
      "MIT License\n",
    );
    assert.match(
      readFileSync(path.join(installedDirectory, "SOURCE.md"), "utf8"),
      new RegExp(secondCommit),
    );
    const manifest = JSON.parse(
      readFileSync(path.join(vendorDirectory, "manifest.json"), "utf8"),
    );
    assert.equal(manifest.skills[0].commit, secondCommit);
  });

  it("rejects an upstream skill with a symbolic link and keeps the current install", () => {
    const firstCommit = commitUpstream("v1");
    writeManifest(firstCommit);
    mkdirSync(path.join(vendorDirectory, SKILL_NAME));
    writeFileSync(
      path.join(vendorDirectory, SKILL_NAME, "SKILL.md"),
      skillMarkdown("installed"),
    );
    symlinkSync(
      "/etc/passwd",
      path.join(upstreamDirectory, "skills", SKILL_NAME, "link.md"),
    );
    commitUpstream("v2 with symlink");

    const [result] = updateVendoredSkills({ knowledgeBaseRoot });

    assert.equal(result.status, UpdateStatus.Failed);
    assert.match(result.error, /Symbolic link/);
    assert.match(
      readFileSync(path.join(vendorDirectory, SKILL_NAME, "SKILL.md"), "utf8"),
      /installed/,
    );
    const manifest = JSON.parse(
      readFileSync(path.join(vendorDirectory, "manifest.json"), "utf8"),
    );
    assert.equal(manifest.skills[0].commit, firstCommit);
  });

  it("rejects an upstream skill whose name differs from the manifest", () => {
    const firstCommit = commitUpstream("v1");
    writeManifest(firstCommit);
    writeFileSync(
      path.join(upstreamDirectory, "skills", SKILL_NAME, "SKILL.md"),
      "---\nname: other-name\ndescription: Renamed.\n---\n",
    );
    commitUpstream("v2 renamed");

    const [result] = updateVendoredSkills({ knowledgeBaseRoot });

    assert.equal(result.status, UpdateStatus.Failed);
    assert.match(result.error, /must match the folder name/);
  });

  it("fails clearly when --only names an unknown skill", () => {
    writeManifest(commitUpstream("v1"));
    assert.throws(
      () => updateVendoredSkills({ knowledgeBaseRoot, onlyName: "missing" }),
      /No vendored skill named/,
    );
  });
});
