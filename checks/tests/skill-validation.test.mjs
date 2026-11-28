import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import {
  findSkillDirectories,
  parseFrontmatter,
  validateSkillDirectory,
} from "../lib/skill-validation.mjs";

describe("parseFrontmatter", () => {
  it("returns null without a frontmatter block", () => {
    assert.equal(parseFrontmatter("# Title\n"), null);
  });

  it("returns null when the block is never closed", () => {
    assert.equal(parseFrontmatter("---\nname: a\n"), null);
  });

  it("reads single-line values", () => {
    assert.deepEqual(
      parseFrontmatter(
        "---\nname: my-skill\ndescription: Does things.\n---\nBody",
      ),
      {
        name: "my-skill",
        description: "Does things.",
      },
    );
  });

  it("joins folded multi-line values", () => {
    const fields = parseFrontmatter(
      "---\nname: my-skill\ndescription: >\n  First part\n  second part\n---\n",
    );
    assert.equal(fields.description, "First part second part");
  });
});

describe("validateSkillDirectory", () => {
  let skillsRoot;

  const createSkill = ({ folderName, skillContent }) => {
    const skillDirectory = path.join(skillsRoot, folderName);
    mkdirSync(skillDirectory, { recursive: true });
    writeFileSync(path.join(skillDirectory, "SKILL.md"), skillContent);
    return skillDirectory;
  };

  beforeEach(() => {
    skillsRoot = mkdtempSync(path.join(os.tmpdir(), "kb-skills-"));
  });

  afterEach(() => {
    rmSync(skillsRoot, { recursive: true, force: true });
  });

  it("accepts a valid skill", () => {
    const skillDirectory = createSkill({
      folderName: "good-skill",
      skillContent:
        "---\nname: good-skill\ndescription: Use when testing.\n---\n# Body\n",
    });
    assert.deepEqual(validateSkillDirectory({ skillDirectory }), []);
  });

  it("rejects a name that differs from the folder", () => {
    const skillDirectory = createSkill({
      folderName: "folder-name",
      skillContent:
        "---\nname: other-name\ndescription: Use when testing.\n---\n",
    });
    assert.match(
      validateSkillDirectory({ skillDirectory }).join("\n"),
      /must match the folder name/,
    );
  });

  it("rejects a missing description", () => {
    const skillDirectory = createSkill({
      folderName: "no-description",
      skillContent: "---\nname: no-description\n---\n",
    });
    assert.match(
      validateSkillDirectory({ skillDirectory }).join("\n"),
      /missing "description"/,
    );
  });

  it("rejects a non-kebab-case name", () => {
    const skillDirectory = createSkill({
      folderName: "Bad_Name",
      skillContent:
        "---\nname: Bad_Name\ndescription: Use when testing.\n---\n",
    });
    assert.match(
      validateSkillDirectory({ skillDirectory }).join("\n"),
      /kebab-case/,
    );
  });

  it("rejects a file without frontmatter", () => {
    const skillDirectory = createSkill({
      folderName: "plain",
      skillContent: "# Only a title\n",
    });
    assert.match(
      validateSkillDirectory({ skillDirectory }).join("\n"),
      /missing frontmatter/,
    );
  });

  it("rejects a SKILL.md above 500 lines", () => {
    const skillDirectory = createSkill({
      folderName: "long-skill",
      skillContent: `---\nname: long-skill\ndescription: Use when testing.\n---\n${"line\n".repeat(500)}`,
    });
    assert.match(
      validateSkillDirectory({ skillDirectory }).join("\n"),
      /exceeds 500 lines/,
    );
  });

  it("finds skills nested in vendor folders", () => {
    createSkill({
      folderName: "top-skill",
      skillContent: "---\nname: top-skill\ndescription: d\n---\n",
    });
    createSkill({
      folderName: "vendor/nested-skill",
      skillContent: "---\nname: nested-skill\ndescription: d\n---\n",
    });
    const foundNames = findSkillDirectories({ skillsRoot })
      .map((directory) => path.basename(directory))
      .sort();
    assert.deepEqual(foundNames, ["nested-skill", "top-skill"]);
  });
});
