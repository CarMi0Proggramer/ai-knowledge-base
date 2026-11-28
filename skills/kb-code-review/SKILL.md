---
name: kb-code-review
description: Reviews a diff, files or a finished task against my developer knowledge base (standards, architecture, preferences, project rules). Use when asked to review code, check a PR or branch, or verify compliance before reporting a task as done.
---

# KB Code Review

Review code against my knowledge base. The goal is evidence-based findings, not a style opinion.

## Locate the knowledge base

Use `$KB_HOME`, the root of the knowledge-base repository. If it is unset or the folder does not exist, stop and ask the user where it is. The documents live in `$KB_HOME/knowledge/`, and every KB path below is relative to that folder. Do not review from memory.

Read `$KB_HOME/knowledge/README.md` first. It maps every file and its level (MUST, SHOULD, MAY, AVOID).

## Process

1. **Scope.** Identify what changed (`git diff`, the files named, or the files touched by the task). Review only that code. Do not report problems in untouched legacy code.
2. **Run the mechanical checks first** when the tools exist:
   - `node $KB_HOME/checks/scripts/check-file-size.mjs <project-root>` for the 500-line limit.
   - The project's lint, type-check and test commands. The guide for the code's language (`technology-guides/languages/`) names the linter and the KB config to use, for example `$KB_HOME/checks/eslint/kb.eslint.config.mjs` for TypeScript or `$KB_HOME/checks/clippy/clippy.toml` for Rust.
     A failing check is a confirmed finding. Do not re-judge it by reading.
3. **Load only the relevant KB files** (progressive disclosure). Typical mapping:
   - names, parameters, DRY, validation, tests → `standards/`
   - folder placement, imports between layers → `architecture/scope-based-organization.md`
   - conditionals, typing, imports, patterns, testing approach → `preferences/`
   - technology specifics → `technology-guides/`. Always read the guide for each language in the reviewed code (`technology-guides/languages/typescript.md`, `go.md`, `rust.md`). It maps each general rule to that language and lists the idioms that conflict with the KB.
   - the repository has a file in `projects/<name>/` → read it, it overrides the rest inside that repository
4. **Judge each rule against the code** and keep only findings you can point to with `file:line`.
5. **Verify independently.** If the platform has sub-agents, give the candidate findings to a fresh agent that did not write them and ask it to try to disprove each one. If the code under review was written in this same session, never review it as its own author without this step, or say plainly that the review is not independent.

## Verdicts

| Verdict      | Meaning                                                               |
| ------------ | --------------------------------------------------------------------- |
| `violation`  | Breaks a MUST rule. Evidence required.                                |
| `deviation`  | Breaks a SHOULD or AVOID rule. Fine only with a stated reason.        |
| `note`       | Improvement opportunity. Does not block.                              |
| `unverified` | Possible problem you could not confirm. State the exact missing fact. |

## Rules for findings

- Cite the KB file and level that the finding comes from.
- Existing project conventions win over generic KB examples, except where a MUST applies.
- Read the "Idioms and KB rules" table of the language guide. Do not report as a finding something the table says the language idiom wins (for example `switch` in Go or Rust, short names in Go).
- A refactor opportunity is a `note` and a question to the user. Never refactor during a review.
- Do not invent rules. If no KB file covers it, it is not a finding.

## Output

Group by verdict. For each finding:

```
[violation] <path>:42
Rule: standards/naming-conventions.md (MUST) — no single-letter names
Evidence: the offending line, quoted exactly (a lambda parameter named `u`)
Fix: the same line with a descriptive name (`user`)
```

End with the checks you ran and their results, and the ones you could not run and why. Never state that something passed unless you ran it.
