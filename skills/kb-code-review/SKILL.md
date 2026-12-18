---
name: kb-code-review
description: Reviews a diff, files or a finished task against my developer knowledge base (standards, architecture, preferences, project rules). Use when asked to review code, check a PR or branch, or verify compliance before reporting a task as done.
---

# KB Code Review

Review code against my knowledge base. The goal is evidence-based findings, not a style opinion.

## Knowledge base

The KB documents live in `{{KB_REFERENCES}}/`. Do not review from memory.

Read `{{KB_REFERENCES}}/README.md` first. It maps every file and its level (MUST, SHOULD, MAY, AVOID).

## Process

1. **Scope.** Identify what changed (`git diff`, the files named, or the files touched by the task). Review only that code. Do not report problems in untouched legacy code.
2. **Run the mechanical checks first** when the tools exist:
   - The 500-line limit: the project's file-size check script if it has one, otherwise `wc -l` on every file in scope.
   - The project's lint, type-check and test commands. The guide for the code's language (`{{KB_REFERENCES}}/technology-guides/languages/`) names the linter and the rules to enable. Use the lint config the project already has.
     A failing check is a confirmed finding. Do not re-judge it by reading.
3. **Load only the relevant KB files** (progressive disclosure). Typical mapping:
   - names, parameters, DRY, validation, tests → `{{KB_REFERENCES}}/standards/`
   - database, API or service calls, shared state, concurrency → `{{KB_REFERENCES}}/standards/performance-and-concurrency.md`
   - folder placement, imports between layers → `{{KB_REFERENCES}}/architecture/scope-based-organization.md`
   - conditionals, typing, imports, logical spacing, patterns, testing approach → `{{KB_REFERENCES}}/preferences/`
   - technology specifics → `{{KB_REFERENCES}}/technology-guides/`. Always read the guide for each language in the reviewed code (`{{KB_REFERENCES}}/technology-guides/languages/typescript.md`, `go.md`, `rust.md`). It maps each general rule to that language and lists the idioms that conflict with the KB.
   - the repository has a file in `{{KB_REFERENCES}}/projects/<name>/` → read it, it overrides the rest inside that repository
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

No intro, no narrative summary (follow `{{KB_REFERENCES}}/preferences/communication.md`). Group by verdict. For each finding:

```
[violation] <path>:42
Rule: standards/naming-conventions.md (MUST) — no single-letter names
Evidence: the offending line, quoted exactly (a lambda parameter named `u`)
Fix: the same line with a descriptive name (`user`)
```

End with 1 line per check run (e.g. `vitest: 66/79 failed (suite down)`, `eslint: OK`) and 1 line for any skipped check with reason. Never state that something passed unless you ran it.
