# Conditionals

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

## Prefer if/else over switch

[SHOULD] Do not use `switch`/`case` for conditions. Prefer `if / else if` with a `return` inside, because it is easier to understand.

**Applies to:** Python, PHP, JavaScript/TypeScript, Java and similar languages.

**Does not apply to:** Go and Rust. In Go, `switch` is the normal way to branch on a value. In Rust, `match` and `if let` are the normal tools, and the compiler rejects a missing `enum` variant. Use the idiomatic form there. See `../technology-guides/languages/`.

**Not allowed**

```
switch ticket.status
  case "pending":
    return true
  default:
    return false
```

**Preferred**

```
if ticket.status == "pending"
  return true
else
  return false
```

## Use a map instead of chained conditions

[SHOULD] When a value depends on a key or type and each key maps to one result, create a lookup `map` instead of a chain of conditions.

**Not allowed**

```
if kind == 1
  return new StrategyOne()
if kind == 2
  return new StrategyTwo()
if kind == 3
  return new StrategyThree()
```

**Preferred**

```
strategies_by_kind = {
  1: StrategyOne,
  2: StrategyTwo,
  3: StrategyThree,
}

strategy = strategies_by_kind[kind]
if strategy is missing
  fail("unknown kind: " + kind)
return strategy
```

## Do not write helpers that guess the shape of data

[AVOID] Functions that inspect a value to find out what it is, when you can know its shape from the code that produces it.

```
// Avoid
function is_record(value: Dynamic): boolean
function is_positive_integer(value: Dynamic): boolean
function read_string(value: Dynamic): string
function read_optional_string(value: Dynamic): optional<string>
```

Check the real shape of every object and variable your function depends on. Then you do not need to normalize it.

- In languages where empty, zero and null are falsy (JavaScript, Python), a later `if` already treats them as false. The only normalization usually needed is trimming a string.
- The same applies to JSON that comes from an external service, API, file or database. Do not check that an always-present field exists or has the type you need. Declare a `type` that describes the JSON and parse into it once.

**Not allowed**

```
parsed = parse_json(data) as Map<string, Dynamic>
return to_positive_integer(parsed["quantity"])
return read_optional_string(parsed["title"])
```

**Preferred**

```
type User { id: integer }

parsed: User = parse_json<User>(data)
return parsed.id
```

For untrusted input, parse with the schema validation library of the language: the schema is the type and the validation at once. See `../standards/input-validation.md`.
