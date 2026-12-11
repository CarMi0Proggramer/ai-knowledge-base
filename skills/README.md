# Skills

The single place for all my agent skills. Each skill is a folder with a `SKILL.md` (Agent Skills format: frontmatter with `name` and `description`, then instructions) plus optional supporting files and scripts.

## Layout

```
skills/
  kb-code-review/        # mine: review a diff against the KB
  kb-good-practices/     # mine: index of the KB, ships it in references/
  kb-new-feature/        # mine: execute a task following my workflow
  kb-pattern-advisor/    # mine: decide if a design pattern is worth it
  vendor/                # third-party skills, never edited here
    ponytail/            # DietrichGebert, MIT, see SOURCE.md
    security-audit/      # Cloudflare, MIT, see SOURCE.md
```

## Rules

- [MUST] The folder name equals the `name` in the frontmatter (lowercase kebab-case).
- [MUST] The `description` says what the skill does and when to use it. Agents choose skills from it.
- [MUST] Keep `SKILL.md` under 500 lines. Put detail in supporting files that the skill loads only when needed.
- [MUST] Third-party skills go in `vendor/<name>/` with a `SOURCE.md` (upstream URL, commit, license, modifications). Do not edit them. Read their scripts before running anything.
- [SHOULD] Prefix my own skills with `kb-` so they are easy to tell apart from vendor skills.
- [SHOULD] Skills reference KB files as `{{KB_REFERENCES}}/<path>`. They do not copy KB content, so the KB stays the single source of truth.

## Install

The `kb` CLI (`cli/`) embeds `knowledge/` and these skills and installs them in Claude Code, Kiro CLI and Antigravity:

```bash
kb install --dry-run   # show what would be written
kb install             # global scope, every agent
```

Skills are installed flat in the agent's `skills/` folder. `knowledge/` is copied to `kb-good-practices/references/`. In my own skills (`kb-*`), every `{{KB_REFERENCES}}` is replaced at install time by the absolute path of that folder. Vendor skills are copied unchanged.

## Validate

```bash
node checks/scripts/validate-skills.mjs
```

## Not done yet

- Install for agents other than Claude Code, Kiro CLI and Antigravity (`.cursor/rules`, Copilot instructions).
- Install `knowledge/projects/`. Skills already look for `{{KB_REFERENCES}}/projects/<repository>/` and skip it when it does not exist.
- Frontmatter (`level`, `load`, `applies-to`) on the KB documents. The CLI needs it to decide what is always loaded and what is on demand.
