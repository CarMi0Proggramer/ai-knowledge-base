# AI Knowledge Base

My engineering knowledge, written once, and the tooling that makes AI coding agents follow it (Claude Code, Kiro, Cursor, Copilot, Antigravity).

The knowledge is language-agnostic. Examples use pseudocode, and each language (TypeScript, Go, Rust) has a guide that maps the general rules to its idioms and linters.

## Layout

| Path           | What it is                                                                                                                                           |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `knowledge/`   | The content: preferences, standards, architecture, design patterns, workflows, technology guides, per-project rules. Start at `knowledge/README.md`. |
| `skills/`      | Agent skills. Mine are `kb-*`. Third-party skills live in `skills/vendor/` and are never edited. See `skills/README.md`.                             |
| `checks/`      | Scripts and lint config that verify the MUST rules automatically. See `checks/README.md`.                                                            |
| `tools/`       | Maintenance scripts, such as updating vendored skills from upstream.                                                                                 |
| `package.json` | Entry points for the scripts above. No dependencies.                                                                                                 |

The rule for a new file: if it states what I want, it goes in `knowledge/`. If it does something with that knowledge, it goes in `skills/`, `checks/` or `tools/`.

## Setup

Requires Node.js 26 or newer (`engines` in `package.json`). There are no dependencies to install.

```bash
export KB_HOME="$HOME/path/to/ai-knowledge-base"   # repository root
```

## Commands

```bash
npm test                 # tests of checks/
npm run check:skills     # validate every SKILL.md
npm run check:size       # 500-line limit on source files in this repo
npm run vendor:check     # report outdated vendored skills (read-only)
npm run vendor:update    # update vendored skills to the latest upstream commit
```

## Status

- Done: knowledge base, three `kb-*` skills, Cloudflare `security-audit` vendored, checks.
- Not done: adapters/CLI that load the KB into each agent, a CI workflow, the bot that opens PRs for vendor updates.

## Decision: no frontmatter in `knowledge/`

Documents in `knowledge/` are plain Markdown with no frontmatter and no tool-specific keys (`inclusion` is Kiro's, `trigger` is Antigravity's). The future CLI translates them to each agent's format. Anything that decides how a document is loaded (always, by file pattern, on demand) belongs to the CLI's own configuration, not to the documents. The levels (MUST, SHOULD, MAY, AVOID) stay in the text of each rule.
