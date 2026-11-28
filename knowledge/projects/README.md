# Projects

Private rules for individual repositories. Everything in this folder except this file is ignored by git and is not published with the public repository.

## Convention

- One folder per repository, named like the repository folder (`projects/my-app/`).
- Each file is named after the topic it overrides, and each starts with a **Scope** section that states which workspace it applies to.
- A project file overrides the same topic in the rest of the knowledge base, inside that repository only.

| File | Overrides | Read by |
| --- | --- | --- |
| `commit-messages.md` | `standards/git-conventions.md` | `kb-new-feature` (Commit step) |

Other file names are free (`testing.md`, `migrations.md`, ...). Agents read the files in the matching folder whose scope fits the current repository.

## Keeping it private and backed up

Because git ignores this folder, it is not versioned by this repository. To version it, make this folder its own private repository (`git init` inside it, with a private remote). The parent repository ignores it, so the two never mix.

## Example `commit-messages.md`

```markdown
# my-app — Commit messages

## Scope
Applies only when the workspace is `~/projects/my-app`.

## Rule
- [MUST] The first line ends with the tracker id: `feat(chat): add quick replies (#1234)`.
- [MUST] If the id is unknown, ask. Do not invent it.
```
