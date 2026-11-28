# Typing

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

[SHOULD] Do not use dynamic-like types. Use a strict type strategy for services, variables and everything else.

| Dynamic type to avoid                  | Language   |
| -------------------------------------- | ---------- |
| `any`, `unknown`                       | TypeScript |
| `any`, `interface{}`, `map[string]any` | Go         |
| `serde_json::Value`, `Box<dyn Any>`    | Rust       |
| `Any`, untyped `dict`                  | Python     |
| `object`, `dynamic`                    | Java, C#   |

**Not allowed**

```
value: Dynamic = parse_json(raw_data)

function do_something(param: Dynamic)
```

**Preferred**

```
type Params { id: string }

function do_something(params: Params)

user: User = parse_json<User>(raw_data)
```

- [SHOULD] Reuse types that already exist in the project.
- [AVOID] Receiving a dynamic value and then narrowing it with helpers such as `is_record` or `is_positive_integer`. Define the type and use it. See `conditionals.md`.
