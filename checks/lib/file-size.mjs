import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";

export const DEFAULT_MAX_LINES = 500;

export const SOURCE_EXTENSIONS = new Set([
  ".js",
  ".jsx",
  ".mjs",
  ".cjs",
  ".ts",
  ".tsx",
  ".vue",
  ".svelte",
  ".py",
  ".go",
  ".rs",
  ".java",
  ".cs",
  ".php",
  ".rb",
  ".kt",
  ".swift",
]);

export const IGNORED_DIRECTORIES = new Set([
  "node_modules",
  ".git",
  "dist",
  "build",
  "coverage",
  ".next",
  ".nuxt",
  ".angular",
  ".svelte-kit",
  "vendor",
  "target",
  "__pycache__",
  ".venv",
]);

const IGNORED_FILE_SUFFIXES = [".min.js"];

/** Counts physical lines. A trailing newline does not start a new line. */
export function countPhysicalLines(content) {
  if (content.length === 0) return 0;
  const newlineCount = content.split("\n").length - 1;
  return content.endsWith("\n") ? newlineCount : newlineCount + 1;
}

function isCheckedFile(fileName) {
  if (IGNORED_FILE_SUFFIXES.some((suffix) => fileName.endsWith(suffix))) {
    return false;
  }

  return SOURCE_EXTENSIONS.has(path.extname(fileName));
}

function collectSourceFiles({ directory, ignoredDirectories }) {
  const sourceFiles = [];

  for (const directoryEntry of readdirSync(directory, {
    withFileTypes: true,
  })) {
    if (directoryEntry.isSymbolicLink()) continue;

    const entryPath = path.join(directory, directoryEntry.name);

    if (directoryEntry.isDirectory()) {
      if (ignoredDirectories.has(directoryEntry.name)) continue;

      sourceFiles.push(
        ...collectSourceFiles({ directory: entryPath, ignoredDirectories }),
      );
    } else if (directoryEntry.isFile() && isCheckedFile(directoryEntry.name)) {
      sourceFiles.push(entryPath);
    }
  }

  return sourceFiles;
}

/**
 * Finds handwritten source files that exceed the line limit.
 * Returns the scanned file count and the oversized files, largest first.
 */
export function findOversizedFiles({
  rootDirectory,
  maxLines = DEFAULT_MAX_LINES,
  extraIgnoredDirectories = [],
}) {
  const ignoredDirectories = new Set([
    ...IGNORED_DIRECTORIES,
    ...extraIgnoredDirectories,
  ]);

  const sourceFiles = collectSourceFiles({
    directory: rootDirectory,
    ignoredDirectories,
  });

  const oversizedFiles = [];
  for (const sourceFile of sourceFiles) {
    const lineCount = countPhysicalLines(readFileSync(sourceFile, "utf8"));
    if (lineCount > maxLines) {
      oversizedFiles.push({
        filePath: path.relative(rootDirectory, sourceFile),
        lineCount,
      });
    }
  }

  oversizedFiles.sort((first, second) => second.lineCount - first.lineCount);
  return { scannedFileCount: sourceFiles.length, oversizedFiles };
}
