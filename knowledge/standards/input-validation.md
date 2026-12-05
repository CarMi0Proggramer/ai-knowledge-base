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

## Allowlist what is accepted, reject the rest

[MUST] Define exactly what the system accepts and reject everything else. Never try to list what is forbidden (denylist). A denylist always misses something, and every value that slips through is a possible injection, exploit or unhandled error.

- [MUST] Declare every accepted field of a body, query string, header or form. An unknown field is rejected with a client error (4xx). Do not ignore it silently and do not pass it through.
- [MUST] Restrict values with a closed set when one exists: enum values, sort columns, filter operators, redirect targets, file types.
- [MUST] For file uploads, allow a closed list of types and check both the extension and the declared MIME type. Also set a maximum size. Never block types one by one (`.html`, `.exe`): `.htm`, `.svg`, `.xhtml`, `.HTML` or `photo.jpg.html` get through.

**Not allowed**

```
// Denylist: anything not listed is accepted
forbidden_extensions = [".html", ".exe"]
if extension_of(upload.name) in forbidden_extensions
  fail("file type not allowed")

// Extra fields are accepted and reach the database
user = parse_json<User>(request.body)
database.update(user_id, request.body)
```

**Preferred**

```
enum AllowedImageType {
  Png = "image/png",
  Jpeg = "image/jpeg",
}

upload_schema = file()
  .mime_type(values_of(AllowedImageType))
  .max_size(5_000_000)

profile_schema = strict_object({          // unknown fields are an error
  display_name: string().max_length(80),
  sort_by: enum("name", "created_at"),
})
```

## Validate with a schema library

[MUST] Validate untrusted input with the schema validation library of the language. Do not write hand-made type guards (`is_record`, `is_positive_integer`, `read_string`). Hand-made guards miss cases, get duplicated across the code and drift from the real type. A schema parses the input once, at the boundary, and returns a typed value.

- [MUST] One schema per input, defined next to the boundary that receives it (route, handler, file reader). Code behind the boundary receives the typed value and does not check its shape again.
- [MUST] The schema applies the allowlist and the maximum limits above in the same place.
- [SHOULD] Derive the type from the schema when the library supports it, so the type and the validation cannot drift.

**Not allowed**

```
function is_record(value: Dynamic): boolean
function read_display_name(value: Dynamic): string

body = parse_json(request.body)
if not is_record(body)
  fail("invalid body")
display_name = read_display_name(body["display_name"])
```

**Preferred**

```
profile = profile_schema.parse(request.body)   // fails with a 4xx on invalid input
update_profile(profile)                        // typed value from here on
```

Libraries per language (TypeScript `zod` or `valibot`, Go `validator`, Rust `serde` and `validator`): `../technology-guides/languages/`.
