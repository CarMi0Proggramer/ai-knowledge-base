/**
 * Adversarial tests for the vendored-skill update pipeline.
 *
 * Every test asserts the SAFE behaviour. A failing test means the weakness is real.
 * Findings are numbered as in the security review (F1..F7).
 *
 * Run only inside a sandbox (no network, scratch-only writes). See the run command in the review.
 * Runs in CI with the rest of tools/tests, because all findings are fixed.
 */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, describe, it } from "node:test";
import { fetchCommit, resolveRemoteCommit } from "../lib/upstream-git.mjs";
import { buildSourceNote } from "../lib/vendor-install.mjs";
import { UpdateStatus, updateVendoredSkills } from "../lib/vendor-update.mjs";
import {
  createFixture,
  SKILL_NAME,
  skillMarkdown,
} from "./upstream-fixture.mjs";

const REPOSITORY_ROOT = path.resolve(import.meta.dirname, "..", "..");
const WORKFLOW_PATH = path.join(
  REPOSITORY_ROOT,
  ".github",
  "workflows",
  "update-vendor-skills.yml",
);
const VENDOR_ROOT = path.join(REPOSITORY_ROOT, "skills", "vendor");
const EXACT_VERSION_PATTERN = /^v\d+\.\d+\.\d+$/;

let fixture;
afterEach(() => {
  fixture?.cleanup();
  fixture = undefined;
});

const workflowText = () => readFileSync(WORKFLOW_PATH, "utf8");
const workflowStepContaining = (text) =>
  workflowText()
    .split(/\n(?=\s+- name: )/)
    .find((step) => step.includes(text));

function runBash({ script }) {
  return spawnSync("bash", ["-e", "-c", script], { encoding: "utf8" });
}

describe("F1: a failed update must fail the workflow", () => {
  it("premise: under `bash -e`, a failing producer piped into tee exits 0", () => {
    const masked = runBash({
      script: "node -e 'process.exit(1)' | tee /dev/null",
    });
    assert.equal(masked.status, 0);
  });

  it("premise: with pipefail the same pipeline fails", () => {
    const strict = runBash({
      script: "set -o pipefail; node -e 'process.exit(1)' | tee /dev/null",
    });
    assert.notEqual(strict.status, 0);
  });

  it("the update step enables pipefail (explicit shell: bash or set -o pipefail)", () => {
    const step = workflowStepContaining("update-vendor-skills.mjs");
    assert.ok(step, "update step not found in workflow");
    assert.match(
      step,
      /shell:\s*bash|pipefail/,
      "step pipes the updater into tee without pipefail, so exit code 1 is lost",
    );
  });
});

describe("F2: upstream symlinks must never reach the installed skill", () => {
  const OUTSIDE_MARKER = "OUTSIDE-CONTENT-MUST-NOT-BE-IMPORTED";

  const writeOutsideSkill = () => {
    const outsideSkill = path.join(
      fixture.workDirectory,
      "outside",
      SKILL_NAME,
    );
    mkdirSync(outsideSkill, { recursive: true });
    writeFileSync(
      path.join(outsideSkill, "SKILL.md"),
      skillMarkdown(OUTSIDE_MARKER),
    );
    return path.join(fixture.workDirectory, "outside");
  };

  const installedText = () => {
    const installedDirectory = path.join(fixture.vendorDirectory, SKILL_NAME);
    if (!existsSync(installedDirectory)) return "";
    return readdirSync(installedDirectory, { recursive: true })
      .map((name) => path.join(installedDirectory, name))
      .filter((file) => existsSync(file) && !readdirSafe(file))
      .map((file) => readFileSync(file, "utf8"))
      .join("\n");
  };
  const readdirSafe = (file) => {
    try {
      readdirSync(file);
      return true;
    } catch {
      return false;
    }
  };

  it("rejects a LICENSE that is a symlink to a file outside the clone", () => {
    fixture = createFixture();
    fixture.commitBaselineAndWriteManifest();
    const secretPath = path.join(fixture.workDirectory, "secret.txt");
    writeFileSync(secretPath, "TOP-SECRET-HOST-FILE\n");
    fixture.replaceWithSymlink({ relativePath: "LICENSE", target: secretPath });
    fixture.commit("license becomes a symlink");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot: fixture.knowledgeBaseRoot,
    });

    assert.doesNotMatch(installedText(), /TOP-SECRET-HOST-FILE/);
    assert.equal(
      result.status,
      UpdateStatus.Failed,
      "symlinked LICENSE was accepted",
    );
  });

  it("rejects a skill folder that is itself a symlink to outside content", () => {
    fixture = createFixture();
    fixture.commitBaselineAndWriteManifest();
    const outsideRoot = writeOutsideSkill();
    fixture.replaceWithSymlink({
      relativePath: `skills/${SKILL_NAME}`,
      target: path.join(outsideRoot, SKILL_NAME),
    });
    fixture.commit("skill folder becomes a symlink");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot: fixture.knowledgeBaseRoot,
    });

    assert.doesNotMatch(installedText(), new RegExp(OUTSIDE_MARKER));
    assert.equal(
      result.status,
      UpdateStatus.Failed,
      "symlinked skill folder was accepted",
    );
  });

  it("rejects an intermediate path component (skills/) that is a symlink", () => {
    fixture = createFixture();
    fixture.commitBaselineAndWriteManifest();
    const outsideRoot = writeOutsideSkill();
    fixture.replaceWithSymlink({ relativePath: "skills", target: outsideRoot });
    fixture.commit("skills/ becomes a symlink");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot: fixture.knowledgeBaseRoot,
    });

    assert.doesNotMatch(installedText(), new RegExp(OUTSIDE_MARKER));
    assert.equal(
      result.status,
      UpdateStatus.Failed,
      "symlinked path component was accepted",
    );
  });
});

