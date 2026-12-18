# Software Engineering Creation Standards

## Purpose

This project may use different languages, frameworks, and architectures over time. These standards apply across the codebase, regardless of whether the project uses React, Vue, Angular, Svelte, a backend framework, or another technology.

The goal is to keep all new features and modified code clean, readable, modular, maintainable, and easy to test. In legacy projects, do not copy existing anti-patterns into new code.

These rules are mandatory whenever planning, implementing, refactoring, or reviewing code.

## 1. Hard file-size limit: 500 lines

- **No handwritten source-code file may exceed 500 physical lines.** Treat 500 as a hard maximum, not a target.
- Count all physical lines, including imports, blank lines, comments, and code.
- Before adding code to an existing file, inspect its current line count.
- If a file is approaching the limit, extract cohesive responsibilities before adding more code.
- If a file already exceeds 500 lines and must be modified, do not make it larger. When reasonably safe, extract the relevant responsibility into well-named modules as part of the change.
- Never bypass this rule by minifying code, compressing statements onto one line, or moving large blocks into obscure files.
- Do not split files mechanically just to satisfy the limit. Each extracted file must have a clear purpose and cohesive responsibility.
- Apply this rule to handwritten source files, including but not limited to `.js`, `.jsx`, `.ts`, `.tsx`, `.vue`, `.svelte`, `.py`, `.go`, `.rs`, `.java`, `.cs`, `.php`, and equivalent source files used by the project.
- Do not modify generated, vendored, or compiled files merely to satisfy this rule. Keep those files excluded unless the task explicitly requires working on them.
- If a task cannot be completed safely while respecting this limit, explain the constraint and propose a decomposition plan. Do not silently violate the limit.

## 2. Modular design and componentization

- Prefer small, cohesive modules, components, classes, and functions with clear responsibilities.
- Decompose large files by responsibility, not by arbitrary line ranges.
- Extract meaningful UI sections into separate components when this improves readability, reuse, testability, or separation of concerns.
- Keep pages, controllers, route handlers, and top-level orchestration modules focused on coordinating smaller units rather than implementing every detail themselves.
- Separate presentation, domain/business logic, data access, and infrastructure when the complexity warrants it.
- Extract repeated patterns when they represent genuinely shared behavior. Avoid premature abstractions and do not create a generic framework for a one-off need.
- Keep interfaces, props, parameters, and return values explicit and minimal.
- Prefer composition and clear contracts over large modules with many responsibilities, long parameter lists, or numerous boolean switches.
- Keep feature-specific code near the feature that owns it. Promote code to shared modules only when it is truly shared.
- Avoid circular dependencies and layers that merely forward calls without adding meaningful value.

## 3. Respect the language and framework

- First inspect the repository's languages, framework, versions, package scripts, architecture, and established conventions.
- Follow the official, idiomatic practices for the technologies actually used in the project.
- Do not apply framework-specific rules universally. For example, React Hooks rules apply to React, Vue Composition API conventions apply to Vue, and lifecycle or dependency-injection rules depend on the framework in use.
- Use the project's existing framework and supported version. Do not assume that APIs from a newer version are available.
- Do not introduce a new framework, library, state manager, or architectural pattern without a concrete need and a clear explanation.
- Follow existing conventions when they are sound; do not blindly copy poor patterns simply because they already exist.
- If a framework-specific best practice conflicts with an existing architectural constraint, state the trade-off in one line and choose the safest maintainable solution.

## 4. Separation of concerns

Keep these responsibilities separate when the feature's complexity warrants it:

- **Presentation:** UI components, templates, styles, and user interaction.
- **Domain/business logic:** rules, calculations, workflows, and domain behavior.
- **Data access/integrations:** API clients, database access, external services, and persistence.
- **Application orchestration:** coordinating modules, routes, controllers, and use cases.
- **Shared utilities:** focused reusable functions with minimal side effects.
- **Types/contracts:** domain types, interfaces, schemas, and API contracts where the language supports them.
- **Configuration/constants:** meaningful shared configuration, without extracting every one-off value.
- **Tests:** behavior-focused tests following the repository's conventions.

