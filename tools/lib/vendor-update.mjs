import { mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fetchCommit, resolveRemoteCommit } from "./upstream-git.mjs";
import { installVendoredSkill } from "./vendor-install.mjs";
import { readManifest, writeManifest } from "./vendor-manifest.mjs";

export const UpdateStatus = {
  UpToDate: "up-to-date",
  Outdated: "outdated",
  Updated: "updated",
  Failed: "failed",
};

const MAX_ERROR_LENGTH = 500;

/**
 * Error text can contain upstream-controlled values such as file names. It ends up in a markdown
 * code fence in the pull request, so keep it to one line and remove backticks.
 */
function toSafeSingleLine(message) {
  return message
    .replace(/[\u0000-\u001f\u007f]+/g, " ")
    .replace(/`/g, "'")
    .slice(0, MAX_ERROR_LENGTH);
}

function updateOneSkill({ entry, vendorDirectory, checkOnly, updatedOn }) {
  const remoteCommit = resolveRemoteCommit({
    repository: entry.repository,
    ref: entry.ref,
  });

  const result = { name: entry.name, from: entry.commit, to: remoteCommit };

  if (remoteCommit === entry.commit) {
    return { ...result, status: UpdateStatus.UpToDate };
  }

  if (checkOnly) {
    return { ...result, status: UpdateStatus.Outdated };
  }

  const workDirectory = mkdtempSync(path.join(os.tmpdir(), "kb-vendor-"));
  try {
    const fetchedRepositoryDirectory = path.join(workDirectory, "upstream");
    const commitDate = fetchCommit({
      repository: entry.repository,
      commit: remoteCommit,
      targetDirectory: fetchedRepositoryDirectory,
    });

    installVendoredSkill({
      fetchedRepositoryDirectory,
      entry,
      commit: remoteCommit,
      commitDate,
      destinationDirectory: path.join(vendorDirectory, entry.name),
      stagingRoot: path.join(workDirectory, "staging"),
      updatedOn,
    });
  } finally {
    rmSync(workDirectory, { recursive: true, force: true });
  }
  return { ...result, status: UpdateStatus.Updated };
}

/**
 * Updates every vendored skill listed in `skills/vendor/manifest.json` to its upstream commit.
 * With `checkOnly`, it reports what is outdated and changes nothing.
 * One failing skill does not stop the others. Failures come back with an `error` message.
 */
export function updateVendoredSkills({
  knowledgeBaseRoot,
  onlyName = null,
  checkOnly = false,
  updatedOn = new Date().toISOString().slice(0, 10),
}) {
  const vendorDirectory = path.join(knowledgeBaseRoot, "skills", "vendor");
  const manifestPath = path.join(vendorDirectory, "manifest.json");
  const manifest = readManifest({ manifestPath });
  const selectedEntries = manifest.skills.filter(
    (entry) => onlyName === null || entry.name === onlyName,
  );

  if (onlyName !== null && selectedEntries.length === 0) {
    throw new Error(`No vendored skill named "${onlyName}" in manifest.json`);
  }

  const results = [];
  for (const entry of selectedEntries) {
    try {
      const result = updateOneSkill({
        entry,
        vendorDirectory,
        checkOnly,
        updatedOn,
      });

      if (result.status === UpdateStatus.Updated) {
        entry.commit = result.to;
      }

      results.push(result);
    } catch (updateError) {
      results.push({
        name: entry.name,
        from: entry.commit,
        to: null,
        status: UpdateStatus.Failed,
        error: toSafeSingleLine(updateError.message),
      });
    }
  }

  if (results.some((result) => result.status === UpdateStatus.Updated)) {
    writeManifest({ manifestPath, manifest });
  }

  return results;
}
