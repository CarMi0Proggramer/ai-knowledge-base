# DRY

Examples use pseudocode (see `../README.md`).

[SHOULD] Follow DRY (Don't Repeat Yourself). If you do the same thing twice, extract that logic into a `util`/`helper` to keep the code clean.

**Not allowed**

```
// invoice_view
function format_total(amount_in_cents: integer): string
  return "$" + format_number(amount_in_cents / 100, decimals: 2)

// cart_view
function format_price(amount_in_cents: integer): string
  return "$" + format_number(amount_in_cents / 100, decimals: 2)
```

**Preferred**

```
// money_format
function format_currency(amount_in_cents: integer): string
  return "$" + format_number(amount_in_cents / 100, decimals: 2)

// invoice_view
import { format_currency } from "money_format"

// cart_view
import { format_currency } from "money_format"
```

DRY does not justify helpers that inspect untrusted data (`is_record`, `read_string`). Validate that data with a schema library instead (`input-validation.md`).

## Where the helper lives

1. If the helper is only used inside the current module, store it at the module level.
2. If the helper is used across the app, store it at the app level.

This is the same rule as `../architecture/scope-based-organization.md`: place a file at the lowest scope that contains all its consumers, and promote it when a real second consumer appears.