Do not place networking, complex business rules, formatting, state management, and a large UI or handler implementation in one file when those responsibilities can be separated clearly.

Avoid both extremes: do not create a monolithic “god” module, and do not add unnecessary abstractions or layers.

## 5. Readability and naming

- Use descriptive names that communicate intent. Avoid vague names such as `data`, `item`, `manager`, `helper`, or `common` when a more specific name is practical.
- Follow the naming conventions (`./naming-conventions.md`) and those of the language and framework: descriptive names, no single letters, and `get` rather than `read` for retrieving domain values and properties.
- Keep functions and methods focused; each should have one primary responsibility.
- Prefer simple control flow, guard clauses, and early returns over deeply nested conditionals when appropriate.
- Avoid functions with excessive parameters or too many unrelated responsibilities.
- Replace unexplained magic numbers and strings with named constants when that improves clarity.
- Prefer self-explanatory code over comments. If a comment feels necessary, first try to rename, extract, or simplify the code until the comment becomes redundant.
- Comments are a last resort: use them only for genuinely non-obvious constraints, external decisions, or context that cannot be expressed in code.
- Prefer straightforward, explicit code over clever one-liners or unnecessary indirection.
- Format code with logical vertical spacing: one statement per line and a single blank line between distinct logical sections (see `../preferences/logical-spacing.md`).
- Follow repository formatting, linting, import, and error-handling conventions unless they conflict with these mandatory standards.
- Keep public interfaces and module contracts small, predictable, and documented where useful.

## 6. Types, validation, and error handling

- Use the strongest practical type safety supported by the language and project.
- Avoid disabling type checks or lint rules, using unsafe casts, or suppressing warnings without a documented, unavoidable reason.
- Validate untrusted input at system boundaries, such as HTTP requests, external APIs, files, environment variables, and user input.
- Handle expected failure states explicitly and provide useful error context without exposing secrets.
- Make nullability, optional values, and assumptions explicit where the language supports it.
- Do not swallow errors silently. Recover where appropriate, otherwise propagate or report errors according to project conventions.
- Never hardcode secrets, tokens, credentials, or private environment-specific values in source code.

## 7. State, side effects, and resource management

- Keep state as close as practical to the code that owns it; share or centralize it only when multiple parts of the application genuinely need it.
- Separate pure calculations from side effects where practical.
- Make side effects explicit and place them in appropriate lifecycle methods, hooks, services, handlers, or application layers for the framework in use.
- Clean up resources such as subscriptions, listeners, timers, streams, file handles, and connections when required.
- Avoid duplicated state and repeated sources of truth.
- Optimize every request to a database, API or service to the maximum, and prevent race conditions with atomic operations, transactions and idempotency (see `performance-and-concurrency.md`).
- Avoid premature micro-optimization of in-process CPU code. Optimize it based on evidence, known constraints, or a clear performance requirement.

## 8. Legacy-code boundaries

- Treat existing behavior as potentially relied upon, even when the implementation is messy.
- Before implementing a feature, inspect relevant files, tests, dependencies, versions, and nearby architecture.
- Keep new code clean and modular even when adjacent legacy code is not.
- Do not spread legacy anti-patterns into new modules.
- Avoid broad rewrites, unrelated cleanup, mass renaming, or formatting entire directories as part of a focused task.
- Refactor only what is needed to implement the task safely unless a larger refactor is explicitly requested.
- Preserve existing behavior and public interfaces unless a change is required.
- Do not add dependencies or replace libraries without a concrete need and clear justification.
- When a legacy limitation forces a compromise, isolate it behind a clear boundary and state it concisely rather than spreading it through the codebase.
- If a requested change could break compatibility, identify the risk and verify the affected behavior.

## 9. File and folder organization

