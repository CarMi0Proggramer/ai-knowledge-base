# Scope-Based Organization

Where a file lives is decided by who uses it. Applies to any language and framework. Language and framework forms are at the end.

## Core Rule

- [MUST] Place each file at the lowest scope level that contains all of its consumers.
- [MUST] Promote a file to a higher level only when a real consumer outside its current scope appears (the second real consumer, not a predicted one).
- [AVOID] Creating `shared/` or `core/` content in advance "because it might be reused".

## Scope Levels

From narrowest to widest:

| Level   | What lives there                                                                    | Example location  |
| ------- | ----------------------------------------------------------------------------------- | ----------------- |
| Local   | Used by a single unit (one component, one file, one function)                       | Next to that unit |
| Feature | Used by one feature and its sub-features                                            | `features/users/` |
| Shared  | Used by 2 or more features, with no domain knowledge                                | `shared/`         |
| Core    | App-wide singletons and infrastructure (auth, config, logging, database connection) | `core/`           |

## Dependency Direction

- [MUST] `feature → shared → core`. A level may import from wider levels, never from narrower ones.
- [MUST] `shared/` never imports from a feature.
- [MUST] A feature does not import from another feature. If two features need the same code, promote it to `shared/`.
- [SHOULD] Sibling sub-features communicate through the parent's public interface (its entry point), not through each other's internals.

## Features and Sub-features

- [MUST] Name the folders `features/`. Do not use `modules/` or `submodules/`.
  - "Module" already means something specific in many stacks: `NgModule` in Angular, a whole versioned repository in Go, a `mod` in Rust. The name is ambiguous.
- [MUST] A sub-feature has the same shape as a feature.
- [SHOULD] Create a nested `features/` folder inside a feature only when it has 2 or more sub-features. With one, use plain folders.

```
src/
  core/
  shared/
  features/
    users/
      <feature internals: ui, services, data access, tests>
      features/            # only when there are 2+ sub-features
        user-roles/
          <same internals>
```

## Decision Examples

| Situation                                                | Location                                                               |
| -------------------------------------------------------- | ---------------------------------------------------------------------- |
| A users panel used only by the users feature             | inside `features/users/`                                               |
| The same panel also used by the `user-roles` sub-feature | stays in `features/users/`                                             |
| Another feature (`orders`) also needs the panel          | promote to `shared/`                                                   |
| The panel contains users domain logic                    | extract the generic part to `shared/`, keep the domain part in `users` |
| Authentication, app configuration                        | `core/`                                                                |

- [AVOID] Two global places for shared code (for example `shared/` and a top-level `components/`). Use one, and follow the framework's convention.

## Language and Framework Forms

The levels and rules stay the same. Only the folder names and the way scope is enforced change.

| Stack                           | Form                                                                                                                                                                                                      |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Angular                         | `features/<name>/components`, `shared/components`, `core/`. Standalone components replaced `NgModule`.                                                                                                    |
| React, Vue                      | `features/<name>/components`, `shared/components`, `core/` (or `app/`).                                                                                                                                   |
| Go                              | `internal/<feature>/`, plus `internal/core/` for app-wide code. The compiler forbids importing `internal/` from outside the parent module, which enforces scope. Avoid packages named `util` or `common`. |
| Rust                            | A module (`mod`) per feature. Visibility enforces scope: `pub(super)`, `pub(crate)`, `pub` only for the public API. Use workspace crates when the compiler must enforce a level.                          |
| Backend services (any language) | One folder per domain feature, `shared/` for code without domain knowledge, `core/` or `infrastructure/` for app-wide code.                                                                               |

If the project already has a sound convention, follow it. Apply this rule to new code and do not move existing files in an unrelated task.

## Related

- [`../standards/dry.md`](../standards/dry.md): helpers go in the module level when used only there, and at the app level when used globally. This document generalizes that rule.
- [`../standards/software-creation-standards.md`](../standards/software-creation-standards.md): avoid generic `utils` or `common` folders without a clear owner.
