---
name: kb-good-practices
description: Use when writing, reviewing, planning or refactoring code. Points to my engineering standards, preferences, architecture rules, workflows and language guides, and says which file to read for each kind of task.
---
# KB Good Practices

Index of my engineering knowledge base. Every file listed here lives in `{{KB_REFERENCES}}/`. Read only the files that match the task, not the whole folder.

## How to apply the rules

- **MUST** is mandatory. **SHOULD** is recommended: deviate only with a reason and say why. **MAY** is optional. **AVOID** means do not, unless justified.
- The repository's own conventions win over these generic rules, except where a rule is a MUST.
- The always-on MUST rules (500-line limit, tests, no secrets, ask before destructive actions, direct/concise responses, logical code spacing, optimized requests without race conditions, compact final report) are also in `CLAUDE.md`, the steering file or the rules file. They apply even if you read nothing here.
- When unsure which file applies, read the index `{{KB_REFERENCES}}/README.md`.

## Read before you act

| When you are about to…                                 | Read                                                                                 |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| write, modify or review any code                       | `{{KB_REFERENCES}}/standards/software-creation-standards.md`                         |
| respond, report results or ask questions               | `{{KB_REFERENCES}}/preferences/communication.md`                                     |
| format code and separate logical blocks                | `{{KB_REFERENCES}}/preferences/logical-spacing.md`                                   |
| name variables, functions, types or files              | `{{KB_REFERENCES}}/standards/naming-conventions.md`                                  |
| write a function with three or more parameters         | `{{KB_REFERENCES}}/standards/function-parameters.md`                                 |
| handle data that comes from outside the program        | `{{KB_REFERENCES}}/standards/input-validation.md`                                    |
| call a database, API or service, or touch shared state | `{{KB_REFERENCES}}/standards/performance-and-concurrency.md`                         |
| write or change tests                                  | `{{KB_REFERENCES}}/standards/testing.md`, `{{KB_REFERENCES}}/preferences/testing.md` |
| copy logic or extract a helper                         | `{{KB_REFERENCES}}/standards/dry.md`                                                 |
| write a commit message                                 | `{{KB_REFERENCES}}/standards/git-conventions.md`                                     |
| create files or decide where code lives                | `{{KB_REFERENCES}}/architecture/scope-based-organization.md`                         |
| refactor, or notice something worth refactoring        | `{{KB_REFERENCES}}/preferences/refactor.md`                                          |
| write conditionals or branching logic                  | `{{KB_REFERENCES}}/preferences/conditionals.md`                                      |
| add constants or closed sets of values                 | `{{KB_REFERENCES}}/preferences/dangling-constants.md`                                |
| decide on types                                        | `{{KB_REFERENCES}}/preferences/typing.md`                                            |
| write imports or exports                               | `{{KB_REFERENCES}}/preferences/import-sentences.md`                                  |
| make a general design decision                         | `{{KB_REFERENCES}}/preferences/principles.md`                                        |
| consider a design pattern                              | `{{KB_REFERENCES}}/preferences/design-patterns.md`                                   |
| plan or execute a feature end to end                   | `{{KB_REFERENCES}}/workflows/development-process.md`                                 |
| start work on an Azure DevOps work item                | `{{KB_REFERENCES}}/workflows/azure-devops-work-item.md`                              |

## Language and tool guides

Read the guide for the language or tool you are touching. Where a guide and the general rules disagree, its "Idioms and KB rules" table says which one applies.

| Code in…                | Read                                                            |
| ----------------------- | --------------------------------------------------------------- |
| TypeScript / JavaScript | `{{KB_REFERENCES}}/technology-guides/languages/typescript.md`   |
| Go                      | `{{KB_REFERENCES}}/technology-guides/languages/go.md`           |
| Rust                    | `{{KB_REFERENCES}}/technology-guides/languages/rust.md`         |
| Node.js backends        | `{{KB_REFERENCES}}/technology-guides/backend/nodejs.md`         |
| Tailwind CSS            | `{{KB_REFERENCES}}/technology-guides/frontend/tailwindcss.md`   |

## Design patterns (only on demand)

Read these only when a pattern is actually being considered, not by default:

- `{{KB_REFERENCES}}/design-patterns/DESIGN-PATTERNS-GUIDELINES.md`: when a pattern is worth it and when it is overengineering.
- `{{KB_REFERENCES}}/design-patterns/README.md`: index of the 22 GoF patterns. Open only the one pattern file you need.

For a full pattern decision, use the skill `kb-pattern-advisor`.
