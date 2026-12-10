# TypeScript (and JavaScript)

How the language-agnostic rules of this knowledge base map to TypeScript, and where TypeScript's own idioms win. The general rule is the source of truth unless the "Idioms and KB rules" table says otherwise.

## Rule mapping

| General rule                                                             | In TypeScript                                                                                                                                                                                                                                                                  |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 3 or more parameters use one object (`standards/function-parameters.md`) | One object parameter: `function createUser(params: { name: string; email: string; role: string })`. ESLint `max-params` with `max: 2`.                                                                                                                                         |
| No single-letter names (`standards/naming-conventions.md`)               | ESLint `id-length` with `min: 2`. Applies to arrow-function parameters, `catch (apiError)`, destructuring and `for` counters (`index`). Also applies to `.vue` and `.tsx` files.                                                                                               |
| Strict types, no dynamic types (`preferences/typing.md`)                 | No `any`, no `unknown` for known data. Write an `interface`/`type` and annotate: `const user: User = JSON.parse(raw)`. `@typescript-eslint/no-explicit-any` enforces the `any` part.                                                                                           |
| `if/else` over `switch` (`preferences/conditionals.md`)                  | Applies. ESLint `no-restricted-syntax` on `SwitchStatement`.                                                                                                                                                                                                                   |
| No helpers that guess the shape of data                                  | In JavaScript `""`, `0`, `null`, `undefined` and `NaN` are falsy, so a later `if` already treats them as empty. The only common normalization is `String.prototype.trim()`. Do not write `isRecord`, `isPositiveInteger`, `readString`. Parse with the schema library instead. |
| Enum instead of loose constants (`preferences/dangling-constants.md`)    | A string `enum`. List its values with `Object.values(MyEnum)`.                                                                                                                                                                                                                 |
| Named exports, project-rooted paths (`preferences/import-sentences.md`)  | `export const Name`, not `export default`. Path aliases in `tsconfig.json` (`"paths": { "@/*": ["./src/*"] }`) instead of `../../`. ESLint `no-restricted-syntax` on `ExportDefaultDeclaration`.                                                                               |
| Built-in module imports                                                  | **[MUST]** Always use the `node:` prefix (`node:path`, `node:fs`, etc.) in all new files and new/modified imports, even in legacy repos: `technology-guides/backend/nodejs.md`.                                                                                                                               |
| Scope-based organization (`architecture/scope-based-organization.md`)    | See "Framework notes" below.                                                                                                                                                                                                                                                   |
| Input limits (`standards/input-validation.md`)                           | With `zod`: `z.string().max(255)` and `z.email().max(255)`. A type annotation does not validate at runtime.                                                                                                                                                                    |
| Schema library (`standards/input-validation.md`)                         | **`zod` by default.** Use `valibot` only when bundle size matters (browser code where tree-shaking pays off); its modular API ships only the validators you import. Derive the type with `z.infer<typeof schema>` or `v.InferOutput<typeof schema>`.                           |
| Allowlist (`standards/input-validation.md`)                              | `z.strictObject({...})` / `v.strictObject({...})` reject unknown keys (`z.object` strips them silently). Closed sets: `z.enum([...])` / `v.picklist([...])`. Files: `z.file().max(bytes).mime([...])` / `v.pipe(v.file(), v.mimeType([...]), v.maxSize(bytes))`.               |

## Idioms and KB rules

Where TypeScript's idiom and a KB preference differ, this table says which one applies in TypeScript.

