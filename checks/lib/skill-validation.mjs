import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";

const SKILL_FILE_NAME = "SKILL.md";
const MAX_NAME_LENGTH = 64;
const MAX_DESCRIPTION_LENGTH = 1024;
const MAX_SKILL_FILE_LINES = 500;
const SKILL_NAME_PATTERN = /^[a-z0-9]+(-[a-z0-9]+)*$/;

/** Reads `key: value` pairs from a frontmatter block, including folded (`>`) and literal (`|`) values. */
export function parseFrontmatter(markdown) {
  const lines = markdown.split("\n");
  if (lines[0]?.trim() !== "---") return null;
  const closingIndex = lines.findIndex(
    (line, lineIndex) => lineIndex > 0 && line.trim() === "---",
  );

  if (closingIndex === -1) return null;

  const fields = {};
  let currentKey = null;

  for (const line of lines.slice(1, closingIndex)) {
    const keyMatch = line.match(/^([A-Za-z0-9_-]+):\s*(.*)$/);

    if (keyMatch) {
      currentKey = keyMatch[1];
      const inlineValue = keyMatch[2].trim();

      fields[currentKey] = [">", "|", ">-", "|-"].includes(inlineValue)
        ? ""
        : inlineValue;
    } else if (currentKey && /^\s+\S/.test(line)) {
      fields[currentKey] = `${fields[currentKey]} ${line.trim()}`.trim();
    }
  }

  return fields;
}

export function validateSkillDirectory({ skillDirectory }) {
  const skillFilePath = path.join(skillDirectory, SKILL_FILE_NAME);
  const skillLabel = path.basename(skillDirectory);
  const problems = [];

  const skillContent = readFileSync(skillFilePath, "utf8");
  const frontmatter = parseFrontmatter(skillContent);
  if (!frontmatter) {
    return [`${skillLabel}: missing frontmatter block`];
  }

  const { name, description } = frontmatter;
  if (!name) {
    problems.push(`${skillLabel}: missing "name"`);
  } else {
    if (name !== skillLabel) {
      problems.push(`${skillLabel}: name "${name}" must match the folder name`);
    }

    if (!SKILL_NAME_PATTERN.test(name)) {
      problems.push(
        `${skillLabel}: name "${name}" must be lowercase kebab-case`,
      );
    }

    if (name.length > MAX_NAME_LENGTH) {
      problems.push(
        `${skillLabel}: name exceeds ${MAX_NAME_LENGTH} characters`,
      );
    }
  }

  if (!description) {
    problems.push(`${skillLabel}: missing "description"`);
  } else if (description.length > MAX_DESCRIPTION_LENGTH) {
    problems.push(
      `${skillLabel}: description exceeds ${MAX_DESCRIPTION_LENGTH} characters`,
    );
  }

  if (skillContent.split("\n").length > MAX_SKILL_FILE_LINES) {
    problems.push(
      `${skillLabel}: SKILL.md exceeds ${MAX_SKILL_FILE_LINES} lines, move detail to supporting files`,
    );
  }

  return problems;
}

export function findSkillDirectories({ skillsRoot }) {
  const skillDirectories = [];

  for (const directoryEntry of readdirSync(skillsRoot, {
    withFileTypes: true,
  })) {
    if (!directoryEntry.isDirectory()) continue;

    const entryPath = path.join(skillsRoot, directoryEntry.name);

    if (existsSync(path.join(entryPath, SKILL_FILE_NAME))) {
      skillDirectories.push(entryPath);
    } else {
      skillDirectories.push(...findSkillDirectories({ skillsRoot: entryPath }));
    }
  }

  return skillDirectories;
}