- Follow the existing architecture first; do not invent a new folder structure without inspecting the project.
- Organize code around cohesive features or domain responsibilities when compatible with the codebase.
- Keep files focused and named for the responsibility they contain.
- Avoid dumping unrelated exports into generic `utils`, `helpers`, `common`, or `index` files.
- Use barrel files and re-export layers only when they improve discoverability and do not create circular dependencies or obscure ownership.
- Keep shared modules independent of feature-specific implementation details where practical.
- Place tests and fixtures according to the project's established conventions.

## 10. Security, accessibility, and user experience

- Follow security best practices for the relevant stack, including safe input handling, authorization checks, and avoiding injection vulnerabilities.
- Never trust client-side validation as the only enforcement for security-sensitive rules.
- For user interfaces, use semantic elements, accessible names, keyboard navigation, visible focus, and appropriate labels.
- Handle loading, empty, success, and error states when relevant.
- Avoid exposing sensitive data in logs, error messages, URLs, or client bundles.
- Do not weaken security or accessibility to make an implementation shorter or easier.

## 11. Testing and verification

- Add or update tests for new behavior, important edge cases, and bug fixes, following the project's existing test stack.
- Test externally observable behavior and meaningful logic rather than relying only on implementation details.
- After implementation, run the most relevant available checks, such as targeted tests, linting, type checking, static analysis, or a build, when possible.
- Never claim a command passed unless it was actually run and its result was observed.
- If checks cannot be run, state which checks were not run and why.
- During refactoring, preserve behavior and add tests where they provide meaningful protection.

## 12. Mandatory workflow for every task

### Before writing code

1. Inspect relevant source files, tests, dependencies, versions, and architecture.
2. Check line counts for all files likely to be modified.
3. Identify the responsibilities involved and decide how they should be separated.
4. Determine which framework-specific conventions and project constraints apply.
5. Make a concise implementation plan when a task spans multiple responsibilities or files.

### While writing code

1. Keep every handwritten source file at or below 500 physical lines.
2. Extract cohesive responsibilities before a file reaches the limit.
3. Keep presentation, business logic, data access, and infrastructure appropriately separated.
4. Preserve existing behavior and avoid unrelated changes.
5. Use idiomatic patterns for the project's actual language and framework.
6. Keep the change focused, readable, and testable.

### After writing code

1. Review every created or modified source file and verify that it contains no more than 500 lines.
2. Review whether every module has a clear, cohesive responsibility.
3. Check for duplication, unnecessary abstractions, deep nesting, unsafe types, swallowed errors, security issues, and accessibility gaps where relevant.
4. Run relevant tests and checks when possible.
5. Report changes, verification results, and remaining concerns concisely (no prose; see Section 13).

## 13. Required final response format

At the end of each coding task, report in compact, telegraphic bullets (one short line per item, no filler or prose, omit empty sections; see `../preferences/communication.md`):

- **Implemented:** concrete change in one line.
- **Structure:** created or modified paths and role (compact list).
- **File-size check:** `OK (max N lines)` or the exact violating file and line count. Never claim compliance without checking.
- **Verification:** commands actually run and terse results (e.g., `vitest — 66/79 failed (suite down); tsc — OK`).
- **Known limitations:** assumptions, legacy constraints, or skipped checks (omit if none).

Example:

```text
- Implemented: added max-length validation to POST /users.
- Structure: src/users/schema.ts (new), src/users/handler.ts (mod).
- File-size: OK (max 142 lines).
- Verification: vitest — 66/79 failed (suite down); tsc — OK.
- Known limitations: integration tests skipped (no DB).
```

## 14. Priority rules

The following are mandatory:

1. The 500-line maximum for handwritten source files.
2. Clear separation of concerns and cohesive modules.
3. Preservation of existing behavior unless a change is explicitly required.
4. Idiomatic use of the project's actual language, framework, and versions.
5. Honest verification and reporting.

Prefer a small, cohesive, readable implementation over a monolithic file or an unnecessarily elaborate abstraction. Never claim compliance without checking the actual files.
