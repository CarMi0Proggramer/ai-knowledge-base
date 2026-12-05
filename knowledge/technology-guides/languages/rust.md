# Rust

How the language-agnostic rules of this knowledge base map to Rust, and where Rust's own idioms win. The general rule is the source of truth unless the "Idioms and KB rules" table says otherwise.

## Rule mapping

| General rule                                                             | In Rust                                                                                                                                                                                                                          |
| ------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 3 or more parameters use one object (`standards/function-parameters.md`) | A params `struct`, or a builder when many fields are optional. Clippy `too_many_arguments` with `too-many-arguments-threshold = 2`.                                                                                              |
| No single-letter names (`standards/naming-conventions.md`)               | Applies to closure parameters, loop variables and bindings. Type parameters such as `T` are not variables and are not covered. Clippy `min_ident_chars` (a restriction lint, opt-in) with `allowed-idents-below-min-chars = []`. |
| Strict types, no dynamic types (`preferences/typing.md`)                 | Avoid `serde_json::Value` and `Box<dyn Any>` for known data. Deserialize into a `struct` with `serde`.                                                                                                                           |
| Lookup map instead of chained conditions                                 | `HashMap<Key, Value>`, or a `match` on an `enum` that returns the value.                                                                                                                                                         |
| Enum instead of loose constants (`preferences/dangling-constants.md`)    | A native `enum`. To list the variants, derive `EnumIter` from the `strum` crate or keep a `const` array next to the enum.                                                                                                        |
| Named imports, project-rooted paths (`preferences/import-sentences.md`)  | `use crate::feature::Type;`. Avoid long `super::super::` chains.                                                                                                                                                                 |
| Scope-based organization (`architecture/scope-based-organization.md`)    | Modules per feature. Visibility enforces scope: `pub(super)` for the parent, `pub(crate)` for the crate, `pub` only for the public API. Use workspace crates when a level must be compiler-enforced.                             |
| Input limits (`standards/input-validation.md`)                           | Check lengths after deserialization, or use the `validator` crate (`#[validate(length(max = 255))]`).                                                                                                                            |
| Schema library and allowlist (`standards/input-validation.md`)           | Deserialize with `serde` into a `struct` marked `#[serde(deny_unknown_fields)]` so unknown keys fail. Closed sets are an `enum` deserialized by `serde`. Limits with the `validator` crate.                                      |
| No swallowed errors (`standards/software-creation-standards.md`)         | Return `Result` and propagate with `?`. Do not use `unwrap()` outside tests and proven-infallible cases.                                                                                                                         |

## Idioms and KB rules

Where Rust's idiom and a KB preference differ, this table says which one applies in Rust.

| Topic         | Rust idiom                                                                          | KB rule                                                                           | Applies in Rust                                                                                                   |
| ------------- | ----------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Conditionals  | `match` for enums and patterns, `if let` for one case                               | `if/else` over `switch` (`preferences/conditionals.md`)                           | **Rust idiom.** Use `match` and `if let`. The compiler rejects a missing enum variant                             |
| Names         | Short closure parameters (`\|x\| ...`) are common                                   | No single-letter names                                                            | **KB rule.** Write `\|question\| question.id`. Naming style (`snake_case`, `PascalCase`) stays Rust's             |
| Dynamic types | `dyn Trait` is the normal way to get runtime polymorphism                           | No dynamic types                                                                  | **Both.** The KB rule targets `Any` and `Value` for known data, not `dyn Trait`                                   |
| Glob imports  | `use super::*;` inside `#[cfg(test)] mod tests` is idiomatic. Preludes are globbed  | Explicit imports                                                                  | **Rust idiom** in test modules and preludes. Explicit imports elsewhere                                           |
| Globals       | `OnceLock` and `LazyLock` for global state                                          | Dependency injection over a Singleton (`design-patterns/creational/singleton.md`) | **KB rule.** Pass dependencies explicitly. Use a global only for immutable, process-wide data                     |
| Builders      | The builder pattern is common for many optional fields                              | 3+ parameters use one object                                                      | **Both agree.** A params `struct`, or a builder when fields are optional                                          |
| Errors        | `Result` and `?`. Library errors with `thiserror`, application errors with `anyhow` | No swallowed errors                                                               | **Both agree**                                                                                                    |
| Tests         | Unit tests inline in `#[cfg(test)] mod tests` in the same file                      | 500-line limit counts tests                                                       | **KB rule on size.** When the file nears 500 lines, move tests to `mod tests;` in a separate file, or to `tests/` |
| Enums         | Native `enum` with data in variants                                                 | Enums over loose constants                                                        | **Rust idiom** is the Rust form of the KB rule                                                                    |

## Testing

- Unit and integration tests: `cargo test`.
- Property-based tests (preferred, see `preferences/testing.md`): `proptest` or `quickcheck`.
- Fuzzing: `cargo-fuzz`.

## Tooling

- File size: `checks/scripts/check-file-size.mjs` handles `.rs` files.
- Lints: `checks/clippy/clippy.toml` (verified locally with clippy 0.1.100).
- Run: `cargo clippy --all-targets`.
