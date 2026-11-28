import assert from "node:assert/strict";
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import { countPhysicalLines, findOversizedFiles } from "../lib/file-size.mjs";

const linesOf = (lineCount) => "x\n".repeat(lineCount);

describe("countPhysicalLines", () => {
  it("returns 0 for empty content", () => {
    assert.equal(countPhysicalLines(""), 0);
  });

  it("does not count the trailing newline as a line", () => {
    assert.equal(countPhysicalLines("a\nb\n"), 2);
  });

  it("counts a last line without trailing newline", () => {
    assert.equal(countPhysicalLines("a\nb"), 2);
  });

  it("counts blank lines", () => {
    assert.equal(countPhysicalLines("a\n\n\nb\n"), 4);
  });
});

describe("findOversizedFiles", () => {
  let rootDirectory;

  beforeEach(() => {
    rootDirectory = mkdtempSync(path.join(os.tmpdir(), "kb-file-size-"));
  });

  afterEach(() => {
    rmSync(rootDirectory, { recursive: true, force: true });
  });

  it("accepts a file with exactly the maximum number of lines", () => {
    writeFileSync(path.join(rootDirectory, "exact.ts"), linesOf(500));
    const { oversizedFiles } = findOversizedFiles({ rootDirectory });
    assert.deepEqual(oversizedFiles, []);
  });

  it("reports a file with one line above the maximum", () => {
    writeFileSync(path.join(rootDirectory, "big.ts"), linesOf(501));
    const { oversizedFiles } = findOversizedFiles({ rootDirectory });
    assert.deepEqual(oversizedFiles, [{ filePath: "big.ts", lineCount: 501 }]);
  });

  it("sorts oversized files from largest to smallest", () => {
    writeFileSync(path.join(rootDirectory, "medium.py"), linesOf(10));
    writeFileSync(path.join(rootDirectory, "large.py"), linesOf(20));
    const { oversizedFiles } = findOversizedFiles({
      rootDirectory,
      maxLines: 5,
    });
    assert.deepEqual(
      oversizedFiles.map((oversizedFile) => oversizedFile.filePath),
      ["large.py", "medium.py"],
    );
  });

  it("ignores node_modules, minified files and non-source extensions", () => {
    mkdirSync(path.join(rootDirectory, "node_modules"));
    writeFileSync(
      path.join(rootDirectory, "node_modules", "lib.js"),
      linesOf(900),
    );
    writeFileSync(path.join(rootDirectory, "bundle.min.js"), linesOf(900));
    writeFileSync(path.join(rootDirectory, "notes.md"), linesOf(900));
    const { oversizedFiles, scannedFileCount } = findOversizedFiles({
      rootDirectory,
    });
    assert.deepEqual(oversizedFiles, []);
    assert.equal(scannedFileCount, 0);
  });

  it("scans nested directories and reports relative paths", () => {
    mkdirSync(path.join(rootDirectory, "src", "users"), { recursive: true });
    writeFileSync(
      path.join(rootDirectory, "src", "users", "users.service.ts"),
      linesOf(8),
    );
    const { oversizedFiles } = findOversizedFiles({
      rootDirectory,
      maxLines: 5,
    });
    assert.equal(
      oversizedFiles[0].filePath,
      path.join("src", "users", "users.service.ts"),
    );
  });

  it("honors extra ignored directories", () => {
    mkdirSync(path.join(rootDirectory, "generated"));
    writeFileSync(
      path.join(rootDirectory, "generated", "api.ts"),
      linesOf(900),
    );
    const { oversizedFiles } = findOversizedFiles({
      rootDirectory,
      extraIgnoredDirectories: ["generated"],
    });
    assert.deepEqual(oversizedFiles, []);
  });

  it("does not follow symbolic links", () => {
    const outsideDirectory = mkdtempSync(path.join(os.tmpdir(), "kb-outside-"));
    try {
      writeFileSync(path.join(outsideDirectory, "huge.ts"), linesOf(900));
      symlinkSync(outsideDirectory, path.join(rootDirectory, "linked"));
      const { oversizedFiles } = findOversizedFiles({ rootDirectory });
      assert.deepEqual(oversizedFiles, []);
    } finally {
      rmSync(outsideDirectory, { recursive: true, force: true });
    }
  });
});
