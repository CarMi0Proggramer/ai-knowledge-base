#!/usr/bin/env node
// Validates every SKILL.md under skills/ (frontmatter, name matches folder, size).
// Usage: node validate-skills.mjs [skillsRoot]
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  findSkillDirectories,
  validateSkillDirectory,
} from "../lib/skill-validation.mjs";

const defaultSkillsRoot = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "../../skills",
);

const skillsRoot = process.argv[2]
  ? path.resolve(process.argv[2])
  : defaultSkillsRoot;

const skillDirectories = findSkillDirectories({ skillsRoot });
const problems = skillDirectories.flatMap((skillDirectory) =>
  validateSkillDirectory({ skillDirectory }),
);

if (problems.length === 0) {
  console.log(`OK: ${skillDirectories.length} skill(s) valid.`);
} else {
  console.error(`FAIL: ${problems.length} problem(s):`);
  for (const problem of problems) console.error(`  ${problem}`);
  process.exitCode = 1;
}
