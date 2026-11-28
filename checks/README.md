# Checks

Automatic verification of the KB rules that a tool can decide. Rules that need judgment are covered by the `kb-code-review` skill.

The checks are layered by language support:

- **Any language:** scripts in `scripts/`. They need Node.js 26 or newer and nothing else.
- **Per language:** lint configuration for the language's own linter. The mapping from each rule to each language is in `knowledge/technology-guides/languages/`.

## Any language

| Rule                   | Level | Tool                          | Status                                                                                           |
| ---------------------- | ----- | ----------------------------- | ------------------------------------------------------------------------------------------------ |
| 500-line file limit    | MUST  | `scripts/check-file-size.mjs` | Tested. Counts `.js .ts .tsx .vue .svelte .py .go .rs .java .cs .php .rb .kt .swift` and similar |
| Skills are well formed | MUST  | `scripts/validate-skills.mjs` | Tested                                                                                           |

## Per language

| Rule                                           | Level  | TypeScript                                         | Go                                                  | Rust                                     |
| ---------------------------------------------- | ------ | -------------------------------------------------- | --------------------------------------------------- | ---------------------------------------- |
| No single-letter names                         | MUST   | ESLint `id-length`                                 | Not applicable. Go style wins (short names)         | clippy `min_ident_chars`                 |
| 3+ parameters use an object                    | SHOULD | ESLint `max-params` (warn)                         | `revive` rule `argument-limit`                      | clippy `too_many_arguments`              |
| `if/else` over `switch`                        | SHOULD | ESLint `no-restricted-syntax` (warn)               | Not applicable. `switch` is idiomatic (`exhaustive`) | Not applicable. `match` is idiomatic     |
| Named over default exports                     | SHOULD | ESLint `no-restricted-syntax` (warn)               | Not applicable                                      | Not applicable                           |
| No dynamic types                               | SHOULD | `@typescript-eslint/no-explicit-any`               | Review (`any`, `interface{}`)                       | Review (`serde_json::Value`)             |
| Errors are not swallowed                       | MUST   | Review                                             | `errcheck`                                          | Return `Result`, review `unwrap()`       |
| Dependency direction `feature → shared → core` | MUST   | `eslint-plugin-boundaries` or `dependency-cruiser` | `internal/` is enforced by the compiler             | `pub(super)` and `pub(crate)` visibility |
| Maximum length on input                        | MUST   | Review (`zod` `.max()`)                            | Review (`validator` `max=`)                         | Review (`validator` `length(max=)`)      |

What ships and how well it is verified:

| File                          | Verification                                                                                                                                            |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `eslint/kb.eslint.config.mjs` | The config loads as a module. Not run against a real project.                                                                                           |
| `clippy/clippy.toml`          | Verified with clippy 0.1.100: `too_many_arguments` fires at 3 parameters, and `min_ident_chars` flags `x` and `q` once the allowed-names list is empty. |
| Go                            | No config shipped. The linters named above exist in the `golangci-lint` and `revive` documentation. Nothing was run locally.                            |

## Usage

```bash
node checks/scripts/check-file-size.mjs <project-root> [--max 500] [--ignore generated,legacy]
node checks/scripts/validate-skills.mjs
node --test "checks/tests/*.test.mjs"
```

Exit codes: `0` ok, `1` violations found, `2` invalid arguments.

`check-file-size.mjs` skips `node_modules`, `dist`, `build`, `coverage`, `vendor`, `target`, `*.min.js` and symbolic links, and counts only source extensions. Generated code in other folders must be passed with `--ignore`.

### TypeScript

```js
// eslint.config.mjs of a project
import kbConfig from "<KB_HOME>/checks/eslint/kb.eslint.config.mjs";
import projectConfig from "./eslint.project.config.mjs";
export default [...kbConfig, ...projectConfig];
```

The fragment has no dependencies and no parser. The project config must provide the parser for TypeScript or Vue.

### Rust

Copy `clippy/clippy.toml` to the project root and enable the lints in `Cargo.toml`:

```toml
[lints.clippy]
too_many_arguments = "warn"
min_ident_chars = "warn"
```

Then run `cargo clippy --all-targets`.
