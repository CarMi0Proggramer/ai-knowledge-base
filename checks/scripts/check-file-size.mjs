#!/usr/bin/env node
// Standard: standards/software-creation-standards.md (500-line limit).
// Usage: node check-file-size.mjs [directory] [--max 500] [--ignore folder1,folder2]
import path from "node:path";
import { DEFAULT_MAX_LINES, findOversizedFiles } from "../lib/file-size.mjs";

function parseArguments(argumentList) {
  const options = {
    directory: process.cwd(),
    maxLines: DEFAULT_MAX_LINES,
    ignored: [],
  };

  for (
    let argumentIndex = 0;
    argumentIndex < argumentList.length;
    argumentIndex++
  ) {
    const argument = argumentList[argumentIndex];

    if (argument === "--max") {
      options.maxLines = Number(argumentList[++argumentIndex]);
    } else if (argument === "--ignore") {
      options.ignored = (argumentList[++argumentIndex] ?? "")
        .split(",")
        .filter(Boolean);
    } else {
      options.directory = path.resolve(argument);
    }
  }

  if (!Number.isInteger(options.maxLines) || options.maxLines < 1) {
    throw new Error("--max must be a positive integer");
  }

  return options;
}

function main() {
  const options = parseArguments(process.argv.slice(2));

  const { scannedFileCount, oversizedFiles } = findOversizedFiles({
    rootDirectory: options.directory,
    maxLines: options.maxLines,
    extraIgnoredDirectories: options.ignored,
  });

  if (oversizedFiles.length === 0) {
    console.log(
      `OK: ${scannedFileCount} source files, none above ${options.maxLines} lines.`,
    );
    return;
  }

  console.error(
    `FAIL: ${oversizedFiles.length} file(s) above ${options.maxLines} lines:`,
  );

  for (const oversizedFile of oversizedFiles) {
    console.error(`  ${oversizedFile.lineCount}  ${oversizedFile.filePath}`);
  }

  process.exitCode = 1;
}

try {
  main();
} catch (argumentError) {
  console.error(`Error: ${argumentError.message}`);
  process.exitCode = 2;
}