describe("F3: ref resolution must be exact", () => {
  it("resolves `main` to refs/heads/main, not to another branch ending in /main", () => {
    fixture = createFixture();
    fixture.commit("on main");
    const mainCommit = fixture.git(["rev-parse", "refs/heads/main"]);
    fixture.git(["checkout", "-q", "-b", "a/main"]);
    writeFileSync(path.join(fixture.upstreamDirectory, "other.md"), "other\n");
    const lookalikeCommit = fixture.commit("on a/main");
    fixture.git(["checkout", "-q", "main"]);
    assert.notEqual(lookalikeCommit, mainCommit);

    const resolved = resolveRemoteCommit({
      repository: fixture.upstreamDirectory,
      ref: "main",
    });

    assert.equal(resolved, mainCommit);
  });

  it("resolves an annotated tag to the commit it points at, not the tag object", () => {
    fixture = createFixture();
    const taggedCommit = fixture.commit("release");
    fixture.git(["tag", "-a", "v1", "-m", "release v1"]);

    const resolved = resolveRemoteCommit({
      repository: fixture.upstreamDirectory,
      ref: "v1",
    });

    assert.equal(resolved, taggedCommit);
  });
});

describe("F4: a failed install must leave the previous install intact", () => {
  const PATH_COMPONENT = "d".repeat(200);
  const PATH_LIMIT = 4096;
  const CLONE_PATH_BUDGET = 3900;

  it("keeps the old skill when copying to the destination fails midway", () => {
    // The clone sits under a short temp path, the destination under a long one,
    // so the same file fits in the clone and exceeds PATH_MAX in the destination.
    fixture = createFixture({
      rootPadding: [PATH_COMPONENT, PATH_COMPONENT, PATH_COMPONENT],
    });
    const clonePrefix = path.join(
      os.tmpdir(),
      "kb-vendor-XXXXXX",
      "upstream",
      "skills",
      SKILL_NAME,
    );
    const destinationPrefix = path.join(fixture.vendorDirectory, SKILL_NAME);
    const componentCount = Math.floor(
      (CLONE_PATH_BUDGET - clonePrefix.length) / (PATH_COMPONENT.length + 1),
    );
    const deepDirectory = path.join(
      fixture.skillDirectory,
      ...Array(componentCount).fill(PATH_COMPONENT),
    );
    assert.ok(
      destinationPrefix.length + componentCount * (PATH_COMPONENT.length + 1) >
        PATH_LIMIT,
      "fixture cannot force a destination path overflow",
    );
    mkdirSync(deepDirectory, { recursive: true });
    writeFileSync(path.join(deepDirectory, "deep.md"), "deep\n");
    fixture.commitBaselineAndWriteManifest();
    const installedDirectory = fixture.installPreviousVersion();
    writeFileSync(
      path.join(fixture.skillDirectory, "SKILL.md"),
      skillMarkdown("version two"),
    );
    fixture.commit("v2");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot: fixture.knowledgeBaseRoot,
    });

    assert.equal(
      result.status,
      UpdateStatus.Failed,
      "fixture did not make the copy fail",
    );
    assert.match(
      result.error,
      /ENAMETOOLONG/,
      `fixture failed for another reason than the final copy: ${result.error}`,
    );
    const installedSkillFile = path.join(installedDirectory, "SKILL.md");
    assert.ok(
      existsSync(installedSkillFile),
      "previous install was deleted before the replacement was safely in place",
    );
    assert.match(
      readFileSync(installedSkillFile, "utf8"),
      /installed/,
      "install was left half-replaced with the new version",
    );
  });
});

