# Go

How the language-agnostic rules of this knowledge base map to Go, and where Go's own idioms win. The general rule is the source of truth unless the "Idioms and KB rules" table says otherwise.

## Rule mapping

| General rule                                                             | In Go                                                                                                                                                                                                                                                       |
| ------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 3 or more parameters use one object (`standards/function-parameters.md`) | A params `struct` (`CreateUserParams`). For many optional settings, functional options. `revive` rule `argument-limit`.                                                                                                                                     |
| Strict types, no dynamic types (`preferences/typing.md`)                 | Avoid `any`/`interface{}` and `map[string]any` for known data. Unmarshal into a `struct` with `json.Unmarshal`.                                                                                                                                             |
| Lookup map instead of chained conditions                                 | `map[Kind]Handler`, then check the second return value (`handler, found := handlers[kind]`).                                                                                                                                                                |
| Enum instead of loose constants (`preferences/dangling-constants.md`)    | A named type with typed constants (`type Provider string`, `iota` for integers). Go cannot list constants by reflection, so keep an explicit slice next to the constants.                                                                                   |
| Named imports, project-rooted paths (`preferences/import-sentences.md`)  | Imports always use the full module path, so there is no relative climbing. Avoid dot imports (`revive` `dot-imports`).                                                                                                                                      |
| Scope-based organization (`architecture/scope-based-organization.md`)    | `internal/<feature>/` for each feature. The compiler forbids importing `internal/` from outside the parent module, which enforces scope. Avoid packages named `util` or `common`.                                                                           |
| Input limits (`standards/input-validation.md`)                           | Check lengths after unmarshalling, or use `go-playground/validator` (`validate:"max=255"`).                                                                                                                                                                 |
| Schema library and allowlist (`standards/input-validation.md`)           | Decode into a `struct` with `json.Decoder` and call `DisallowUnknownFields()` so unknown keys fail. Validate with `go-playground/validator`; closed sets with `oneof=name created_at`. Files: check `http.DetectContentType` and size against an allowlist. |
| No swallowed errors (`standards/software-creation-standards.md`)         | Check every returned `error`. Linter: `errcheck`.                                                                                                                                                                                                           |

## Idioms and KB rules

Where Go's idiom and a KB preference differ, this table says which one applies in Go.

| Topic        | Go idiom                                                                                                                                        | KB rule                                                               | Applies in Go                                                                           |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Names        | Short receiver names (`s *Server`), short names in small scopes (`i`, `r io.Reader`), `err` for errors. Packages are short, lowercase, one word | No single-letter names (`standards/naming-conventions.md`)            | **Go idiom.** The naming rule does not apply to Go. `varnamelen` is the matching linter |
| Conditionals | `switch` is the normal way to branch on a value                                                                                                 | `if/else` over `switch` (`preferences/conditionals.md`)               | **Go idiom.** Use `switch`. For enum-like constants enable the `exhaustive` linter      |
| Errors       | Errors are values. `if err != nil { return fmt.Errorf("...: %w", err) }`                                                                        | No swallowed errors                                                   | **Both agree.** Always return or handle, and wrap with `%w`                             |
| Context      | `ctx context.Context` is the first parameter. Do not store a context in a struct                                                                | 3+ parameters use one object                                          | **Both.** `Create(ctx, params CreateUserParams)`. The context stays outside the struct  |
| Interfaces   | Small interfaces, defined by the consumer. "Accept interfaces, return structs"                                                                  | Patterns only when needed (`preferences/design-patterns.md`)          | **Both agree.** A Strategy is usually a function type or a one-method interface         |
| Constants    | `iota` with a named type                                                                                                                        | Enums (`preferences/dangling-constants.md`)                           | **Go idiom** is the Go form of the KB rule                                              |
| Tests        | Table-driven tests, files `*_test.go` next to the code                                                                                          | Few unit tests, prefer feature-level tests (`preferences/testing.md`) | **Both.** Table-driven tests for pure helpers. Feature-level tests for services         |
| File size    | No official limit                                                                                                                               | 500 lines (`standards/software-creation-standards.md`)                | **KB rule.** Split by responsibility into files of the same package                     |

## Testing

- Unit and integration tests: `go test ./...`.
- Property-based tests (preferred, see `preferences/testing.md`): `testing/quick` from the standard library.
- Fuzzing: native `go test -fuzz`.

## Tooling

- File size: `checks/scripts/check-file-size.mjs` handles `.go` files. `funlen` limits function length, not file length.
- Lint: `golangci-lint`. The linters named in this file exist in its catalog. No config fragment is shipped yet because none was run locally.
