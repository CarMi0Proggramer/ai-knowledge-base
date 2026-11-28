# Dangling Constants

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

[SHOULD] When a set of constant values can grow later, use an `enum` instead of loose constants. When you need the list of values, use the language's way to list the variants of an enum.

**Not allowed**

```
const CLOUD_MESSAGING_PROVIDER = "cloud_api"

const CLOUD_PROVIDERS = [
  CLOUD_MESSAGING_PROVIDER,
  // ... another provider
]
```

**Preferred**

```
enum MessagingProvider {
  Cloud = "cloud_api",
  Local = "local",
}

const CLOUD_PROVIDERS = values_of(MessagingProvider)
  .filter(provider -> provider != MessagingProvider.Local)
```

`values_of` stands for the language's equivalent: `Object.values` in TypeScript, `strum::EnumIter` or an explicit array in Rust, an explicit slice next to the constants in Go. See `../technology-guides/languages/`.