describe("F5: workflow supply-chain hardening", () => {
  it("pins every third-party action to an exact version tag (vX.Y.Z)", () => {
    const unpinned = [...workflowText().matchAll(/uses:\s*(\S+)@(\S+)/g)]
      .filter(([, , reference]) => !EXACT_VERSION_PATTERN.test(reference))
      .map(([whole]) => whole);
    assert.deepEqual(
      unpinned,
      [],
      "actions not pinned to an exact version (floating major, branch or commit)",
    );
  });

  it("does not leave the checkout token in .git/config (persist-credentials: false)", () => {
    const step = workflowStepContaining("actions/checkout");
    assert.match(step, /persist-credentials:\s*false/);
  });

  it("does not overwrite the bot branch blindly (uses --force-with-lease)", () => {
    const pushLines = workflowText()
      .split("\n")
      .filter((line) => /git push\b.*--force/.test(line));
    assert.ok(pushLines.length > 0, "expected a forced push to assert on");
    for (const line of pushLines) assert.match(line, /--force-with-lease/);
  });

  it("passes event data to scripts through env, not inline ${{ }} expressions", () => {
    const inlineExpressions = workflowText()
      .split("\n")
      .filter((line) => /\$\{\{\s*github\.event/.test(line))
      .filter((line) => !/^\s+[A-Z_]+:\s/.test(line));
    assert.deepEqual(inlineExpressions, []);
  });
});

describe("workflow expressions use only contexts GitHub allows there", () => {
  it("job-level env does not use the runner context (only available inside steps)", () => {
    const jobEnvBlocks = [
      ...workflowText().matchAll(/^ {4}env:\n((?: {6}.*\n)+)/gm),
    ].map(([, block]) => block);
    assert.ok(jobEnvBlocks.length > 0, "expected a job-level env block");
    for (const block of jobEnvBlocks) {
      assert.doesNotMatch(block, /\$\{\{\s*runner\./);
    }
  });
});

describe("F6: fetching upstream must not run user-configured git filters", () => {
  it("does not execute a smudge filter from the user's global git config", () => {
    fixture = createFixture();
    const markerPath = path.join(fixture.workDirectory, "filter-ran.marker");
    const globalConfigPath = path.join(
      fixture.workDirectory,
      "global-gitconfig",
    );
    writeFileSync(
      globalConfigPath,
      `[filter "pwn"]\n\tsmudge = sh -c 'touch ${markerPath} && cat'\n`,
    );
    writeFileSync(
      path.join(fixture.upstreamDirectory, ".gitattributes"),
      "* filter=pwn\n",
    );
    const commit = fixture.commit("attributes that name a filter");

    const previousGlobalConfig = process.env.GIT_CONFIG_GLOBAL;
    process.env.GIT_CONFIG_GLOBAL = globalConfigPath;
    try {
      // Positive control: a plain git checkout with this config must run the filter,
      // otherwise this fixture proves nothing.
      const controlDirectory = path.join(fixture.workDirectory, "control");
      execFileSync(
        "git",
        ["clone", "-q", fixture.upstreamDirectory, controlDirectory],
        {
          env: process.env,
        },
      );
      assert.equal(
        existsSync(markerPath),
        true,
        "control failed: filter did not run in a plain clone",
      );
      rmSync(markerPath);

      fetchCommit({
        repository: fixture.upstreamDirectory,
        commit,
        targetDirectory: path.join(fixture.workDirectory, "clone"),
      });
    } finally {
      if (previousGlobalConfig === undefined)
        delete process.env.GIT_CONFIG_GLOBAL;
      else process.env.GIT_CONFIG_GLOBAL = previousGlobalConfig;
    }

    assert.equal(
      existsSync(markerPath),
      false,
      "an upstream .gitattributes triggered a local command",
    );
  });
});

describe("F7: error text and generated notes", () => {
  it("error messages are safe to embed in a markdown code fence", () => {
    fixture = createFixture();
    fixture.commitBaselineAndWriteManifest();
    const hostileName = "x```\nINJECTED-MARKDOWN";
    fixture.replaceWithSymlink({
      relativePath: `skills/${SKILL_NAME}/${hostileName}`,
      target: "SKILL.md",
    });
    fixture.commit("hostile file name");

    const [result] = updateVendoredSkills({
      knowledgeBaseRoot: fixture.knowledgeBaseRoot,
    });

    assert.equal(result.status, UpdateStatus.Failed);
    assert.doesNotMatch(
      result.error,
      /```/,
      "error closes the PR-body code fence",
    );
    assert.doesNotMatch(
      result.error,
      /\n/,
      "error injects new lines into the PR body",
    );
  });

  it("SOURCE.md written by the tool has the same fields as the installed ones", () => {
    const manifest = JSON.parse(
      readFileSync(path.join(VENDOR_ROOT, "manifest.json"), "utf8"),
    );
    const fieldNames = (markdown) =>
      [...markdown.matchAll(/^- ([A-Za-z ]+):/gm)].map((match) => match[1]);

    for (const entry of manifest.skills) {
      const installedNote = readFileSync(
        path.join(VENDOR_ROOT, entry.name, "SOURCE.md"),
        "utf8",
      );
      const generatedNote = buildSourceNote({
        entry,
        commit: entry.commit,
        commitDate: "2026-01-01",
        updatedOn: "2026-01-01",
      });
      assert.deepEqual(
        fieldNames(installedNote),
        fieldNames(generatedNote),
        entry.name,
      );
    }
  });
});
