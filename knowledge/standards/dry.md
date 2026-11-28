# DRY

Examples use pseudocode (see `../README.md`).

[SHOULD] Follow DRY (Don't Repeat Yourself). If you do the same thing twice, extract that logic into a `util`/`helper` to keep the code clean.

**Not allowed**

```
// file_one
function is_record(value)
  return value is not null and type_of(value) == "object"

// file_two
function is_record(value)
  return value is not null and type_of(value) == "object"
```

**Preferred**

```
// helpers
function is_record(value)
  return value is not null and type_of(value) == "object"

// file_one
import { is_record } from "helpers"

// file_two
import { is_record } from "helpers"
```

## Where the helper lives

1. If the helper is only used inside the current module, store it at the module level.
2. If the helper is used across the app, store it at the app level.

This is the same rule as `../architecture/scope-based-organization.md`: place a file at the lowest scope that contains all its consumers, and promote it when a real second consumer appears.
