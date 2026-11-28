# Mediator Pattern

## Intent
Centralize complex communication between related objects so they do not depend on each other directly.

## Problem
Many components reference and coordinate one another, creating a web of dependencies that is hard to change.

## When to Use
- Several components interact through complex, many-to-many rules.
- Changes in one component require updates across many others.
- You need to centralize coordination while keeping components focused.

## When NOT to Use
- Only two objects communicate through a simple direct call.
- The mediator becomes a god object containing all business logic.

## Structure
- Mediator: defines the communication contract.
- Concrete Mediator: coordinates interactions among colleagues.
- Colleagues: notify the mediator about events and respond to coordination.

## Example
A form dialog mediator enables or disables fields based on other fields' values, rather than making every field reference every other field.

## Key Considerations
- Keep the mediator focused on coordination, not owning every component's domain logic.
- Avoid replacing a clear event-driven design with unnecessary centralization.
- Test interaction rules independently.

## Reference
- [Refactoring.Guru — Mediator](https://refactoring.guru/design-patterns/mediator)
