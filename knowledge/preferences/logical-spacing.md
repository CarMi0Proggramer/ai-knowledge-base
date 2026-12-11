# Logical Spacing

Examples use pseudocode (see `../README.md`). Write code with logical vertical spacing and line breaks so a human can scan and review it without manually reformatting.

## Rules

- [MUST] Put one statement per line with proper indentation and spacing around braces and operators. Never cram multiple statements onto one line or collapse blocks into dense walls of code.
- [MUST] Separate distinct logical sections inside functions and files with a single blank line:
  - Setup / declarations vs. validation and guard clauses
  - Guard clauses / early returns vs. main logic
  - Distinct workflow steps (e.g., fetch, transform, persist)
  - Control-flow blocks (`if`, loops) vs. surrounding statements
  - Main logic vs. the final `return` statement (when the function is more than a few lines)
  - Import groups, top-level types, constants, and functions
- [MUST] Never strip logical blank lines or compress statements to stay under the 500-line file limit. Extract cohesive modules instead (see `../standards/software-creation-standards.md`).
- [AVOID] Multiple consecutive blank lines, or inserting a blank line between every single line of tightly related declarations.
- [SHOULD] Keep trivial 1–3 line functions compact without unnecessary internal blank lines.
- [SHOULD] Follow the project's formatter (Prettier, `rustfmt`, `gofmt`, etc.) when present. Formatters normalize indentation and collapse double blank lines while preserving single logical blank lines.

## Examples

### Crammed statements (not allowed)

```
function process_order(order_id: string): Receipt {
  order = order_repository.find(order_id); if order is missing { fail("order not found") }
  subtotal = calculate_subtotal(order.items); tax = subtotal * TAX_RATE; total = subtotal + tax
  receipt = payment_gateway.charge(order.customer_id, total); order_repository.mark_paid(order.id)
  return receipt
}
```

### Wall of text with no logical breaks (not allowed)

```
function process_order(order_id: string): Receipt {
  order = order_repository.find(order_id)
  if order is missing {
    fail("order not found")
  }
  subtotal = calculate_subtotal(order.items)
  tax = subtotal * TAX_RATE
  total = subtotal + tax
  receipt = payment_gateway.charge(order.customer_id, total)
  order_repository.mark_paid(order.id)
  return receipt
}
```

### Preferred

```
function process_order(order_id: string): Receipt {
  order = order_repository.find(order_id)
  if order is missing {
    fail("order not found")
  }

  subtotal = calculate_subtotal(order.items)
  tax = subtotal * TAX_RATE
  total = subtotal + tax

  receipt = payment_gateway.charge(order.customer_id, total)
  order_repository.mark_paid(order.id)

  return receipt
}
```
