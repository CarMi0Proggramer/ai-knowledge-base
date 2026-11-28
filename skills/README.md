# Skills

The single place for all my agent skills. Each skill is a folder with a `SKILL.md` (Agent Skills format: frontmatter with `name` and `description`, then instructions) plus optional supporting files and scripts.

## Layout

```
skills/
  kb-code-review/        # mine: review a diff against the KB
  kb-new-feature/        # mine: execute a task following my workflow
  kb-pattern-advisor/    # mine: decide if a design pattern is worth it
  vendor/                # third-party skills, never edited here
    security-audit/      # Cloudflare, MIT, see SOURCE.md
```

## Rules

- [MUST] The folder name equals the `name` in the frontmatter (lowercase kebab-case).
- [MUST] The `description` says what the skill does and when to use it. Agents choose skills from it.
- [MUST] Keep `SKILL.md` under 500 lines. Put detail in supporting files that the skill loads only when needed.
- [MUST] Third-party skills go in `vendor/<name>/` with a `SOURCE.md` (upstream URL, commit, license, modifications). Do not edit them. Read their scripts before running anything.
- [SHOULD] Prefix my own skills with `kb-` so they are easy to tell apart from vendor skills.
- [SHOULD] Skills reference KB files by path relative to `$KB_HOME`. They do not copy KB content, so the KB stays the single source of truth.

## `KB_HOME`

Skills locate this repository through the `KB_HOME` environment variable (the repository root). If it is unset, they ask where it is. The KB documents are in `$KB_HOME/knowledge/`.

```bash
export KB_HOME="$HOME/path/to/ai-knowledge-base"
```

## Validate

```bash
node checks/scripts/validate-skills.mjs
```

## Not done yet

- The CLI that loads KB and skills into each agent (`CLAUDE.md`, `.kiro/steering`, `.cursor/rules`, Copilot instructions, Antigravity). Skills are in the Agent Skills format, so they are expected to be portable. Per-agent install paths still have to be verified.
- Frontmatter (`level`, `load`, `applies-to`) on the KB documents. The CLI needs it to decide what is always loaded and what is on demand.
