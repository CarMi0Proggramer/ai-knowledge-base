import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { validateSkillDirectory } from "../../checks/lib/skill-validation.mjs";
import { replaceDirectory } from "./atomic-replace.mjs";
import { assertNoSymlinkInPath } from "./safe-path.mjs";

const MAX_FILE_COUNT = 500;
const MAX_FILE_BYTES = 2 * 1024 * 1024;

export function assertSafeTree({ directory }) {
  let fileCount = 0;

  const visit = (currentDirectory) => {
    for (const directoryEntry of readdirSync(currentDirectory)) {
      const entryPath = path.join(currentDirectory, directoryEntry);
      const entryStats = lstatSync(entryPath);
      if (entryStats.isSymbolicLink()) {
        throw new Error(`Symbolic link not allowed: ${entryPath}`);
      }

      if (entryStats.isDirectory()) {
        visit(entryPath);
        continue;
      }

      fileCount += 1;
      if (fileCount > MAX_FILE_COUNT) {
        throw new Error(`More than ${MAX_FILE_COUNT} files`);
      }

      if (entryStats.size > MAX_FILE_BYTES) {
        throw new Error(`File larger than 2 MB: ${entryPath}`);
      }
    }
  };

  visit(directory);
}

export function buildSourceNote({ entry, commit, commitDate, updatedOn }) {
  return `# Source

- Upstream: ${entry.repository}
- Path: \`${entry.path}\`
- Commit: \`${commit}\` (${commitDate})
- License: ${entry.license} (see \`LICENSE\`)
- Updated: ${updatedOn}
- Local modifications: none. Only \`LICENSE\` (copied from \`${entry.licensePath}\`) and this file were added.

This folder is managed by \`tools/update-vendor-skills.mjs\` from \`manifest.json\`. Do not edit upstream files here.
`;
}

/**
 * Builds the skill in a staging folder, validates it, and only then replaces the destination.
 * A failure leaves the existing skill untouched.
 */
export function installVendoredSkill({
  fetchedRepositoryDirectory,
  entry,
  commit,
  commitDate,
  destinationDirectory,
  stagingRoot,
  updatedOn,
}) {
  assertNoSymlinkInPath({
    rootDirectory: fetchedRepositoryDirectory,
    relativePath: entry.path,
    expectedType: "directory",
  });
  assertNoSymlinkInPath({
    rootDirectory: fetchedRepositoryDirectory,
    relativePath: entry.licensePath,
    expectedType: "file",
  });

  const upstreamSkillDirectory = path.join(
    fetchedRepositoryDirectory,
    entry.path,
  );

  const upstreamLicensePath = path.join(
    fetchedRepositoryDirectory,
    entry.licensePath,
  );

  if (!existsSync(path.join(upstreamSkillDirectory, "SKILL.md"))) {
    throw new Error(
      `${entry.name}: no SKILL.md at "${entry.path}" in upstream`,
    );
  }

  if (!existsSync(upstreamLicensePath)) {
    throw new Error(
      `${entry.name}: no license file at "${entry.licensePath}" in upstream`,
    );
  }

  assertSafeTree({ directory: upstreamSkillDirectory });

  const stagingDirectory = path.join(stagingRoot, entry.name);
  mkdirSync(stagingRoot, { recursive: true });
  rmSync(stagingDirectory, { recursive: true, force: true });
  cpSync(upstreamSkillDirectory, stagingDirectory, {
    recursive: true,
    dereference: false,
  });
  cpSync(upstreamLicensePath, path.join(stagingDirectory, "LICENSE"));
  writeFileSync(
    path.join(stagingDirectory, "SOURCE.md"),
    buildSourceNote({ entry, commit, commitDate, updatedOn }),
  );

  const validationProblems = validateSkillDirectory({
    skillDirectory: stagingDirectory,
  });

  if (validationProblems.length > 0) {
    throw new Error(
      `${entry.name}: upstream skill is invalid:\n  ${validationProblems.join("\n  ")}`,
    );
  }

  replaceDirectory({
    sourceDirectory: stagingDirectory,
    destinationDirectory,
  });
}
