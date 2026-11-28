When importing functions from native nodejs modules prefer using the prefix `node:` in the import and that that module is imported in the top level of the file so a human reading the code doesn't confuse it with another library added in the `package.json`.

**Not Allowed**

```ts
import path from "path"; // People can confuse and think this is from an external library
```

**Preferred**

```ts
import path from "node:path"; // Let clean that is a nodejs library
```

## Idioms and KB rules

| Topic | Node.js idiom | Applies |
| --- | --- | --- |
| `node:` prefix | Node documents it as the way to load built-in modules, and some built-ins (`node:test`, `node:sqlite`) load only with the prefix | **Both agree.** Use `node:` everywhere |
| TypeScript run directly by Node | Node 26 runs `.ts` files by stripping types. `enum` is not supported in that mode (checked locally) | See `../languages/typescript.md`: use an `as const` object |
| Minimum version | The project requires Node 26 or newer | See `package.json` `engines` at the repository root |