| Topic              | TypeScript idiom                                                                                               | KB rule                                     | Applies in TypeScript                                                                                                                                                                                                     |
| ------------------ | -------------------------------------------------------------------------------------------------------------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Conditionals       | `switch` is common, and discriminated unions pair with `switch` and a `never` check                            | `if/else` over `switch`                     | **KB rule.** Use `if/else` or a lookup map                                                                                                                                                                                |
| Untyped input      | Prefer `unknown` over `any`, then narrow                                                                       | No `any`, no `unknown` for known data       | **KB rule.** Declare the type. For untrusted input, parse with `zod` (or `valibot` when bundle size matters) so the result is typed, instead of narrowing by hand                                                         |
| Enums              | Many teams avoid `enum` and use a union of literals or an `as const` object                                    | Enums (`preferences/dangling-constants.md`) | **KB rule** by default. **Exception:** code that Node runs directly, without a build step. Node 26 rejects `enum` there (`ERR_UNSUPPORTED_TYPESCRIPT_SYNTAX`, checked locally). Use an `as const` object, which runs fine |
| Default exports    | Some frameworks require them (Next.js pages, Vue single-file components, config files such as `eslint.config`) | Named exports                               | **Framework requirement wins.** Named exports everywhere else. ESLint reports it as a warning for this reason                                                                                                             |
| Loop counters      | `i`, `j`                                                                                                       | No single-letter names                      | **KB rule.** Write `index`                                                                                                                                                                                                |
| Function arguments | React components already receive one `props` object                                                            | 3+ parameters use one object                | **Both agree**                                                                                                                                                                                                            |
| Imports            | Relative paths are the default. Aliases need `tsconfig` and bundler setup                                      | Project-rooted paths                        | **KB rule** when the project already configures an alias. Do not add alias tooling to a project just for this                                                                                                             |
| Classes            | Functions and modules are common. Classes are normal in Angular and NestJS                                     | Patterns only when needed                   | **Follow the framework.** Angular and NestJS use classes and dependency injection                                                                                                                                         |

## Validation example

```ts
import { z } from "zod";

const ALLOWED_AVATAR_TYPES = ["image/png", "image/jpeg"] as const;
const MAX_AVATAR_BYTES = 5_000_000;

export const profileSchema = z.strictObject({
  name: z.string().max(255),
  email: z.email().max(255),
  sortBy: z.enum(["name", "createdAt"]),
});
export type Profile = z.infer<typeof profileSchema>;

export const avatarSchema = z
  .file()
  .max(MAX_AVATAR_BYTES)
  .mime([...ALLOWED_AVATAR_TYPES]);
```

The same with `valibot`, for bundle-size-sensitive code:

```ts
import * as v from "valibot";

export const profileSchema = v.strictObject({
  name: v.pipe(v.string(), v.maxLength(255)),
  email: v.pipe(v.string(), v.email(), v.maxLength(255)),
  sortBy: v.picklist(["name", "createdAt"]),
});

export const avatarSchema = v.pipe(
  v.file(),
  v.mimeType([...ALLOWED_AVATAR_TYPES]),
  v.maxSize(MAX_AVATAR_BYTES),
);
```

## Framework notes

- **Angular:** the unit of scope is a feature folder, not an `NgModule`. Standalone components replaced modules, so name the folders `features/`. Shared code goes in `shared/`, app-wide singletons in `core/`.
- **React / Vue:** `features/<name>/components`, `src/shared/components`, `src/core`.
- **Tailwind:** `technology-guides/frontend/tailwindcss.md`.

## Tooling

- ESLint fragment: `checks/eslint/kb.eslint.config.mjs` (max-lines, id-length, max-params, `switch`, default exports). Config loads. It was not run against a real project.
- Not covered by core ESLint: `@typescript-eslint/no-explicit-any`, `unicorn/prefer-node-protocol`, and `eslint-plugin-boundaries` or `dependency-cruiser` for the dependency direction.
- Property-based tests (preferred, see `preferences/testing.md`): `fast-check`, plus the connector for the project's test runner. A connector replaces the runner's `test`/`it` with a version that has `.prop`, and handles timeouts and lifecycle hooks. Import `test` and `fc` from the connector:

  | Runner                      | Install                             | Notes                                                                                                                                                                                                                                                                          |
  | --------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
  | Vitest                      | `fast-check` + `@fast-check/vitest` | Recommended by the fast-check docs. 0.6.0 needs Vitest 4.1 or newer                                                                                                                                                                                                            |
  | Jest                        | `fast-check` + `@fast-check/jest`   | 3.0.0. Peer dependencies include `@fast-check/worker`                                                                                                                                                                                                                          |
  | AVA                         | `fast-check` + `@fast-check/ava`    | 3.0.2. Needs AVA 7 or 8                                                                                                                                                                                                                                                        |
  | Bun test, Deno, `node:test` | `fast-check` only                   | No connector package exists on npm (checked `@fast-check/bun`, `deno` and `node-test`: not found), and the Bun docs say fast-check ships none. Use the manual setup: `fc.assert(fc.property(...))` inside the runner's own tests, and `fc.configureGlobal` for shared settings |

  With a connector, do not call `fc.assert` by hand. The connector's one-time random mode (`g(fc.string)` inside a normal `test`) is available when you only need non-hardcoded values without a full property.
