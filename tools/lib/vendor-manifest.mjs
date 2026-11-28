import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const SKILL_NAME_PATTERN = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const REF_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._/-]*$|^HEAD$/;
const COMMIT_PATTERN = /^[0-9a-f]{40}$/;

function assertRelativeInsidePath({ value, field, skillName }) {
  const normalizedPath = path.posix.normalize(value);
  if (
    path.posix.isAbsolute(normalizedPath) ||
    normalizedPath === ".." ||
    normalizedPath.startsWith("../")
  ) {
    throw new Error(
      `${skillName}: "${field}" must be a relative path inside the repository`,
    );
  }
}

export function validateManifestEntry(entry) {
  const skillName = entry?.name ?? "<unnamed>";
  if (typeof entry?.name !== "string" || !SKILL_NAME_PATTERN.test(entry.name)) {
    throw new Error(`${skillName}: "name" must be lowercase kebab-case`);
  }

  if (
    typeof entry.repository !== "string" ||
    !entry.repository.startsWith("https://")
  ) {
    throw new Error(`${skillName}: "repository" must be an https:// URL`);
  }

  if (typeof entry.ref !== "string" || !REF_PATTERN.test(entry.ref)) {
    throw new Error(`${skillName}: "ref" is not a valid git ref`);
  }

  if (typeof entry.path !== "string")
    throw new Error(`${skillName}: "path" is required`);

  assertRelativeInsidePath({ value: entry.path, field: "path", skillName });

  if (typeof entry.licensePath !== "string")
    throw new Error(`${skillName}: "licensePath" is required`);

  assertRelativeInsidePath({
    value: entry.licensePath,
    field: "licensePath",
    skillName,
  });

  if (typeof entry.license !== "string" || entry.license.length === 0) {
    throw new Error(`${skillName}: "license" is required`);
  }

  if (typeof entry.commit !== "string" || !COMMIT_PATTERN.test(entry.commit)) {
    throw new Error(`${skillName}: "commit" must be a full 40-character hash`);
  }
}

export function readManifest({ manifestPath }) {
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
  if (!Array.isArray(manifest.skills)) {
    throw new Error('manifest.json must contain a "skills" array');
  }

  const seenNames = new Set();
  for (const entry of manifest.skills) {
    validateManifestEntry(entry);

    if (seenNames.has(entry.name)) {
      throw new Error(`${entry.name}: duplicated in manifest`);
    }

    seenNames.add(entry.name);
  }

  return manifest;
}

export function writeManifest({ manifestPath, manifest }) {
  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
}
