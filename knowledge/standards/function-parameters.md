# Function Parameters

Examples use pseudocode (see `../README.md`).

[SHOULD] When a function has **3 or more parameters**, use a single object (a struct, record or parameters object) instead of several positional parameters.

**Avoid**

```
function create_user(name: string, email: string, role: string)
```

**Prefer**

```
type CreateUserParams {
  name: string
  email: string
  role: string
}

function create_user(params: CreateUserParams)
```

## Equivalents

| Language   | Form                                                          |
| ---------- | ------------------------------------------------------------- |
| TypeScript | An object parameter with a typed shape                        |
| Go         | A params `struct`. For optional settings, functional options  |
| Rust       | A params `struct`, or a builder when many fields are optional |
| Python     | A `dataclass`, or keyword-only parameters                     |

## Exceptions

- [MAY] The signature is required by an external API or framework.
- [MAY] The function is a callback with a fixed signature.
- [MAY] An established convention in the project (for example a standard library interface).

Automatic check: `../../checks/README.md`.
