# Git Conventions

## Commit messages: Conventional Commits 1.0.0

Spec: https://www.conventionalcommits.org/en/v1.0.0/

```
<type>[optional scope][!]: <description>

[optional body]

[optional footer(s)]
```

### Required by the spec

- [MUST] Start with a type (noun), then the optional scope, the optional `!`, and a colon followed by a space.
- [MUST] Use `feat` for a new feature and `fix` for a bug fix.
- [MUST] Put a description right after the colon and space. It is a short summary of the change.
- [MUST] Separate the body from the description with one blank line. The body is free-form.
- [MUST] Separate footers from the body with one blank line. A footer is `Token: value` or `Token #value`, and the token uses `-` instead of spaces (`Reviewed-by`).
- [MUST] Mark a breaking change with `!` before the colon, or with a `BREAKING CHANGE: <description>` footer (uppercase). Either is enough. Both are allowed.
- [MUST] Write the scope as a noun for a section of the codebase, in parentheses: `fix(parser): ...`.

### Types

`feat` and `fix` are the only types with meaning for versioning (`feat` is MINOR, `fix` is PATCH, a breaking change is MAJOR). The other types are not defined by the spec. I use the set recommended by `@commitlint/config-conventional`:

| Type | Use for |
| --- | --- |
| `feat` | New behavior for users |
| `fix` | Bug fix |
| `refactor` | Code change that neither fixes a bug nor adds behavior |
| `perf` | Performance improvement |
| `test` | Adding or fixing tests |
| `docs` | Documentation only |
| `style` | Formatting only, no logic change |
| `build` | Build system or dependencies |
| `ci` | CI configuration |
| `chore` | Maintenance that fits nowhere else |
| `revert` | Reverts earlier commits. Add a `Refs: <sha>` footer |

### My conventions on top of the spec

The spec does not require these. They keep the history consistent.

- [SHOULD] Lowercase type and scope.
- [SHOULD] Description in the imperative, present tense ("add", not "added"), no trailing period, about 72 characters at most.
- [SHOULD] One logical change per commit. If a change fits two types, make two commits.
- [SHOULD] Reuse the scopes already present in the repository (`git log --oneline`) before inventing a new one.
- [SHOULD] Explain why in the body when the reason is not obvious from the diff.
- [AVOID] Messages such as `fix stuff`, `wip`, `update`.
- [MAY] Squash a pull request and write the final message in this format.

### Examples

```
feat(users): add role filter to the users panel
```

```
fix: prevent racing of requests

Introduce a request id and a reference to the latest request. Dismiss
incoming responses other than from the latest request.

Refs: #123
```

```
feat(api)!: remove the v1 endpoints

BREAKING CHANGE: clients must call the v2 endpoints.
```

```
revert: remove the retry wrapper

Refs: 676104e
```

## Project overrides

Before committing, look for `$KB_HOME/knowledge/projects/<project>/commit-messages.md`, where `<project>` is the repository folder name.

- [MUST] If the file exists, read it and apply it on top of this document. Where they conflict, the project file wins.
- [MUST] If it does not exist, use only this document.
- [MUST] If the project file requires data you do not have (for example a work item number), ask. Do not invent it.

`projects/` is private and may be missing in a clone. See `../projects/README.md`.
