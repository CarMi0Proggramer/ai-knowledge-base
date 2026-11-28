# Design Pattern Usage Guidelines

Use the `design-patterns/` reference when a concrete design problem suggests that a known pattern may help.

## Decision Rules
- Understand the problem before selecting a pattern.
- Do not introduce a pattern solely because it exists in this knowledge base.
- Prefer a straightforward implementation when it is easier to understand and maintain.
- Check the existing architecture, language features, and framework conventions first.
- Explain the problem the pattern solves and its trade-offs when proposing it.
- Avoid speculative abstractions and unnecessary indirection.
- Do not refactor existing code only to force conformity with a pattern.

## Reference Structure
- `creational/`: object creation.
- `structural/`: object and class composition.
- `behavioral/`: communication, algorithms, and responsibilities.

Read only the pattern documents relevant to the task rather than loading the entire catalog by default.

## Personal Criteria

This catalog is generic reference. My own criteria for when a pattern is worth it, with a worked example, are in [`../preferences/design-patterns.md`](../preferences/design-patterns.md). If both disagree, the preference file wins.
