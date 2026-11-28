# Iterator Pattern

## Intent
Access elements of a collection sequentially without exposing its underlying representation.

## Problem
Client code depends on collection internals or each collection exposes a different traversal API.

## When to Use
- Clients need a consistent way to traverse different collection types.
- Traversal logic should be separated from collection storage.
- You need multiple traversal strategies over the same data.

## When NOT to Use
- The language's built-in iteration protocol already provides everything needed.
- A custom iterator introduces unnecessary state or complexity.

## Structure
- Iterator: defines operations such as next and hasNext (or the language equivalent).
- Concrete Iterator: tracks traversal state.
- Aggregate: exposes an iterator.
- Concrete Aggregate: creates an iterator for its collection.

## Example
A playlist exposes an iterator so clients can traverse songs without knowing whether they are stored in an array, linked list, or remote page.

## Key Considerations
- Define behavior when the collection changes during iteration.
- Prefer native language iteration protocols where available.
- Avoid exposing collection internals through iterator methods.

## Reference
- [Refactoring.Guru — Iterator](https://refactoring.guru/design-patterns/iterator)
