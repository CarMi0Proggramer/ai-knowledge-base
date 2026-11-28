# Flyweight Pattern

## Intent
Reduce memory usage by sharing common, intrinsic state among many fine-grained objects.

## Problem
A large number of similar objects duplicate data that could be shared, consuming excessive memory.

## When to Use
- The application creates very many similar objects.
- A significant portion of object state is identical and immutable/shareable.
- Profiling shows memory pressure caused by duplicated object data.

## When NOT to Use
- There are few objects or memory is not a real concern.
- The state cannot be safely separated into shared and per-instance parts.

## Structure
- Flyweight: defines the shared object interface.
- Concrete Flyweight: stores intrinsic shared state.
- Context: stores extrinsic state specific to each usage.
- Flyweight Factory: reuses existing flyweights where possible.

## Example
A text renderer shares font glyph data across many character occurrences while keeping position and formatting per occurrence.

## Key Considerations
- Separate intrinsic state from extrinsic state carefully.
- Shared state should generally be immutable or safely synchronized.
- Measure memory and complexity before introducing the pattern.

## Reference
- [Refactoring.Guru — Flyweight](https://refactoring.guru/design-patterns/flyweight)
