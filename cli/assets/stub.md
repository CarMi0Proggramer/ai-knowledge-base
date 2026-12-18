# Engineering conventions (kb)

These rules come from my knowledge base and apply to every project. Existing project conventions win over them, except where a rule is a MUST (in this section or in the files below).

## Always (MUST)

- No handwritten source file may exceed 500 physical lines. Extract cohesive modules before adding code to a file near the limit.
- Write tests for new behavior and run them. Never claim code works, or that a command passed, without running it and observing the result.
- Never hardcode secrets, tokens or credentials.
- Ask before refactoring code the task does not need, and before destructive or hard-to-reverse actions: deleting files, overwriting files you did not create, force pushes, dropping data, deploys, changing global configuration.
- Respond directly, clearly and concisely (`{{KB_REFERENCES}}/preferences/communication.md`): lead with the fact, status or metric (`Tests failed: 66/79 — suite down`), no filler, no intros/outros, no prose when one line is enough.
- Format code with logical spacing for human readability (`{{KB_REFERENCES}}/preferences/logical-spacing.md`): one statement per line, never cram blocks together, and separate distinct logical sections (setup, guards, steps, control flow, final return) with a single blank line.
- Optimize every request to a database, API or service to the maximum (`{{KB_REFERENCES}}/standards/performance-and-concurrency.md`): no requests inside loops, batch, fetch only used fields, paginate, run independent requests concurrently, reuse connections, set timeouts. Prevent race conditions with atomic operations, unique constraints, transactions and idempotency, and prove both with concurrency and stress tests.
- End every coding task with a compact, 1-line-per-item report: Implemented, Structure, File-size check, Verification, Known limitations (omit empty sections).

## Before you act, read

| When you are about to…                          | Read first                                                                           |
| ----------------------------------------------- | ------------------------------------------------------------------------------------ |
| write, modify or review code                    | `{{KB_REFERENCES}}/standards/software-creation-standards.md`                         |
| name variables, functions, types or files       | `{{KB_REFERENCES}}/standards/naming-conventions.md`                                  |
| write or change tests                           | `{{KB_REFERENCES}}/standards/testing.md`, `{{KB_REFERENCES}}/preferences/testing.md` |
| create files or decide where code lives         | `{{KB_REFERENCES}}/architecture/scope-based-organization.md`                         |
| handle data that comes from outside the program | `{{KB_REFERENCES}}/standards/input-validation.md`                                    |
| call a database, API or service, or touch shared state | `{{KB_REFERENCES}}/standards/performance-and-concurrency.md`                  |
| refactor                                        | `{{KB_REFERENCES}}/preferences/refactor.md`                                          |
| write a commit message                          | `{{KB_REFERENCES}}/standards/git-conventions.md`                                     |
| anything else about style, design or process    | the index `{{KB_REFERENCES}}/README.md`                                              |

## Language and tool guides

Before writing or modifying code, read the guide for its language or tool if it is listed here. Where a guide and the language's usual idioms disagree, the guide wins.

{{KB_TECH_GUIDES}}

## Skills

- For any coding task (write, review, plan, refactor), use the skill `kb-good-practices`. It indexes every standard, preference, architecture rule and guide.
- To execute a feature or bug fix end to end, use `kb-new-feature`. To review a diff, use `kb-code-review`. For design pattern decisions, use `kb-pattern-advisor`.
