# Naming Conventions

Applies to every language and framework, except where a language guide says its own idiom wins. Examples use pseudocode (see `../README.md`). Apply the casing style of the language in use (`camelCase`, `snake_case`, `PascalCase`) and keep the rules below on top of it. Language forms and exceptions are in `../technology-guides/languages/`.

## Core Rule

- [MUST] Do not use single-letter names for variables, parameters, destructured fields, error variables or lambda arguments. This includes test files.
- [MUST] Name what the value **is**, not where it sits in the code. `question` instead of `q`, `database` instead of `db`.
- [MUST] Do not use abbreviations unless they are universal in the domain (`id`, `url`, `http`).
- [AVOID] Prefixes or suffixes that only encode visibility, such as `_db`. Use the language's visibility keywords or module scope.
- [SHOULD] Use `get` (not `read`) for functions and methods that retrieve domain entities, properties, identifiers or values (`get_user`, `get_user_name`, `get_connection_id`, `get_address`). Reserve `read` for actual I/O or streaming operations (`read_file`, `read_bytes`, `read_stream`).
- [MAY] Type parameters (`T`) are not variables and are not covered.

**Go is the exception for short names.** Go style uses short receiver names, short names in small scopes and `err`. In Go, follow Go style and the short-name rule does not apply (`../technology-guides/languages/go.md`). In every other language the rule applies even if the style prefers short names (Rust closures, Python comprehensions). Existing code keeps its names unless the file is being refactored.

### Exception

- [MAY] A plain counter in a `for` loop when the purpose is obvious. It is still better to write `index`, not `i`.

```
for index in range(0, total_items)
```

## Variables and Parameters

| Forbidden                        | Required                                              |
| -------------------------------- | ----------------------------------------------------- |
| `db = open_database()`           | `database = open_database()`                          |
| `_db: optional<Database> = none` | `database_instance: optional<Database> = none`        |
| `questions.filter(q -> ...)`     | `questions.filter(question -> ...)`                   |
| `questions.map(q -> q.id)`       | `questions.map(question -> question.id)`              |
| `answers.map((a, i) -> ...)`     | `answers.map((existing_answer, answer_index) -> ...)` |
| `row = rows[0]`                  | `submission_row = rows[0]`                            |
| `map = new Map()`                | `answers_by_question = new Map()`                     |
| `now = ...`                      | `current_timestamp = ...` or `created_at = ...`       |
| `raw = error.errors`             | `backend_errors = api_error.errors`                   |

Generic names such as `data`, `item`, `row`, `map`, `list`, `value`, `result`, `temp` are also vague. Add the domain term (`submission_row`, `answers_by_question`, `pending_items`).

## Loop Variables and Destructuring

```
// Forbidden
for each (k, v) in restored
  answers.set(k, v)

(execution_question_id, value) = entry

// Required
for each (question_id, answer_value) in restored_answers
  answers.set(question_id, answer_value)

(execution_question_id, answer_value) = entry
```

## Error Variables

Name the error after what was caught, not `e` or `err`.

```
// Forbidden
catch e
catch err

// Required
catch api_error
catch database_error
catch parse_error
catch caught_error      // when the origin is unknown
```

In languages where errors are plain return values, the same applies to the variable that holds them, except in Go, which keeps `err`.

## Retrieval Functions and Getters

- [SHOULD] Use `get` for functions and methods that retrieve a domain entity, property, identifier or value (`get_user`, `get_user_name`, `get_connection_id`, `get_address`), or a more specific verb when it fits better (`find_user`, `fetch_user`).
- [AVOID] Naming value or entity retrievals with `read` (`read_user`, `read_connection_id`, `read_address`).
- [MAY] Use `read` only for genuine I/O, buffer or stream operations (`read_file`, `read_bytes`, `read_stream`, `read_line`).

| Avoid                  | Preferred             |
| ---------------------- | --------------------- |
| `read_user()`          | `get_user()`          |
| `read_user_name()`     | `get_user_name()`     |
| `read_connection_id()` | `get_connection_id()` |
| `read_address()`       | `get_address()`       |

Apply the language's casing (`getUser`, `getUserName`, `getConnectionId`, `getAddress` in `camelCase`). In languages whose idiom omits `get` on simple field accessors (such as Go `user.Name()` or Rust `user.name()`), follow the language idiom for struct/type accessors, and still avoid `read` for non-I/O retrieval.

## Why

- **Single Responsibility:** if a value cannot be named without a single letter, the function usually does too much.
- **Open/Closed:** readable code is easier to extend, and opaque names hide coupling.
- **Interface Segregation:** meaningful parameter names make contracts self-documenting.
- **Dependency Inversion:** a name like `database_instance` signals a dependency on a concept, not on an implementation detail.

## Scope of Enforcement

- All handwritten source files (`.ts`, `.tsx`, `.js`, `.vue`, `.py`, `.go`, `.rs`, `.java`, `.cs`, `.php`, and equivalents), including `<script>` blocks in single-file components.
- All test files and fixtures.
- Not applied to generated, vendored or compiled files.
- Legacy code: do not rename existing names as part of an unrelated task. Apply the rule to new and modified code, and ask before a broad rename (see `../preferences/refactor.md`).
