# Input Validation

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

[MUST] When validating data that enters the app, always set a maximum limit, to avoid exploits.

Example: a `varchar(255)` column accepts at most 255 characters. If the endpoint accepts more, the database call fails and the endpoint returns status 500. An attacker can trigger that on purpose.

**Not allowed**

```
// No maximum, so an attacker can send a huge value
schema = object({
  name:  string(),
  email: email(),
})
```

An attack needs only one request with a very long value:

```
POST /api
{ "name": "<a string of 100,000 characters>" }
```

**Preferred**

```
schema = object({
  name:  string().max_length(255),
  email: email().max_length(255),
})
```

- [MUST] Apply a maximum to every string, array and number that comes from outside the system, not only to the ones that map to a database column.
- [SHOULD] Take the limit from the real storage or protocol limit (column size, header size, message size).
- [SHOULD] Reject the request with a client error (4xx) before reaching the database.

Language forms (TypeScript with `zod`, Go with `validator`, Rust with `validator`): `../technology-guides/languages/`.
