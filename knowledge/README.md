# Developer Knowledge Base

Content of the knowledge base: what I prefer, what must always hold, and how work is done. Tooling that applies it (skills, checks, update scripts) lives outside this folder, see `../README.md`.

Personal software engineering preferences, standards and workflows. This is the single source of truth. Kiro steering files and `CLAUDE.md` are generated adapters and should stay short.

## Language-agnostic by design

The rules in `preferences/`, `standards/`, `architecture/` and `workflows/` apply to any language (TypeScript, Go, Rust, Python, ...). How a rule looks in one language, and which tool enforces it, is in `technology-guides/languages/`. Each guide has an "Idioms and KB rules" table: for every topic where the language's own idiom differs from one of my preferences, it says which one applies. If a topic is not in the table, the general rule applies. A rule can also state which languages it covers (for example `preferences/conditionals.md`).

## Code examples

Examples use a neutral pseudocode so they read the same in any language:

- Functions and types: `function name(param: Type): Type`, `type Name { field: Type }`, `enum Name { A = "a" }`, `interface Name`.
- Control flow: `if / else if / else`, `for each item in items`, `return`, `fail("message")` to raise an error.
- Lambdas: `item -> expression`. Collections: `list`, `map`, `optional<T>`.
- Comments start with `//`. Names are `snake_case` for variables and functions, `PascalCase` for types. Casing in examples is illustrative.

Real syntax appears only in `technology-guides/`.

## Levels

| Level  | Meaning                                 |
| ------ | --------------------------------------- |
| MUST   | Mandatory                               |
| SHOULD | Recommended, deviate only with a reason |
| MAY    | Optional                                |
| AVOID  | Do not, unless justified                |

Files that predate this convention are not labeled line by line. The "Level" column below gives the overall strength of each file.

## Categories

| Folder               | What goes here                                                                         | Test                                         |
| -------------------- | -------------------------------------------------------------------------------------- | -------------------------------------------- |
| `preferences/`       | Personal choices where several valid options exist, and how I want the agent to behave | Does it change the agent's default behavior? |
| `architecture/`      | How projects and modules are organized                                                 | Is it about structure and where code lives?  |
| `standards/`         | Quality rules that always apply                                                        | Is it a rule the agent must respect?         |
| `workflows/`         | Step-by-step procedures for executing tasks                                            | Is it a procedure?                           |
| `technology-guides/` | Rules tied to one language, framework or tool                                          | Does it name a specific technology?          |
| `design-patterns/`   | Reference catalog of the 22 GoF patterns                                               | Is it a generic pattern description?         |
| `projects/`          | Rules for one specific repository                                                      | Does it only apply in one repo?              |

Not created yet: `development-practices/`, `templates/`. Add them when there is real content for them.

## Map

### preferences/

| File                    | Topic                                                                | Level            |
| ----------------------- | -------------------------------------------------------------------- | ---------------- |
| `principles.md`         | General engineering principles                                       | SHOULD           |
| `communication.md`      | Direct, telegraphic agent responses; no filler or prose              | MUST             |
| `logical-spacing.md`    | Logical blank lines and line breaks for human-readable code          | MUST             |
| `conditionals.md`       | `if` over `switch`, maps over chained ifs, no shape-guessing helpers | SHOULD           |
| `design-patterns.md`    | When to use patterns (Strategy) and when it is overengineering       | SHOULD           |
| `dangling-constants.md` | Enums over loose constants                                           | SHOULD           |
| `import-sentences.md`   | Named exports, path aliases                                          | SHOULD           |
| `typing.md`             | Strict types, no `any`/`unknown`                                     | SHOULD           |
| `testing.md`            | Testing approach: few unit tests, PBT, adversarial, e2e              | SHOULD           |
| `refactor.md`           | Ask before refactoring, leave code better                            | MUST (ask first) |

### architecture/
| File | Topic | Level |
| --- | --- | --- |
| `scope-based-organization.md` | Place files at the lowest scope that contains all consumers; `features/`, `shared/`, `core/` | MUST |

### standards/

| File                             | Topic                                            | Level  |
| -------------------------------- | ------------------------------------------------ | ------ |
| `software-creation-standards.md` | 500-line limit, modularity, final report format  | MUST   |
| `naming-conventions.md`          | Descriptive names, no single letters, `get` over `read` | MUST   |
| `git-conventions.md` | Conventional Commits 1.0.0 and my commit conventions | MUST |
| `function-parameters.md`         | Object parameter from 3 parameters               | SHOULD |
| `dry.md`                         | Extract repeated logic to helpers                | SHOULD |
| `input-validation.md`            | Allowlist, maximum limits, schema library for incoming data | MUST   |
| `performance-and-concurrency.md` | Optimized requests (no N+1, batching, concurrency), no race conditions, stress tests | MUST   |
| `testing.md`                     | Mandatory tests and validation before completion | MUST   |

### workflows/

| File                        | Topic                                            |
| --------------------------- | ------------------------------------------------ |
| `development-process.md`    | Problem, spec, tasks, implement, test, refactor  |
| `azure-devops-work-item.md` | Set Active and record the estimate before coding |

### design-patterns/

| File                            | Topic                                                             |
| ------------------------------- | ----------------------------------------------------------------- |
| `README.md`                     | Index of the 22 GoF patterns (creational, structural, behavioral) |
| `DESIGN-PATTERNS-GUIDELINES.md` | Decision rules: when to use a pattern and when not to             |

Each pattern file has Intent, Problem, When to Use, When NOT to Use, Structure, Example and Key Considerations. Source: GPT-generated summaries based on Refactoring.Guru. Read only the pattern needed.

### technology-guides/

| File                      | Topic                               |
| ------------------------- | ----------------------------------- |
| `backend/nodejs.md`       | `node:` prefix for built-in imports |
| `frontend/tailwindcss.md` | `size-*`, inline class names        |
| `languages/typescript.md` | Rule mapping and tooling for TypeScript/JavaScript |
| `languages/go.md`         | Rule mapping and tooling for Go |
| `languages/rust.md`       | Rule mapping and tooling for Rust |

### projects/
Private, per-repository rules. The folder is not published. See `projects/README.md` for the convention.

## General Instructions for Agents

- Consult the relevant files before implementing changes.
- Follow MUST, respect SHOULD unless there is a reason, state deviations in one line.
- Respond directly and concisely (`preferences/communication.md`): lead with facts/metrics, no filler.
- Existing project conventions win over generic examples, except where a MUST applies.
- A `projects/` file overrides the rest of the knowledge base inside that repository.
