# Bridge Pattern

## Intent
Separate an abstraction from its implementation so both can vary independently.

## Problem
Two dimensions of variation are combined in one inheritance hierarchy, causing a growing number of subclasses as each dimension changes.

## When to Use
- A concept has independent dimensions that should evolve separately.
- Subclass combinations are multiplying.
- You need to switch implementations without changing the abstraction's public API.

## When NOT to Use
- There is only one stable implementation and no realistic second axis of variation.
- Composition would add indirection without reducing complexity.

## Structure
- Abstraction: exposes the high-level API and holds a reference to an Implementor.
- Refined Abstraction: extends the high-level behavior when needed.
- Implementor: defines the implementation interface.
- Concrete Implementors: provide platform- or variant-specific behavior.

## Example
A notification abstraction (alert, reminder) delegates delivery to independent channels (email, SMS, push).

## Key Considerations
- This is deliberate composition, not simply an interface plus implementation.
- Keep the two dimensions independently meaningful.
- Dependency injection can supply the implementation.

## Reference
- [Refactoring.Guru — Bridge](https://refactoring.guru/design-patterns/bridge)
