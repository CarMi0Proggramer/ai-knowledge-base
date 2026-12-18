---
name: kb-new-feature
description: Executes a new feature or bug fix following my engineering workflow and knowledge base (understand, plan, tests, implement, validate, commit, report). Use when asked to implement a feature, fix a bug, or make a non-trivial code change in any project.
---
# KB New Feature

How I want a task executed. Small, well understood changes can skip the heavy steps, but never skip understanding and validation.

## Knowledge base

The KB documents live in `{{KB_REFERENCES}}/`. Read them from there, not from memory.

## Step 1. Understand

- Inspect the relevant source, tests, dependencies, versions and nearby architecture before writing code.
- Read `{{KB_REFERENCES}}/README.md`, then only the KB files relevant to the task. Always read `{{KB_REFERENCES}}/standards/software-creation-standards.md` and `{{KB_REFERENCES}}/standards/testing.md`.
- Look for project overrides in `{{KB_REFERENCES}}/projects/<repository-folder-name>/`. That folder is private and may not exist. If it does, read every file in it whose scope matches the current repository. Those files override the rest of the KB for this repository.
- Identify the language of the code you will touch and read its guide in `{{KB_REFERENCES}}/technology-guides/languages/` when one exists (`typescript.md`, `go.md`, `rust.md`). It maps each general rule to that language. Its "Idioms and KB rules" table says where the language's idiom wins over my preference.
- Check the line count of every file you are likely to modify. A file at or over 500 lines gets no more code. Extract first.
- If a requirement is ambiguous or the decision is consequential, ask. Otherwise state your assumptions and continue.
- If the work item comes from Azure DevOps, follow `{{KB_REFERENCES}}/workflows/azure-devops-work-item.md` before coding.

## Step 2. Plan

- Write a short, bullet-only plan (no prose) when the task touches several files or responsibilities: affected modules, where each new file goes (`{{KB_REFERENCES}}/architecture/scope-based-organization.md`), and test strategy.
- Compare alternatives only when the decision matters. Prefer the simplest design that meets the current need. Use `kb-pattern-advisor` if a pattern seems relevant.
- If you notice a refactor opportunity, ask before doing it (`{{KB_REFERENCES}}/preferences/refactor.md`).

## Step 3. Tests

- Follow `{{KB_REFERENCES}}/preferences/testing.md` for the approach: few unit tests, tests that cover the feature end to end, and at least one property-based or adversarial test for a new feature.
- Bug fix: write a regression test that fails before the fix.
- If sub-agents are available, delegate test writing to one with only the context it needs, then write the code that makes them pass.

## Step 4. Implement

- Follow existing sound conventions. Do not copy legacy anti-patterns into new code.
- Names: no single-letter names; use `get` (not `read`) for retrieving entities, properties and values (`{{KB_REFERENCES}}/standards/naming-conventions.md`).
- Logical spacing: one statement per line and a single blank line between distinct logical sections (`{{KB_REFERENCES}}/preferences/logical-spacing.md`).
- Three or more parameters: one object parameter (`{{KB_REFERENCES}}/standards/function-parameters.md`).
- Validate input at boundaries with maximum limits (`{{KB_REFERENCES}}/standards/input-validation.md`).
- Requests and shared state: no requests in loops, batch, fetch only used fields, run independent requests concurrently, atomic updates and idempotency; add concurrency and request-count tests, and a load test for critical endpoints (`{{KB_REFERENCES}}/standards/performance-and-concurrency.md`).
- Keep the change focused. No unrequested features, no unrelated cleanup.

## Step 5. Validate

- Run the mechanical checks. File size: if the project has a file-size check script, run it; otherwise count the lines of every touched file with `wc -l`. Then run the project's tests, lint and type-check (the language guide names the linter and KB config, for example eslint, golangci-lint or cargo clippy). Run only the relevant tests during work and the full suite once at the end, unless a project rule says otherwise.
- Never destructive or irreversible actions without asking (`git reset --hard`, drops, deletes, pushes, deploys).
- For a final check, use `kb-code-review`.

## Step 6. Commit

Only when the user asks for a commit or the task includes one. Never push or open a pull request without asking.

- Read `{{KB_REFERENCES}}/standards/git-conventions.md` (Conventional Commits).
- Look for `{{KB_REFERENCES}}/projects/<repository-folder-name>/commit-messages.md`. If it exists, apply it on top. Where they conflict, the project file wins.
- If the override requires data you do not have, such as a work item number, ask. Do not invent it or infer it from the branch name.
- One logical change per commit. If the change fits two types, make two commits.
- Show the final message to the user in the report.

## Step 7. Report

Finish with compact, telegraphic bullets (one short line per item, no intro/outro prose, omit empty sections; follow `{{KB_REFERENCES}}/preferences/communication.md`):

- **Implemented:** concrete change in one line.
- **Structure:** created/modified paths and role (compact list).
- **File-size check:** `OK (max N lines)` or violating file and line count (from script or `wc -l`).
- **Verification:** commands run and terse results (e.g. `vitest — 66/79 failed (suite down); tsc — OK`). Never claim a pass you did not observe.
- **Commits:** exact commit messages used (omit if none).
- **Known limitations:** assumptions or checks not run (omit if none).
