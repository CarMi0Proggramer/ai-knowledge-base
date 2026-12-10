# Node.js

- [MUST] Always use the `node:` prefix when importing built-in Node.js modules (for example `node:path`, `node:fs`, `node:crypto`), and keep those imports at the top level of the file so readers can tell built-ins apart from packages in `package.json`.
- [MUST] Apply this rule in all new files and all new or modified imports, even in legacy repositories where older files omit `node:`. Existing legacy conventions do not override a MUST rule. Do not rewrite untouched legacy files unless asked.

**Not Allowed**

```ts
import path from "path"; // Easy to confuse with a package from package.json
```

**Preferred**

```ts
import path from "node:path"; // Clearly a built-in Node.js module
```

## Idioms and KB rules

| Topic | Node.js idiom | Applies |
| --- | --- | --- |
| `node:` prefix | Node documents it as the way to load built-in modules, and some built-ins (`node:test`, `node:sqlite`) load only with the prefix | **Both agree (MUST).** Use `node:` in all new files and new/modified imports, even in legacy codebases |
| TypeScript run directly by Node | Node 26 runs `.ts` files by stripping types. `enum` is not supported in that mode (checked locally) | See `../languages/typescript.md`: use an `as const` object |
| Minimum version | The project requires Node 26 or newer | See `package.json` `engines` at the repository root |
