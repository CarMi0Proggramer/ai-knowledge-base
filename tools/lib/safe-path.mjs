import { lstatSync } from "node:fs";
import path from "node:path";

/**
 * Walks `relativePath` below `rootDirectory` one component at a time and rejects any symbolic link.
 * A missing component stops the walk without error, so callers can report "not found" themselves.
 * `expectedType` ("directory" or "file") is checked on the final component when it exists.
 */
export function assertNoSymlinkInPath({
  rootDirectory,
  relativePath,
  expectedType,
}) {
  const components = relativePath.split("/").filter(Boolean);
  let currentPath = rootDirectory;

  for (const [index, component] of components.entries()) {
    currentPath = path.join(currentPath, component);

    let entryStats;
    try {
      entryStats = lstatSync(currentPath);
    } catch (statError) {
      if (statError.code === "ENOENT") return;
      throw statError;
    }

    if (entryStats.isSymbolicLink()) {
      throw new Error(`Symbolic link not allowed: ${currentPath}`);
    }

    const isLast = index === components.length - 1;
    if (!isLast && !entryStats.isDirectory()) {
      throw new Error(`Not a directory: ${currentPath}`);
    }

    if (isLast && expectedType === "directory" && !entryStats.isDirectory()) {
      throw new Error(`Expected a directory: ${currentPath}`);
    }

    if (isLast && expectedType === "file" && !entryStats.isFile()) {
      throw new Error(`Expected a regular file: ${currentPath}`);
    }
  }
}
