# AI Knowledge Base

My engineering knowledge, written once, and the tooling that makes AI coding agents follow it (Claude Code, Kiro, Cursor, Copilot, Antigravity).

The knowledge is language-agnostic. Examples use pseudocode, and each language (TypeScript, Go, Rust) has a guide that maps the general rules to its idioms and linters.

## Layout

| Path           | What it is                                                                                                                                           |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `knowledge/`   | The content: preferences, standards, architecture, design patterns, workflows, technology guides, per-project rules. Start at `knowledge/README.md`. |
| `skills/`      | Agent skills. Mine are `kb-*`. Third-party skills live in `skills/vendor/` and are never edited. See `skills/README.md`.                             |
| `cli/`         | The `kb` CLI (Rust). It embeds `knowledge/` and `skills/` and installs them in Claude Code, Kiro CLI and Antigravity.                                |
| `checks/`      | Scripts and lint config that verify the MUST rules automatically. See `checks/README.md`.                                                            |
| `tools/`       | Maintenance scripts, such as updating vendored skills from upstream.                                                                                 |
| `package.json` | Entry points for the Node scripts in `checks/` and `tools/`. No dependencies.                                                                        |

The rule for a new file: if it states what I want, it goes in `knowledge/`. If it does something with that knowledge, it goes in `skills/`, `cli/`, `checks/` or `tools/`.

## Setup

Install the `kb` CLI with Cargo (Rust 1.85 or newer). Cargo puts the binary in `~/.cargo/bin`, which must be in your `PATH`.

```bash
cargo install --git https://github.com/CarMi0Proggramer/ai-knowledge-base kb
kb install --dry-run --scope global   # review what would be written
kb install --scope global
kb doctor
```

`knowledge/` and `skills/` are embedded in the binary at compile time. After changing them, rebuild and install again:

```bash
cargo install --git https://github.com/CarMi0Proggramer/ai-knowledge-base --force kb
kb install
```

The Node scripts in `checks/` and `tools/` require Node.js 26 or newer (`engines` in `package.json`). There are no dependencies to install.

## Commands

```bash
kb                       # interactive wizard (only in a terminal)
kb install               # install the stub and the skills
kb uninstall             # remove only what kb installed
kb doctor                # check the installation (read-only, fails if something is wrong)
```

Options:

| Option                                   | Default           | Meaning                                                                                                                          |
| ---------------------------------------- | ----------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `--scope global\|project`                | `global`          | `global` writes under `~/.claude`, `~/.kiro` and `~/.gemini/config`; `project` inside a project (`.claude`, `.kiro`, `.agents`). |
| `--agent claude\|kiro\|antigravity\|all` | `all`             | Which agents to install, uninstall or check. Repeatable or comma-separated (e.g. `--agent claude,antigravity`).                  |
| `--project-dir <path>`                   | current directory | Project root used by `--scope project`.                                                                                          |
| `--dry-run`                              | off               | Print the plan without writing. Only `install` and `uninstall`.                                                                  |

`kb` with no arguments and no terminal prints the help and fails. The output is plain text, without colors, when stdout is not a terminal or `NO_COLOR` is set.

Node scripts:

```bash
npm test                 # tests of checks/ and tools/
npm run check:skills     # validate every SKILL.md
npm run check:size       # 500-line limit on source files in this repo
npm run vendor:check     # report outdated vendored skills (read-only)
npm run vendor:update    # update vendored skills to the latest upstream commit
```

## Status

- Done: knowledge base, four `kb-*` skills, vendored `security-audit` (Cloudflare) and `ponytail` (DietrichGebert), checks, and the `kb` CLI for Claude Code, Kiro CLI and Antigravity (`install`, `uninstall`, `doctor`, interactive wizard).
- Not done: loading content from a path on disk instead of the embedded copy, turning a `.md` into a project in `knowledge/projects/`, more agents (Cursor, Copilot).

## Decision: no frontmatter in `knowledge/`

Documents in `knowledge/` are plain Markdown with no frontmatter and no tool-specific keys (`inclusion` is Kiro's, `trigger` is Antigravity's). The `kb` CLI installs them unchanged and writes each agent's own format around them. Anything that decides how a document is loaded (always, by file pattern, on demand) belongs to the CLI's own configuration, not to the documents. The levels (MUST, SHOULD, MAY, AVOID) stay in the text of each rule.

## License

Licensed under the [Apache License, Version 2.0](LICENSE). If you redistribute this work or a derivative, include the [`NOTICE`](NOTICE) file, which credits the original author. Third-party skills in `skills/vendor/` keep their own licenses.
