# Decorator Pattern

## Intent
Attach additional responsibilities to an object dynamically by wrapping it, while preserving its interface.

## Problem
Subclassing for every combination of optional behavior creates a large and rigid class hierarchy.

## When to Use
- You need to add behavior to individual objects at runtime or by configuration.
- Optional features can be composed in different combinations.
- You want to extend behavior without modifying the original class.

## When NOT to Use
- A simple configuration option or one small conditional is clearer.
- The wrapper chain becomes difficult to understand or debug.
- The behavior changes the core contract rather than adding a compatible responsibility.

## Structure
- Component: common interface.
- Concrete Component: base object being extended.
- Decorator: implements the same interface and holds a component.
- Concrete Decorators: add behavior before or after delegating.

## Example
An HTTP client is wrapped with retry, logging, and metrics decorators without changing the client's core implementation.

## Key Considerations
- Preserve the wrapped object's contract and semantics.
- Make wrapper ordering explicit when order affects behavior.
- Avoid surprising side effects or excessive layers.

## Reference
- [Refactoring.Guru — Decorator](https://refactoring.guru/design-patterns/decorator)
