# Template Method Pattern

## Intent
Define the skeleton of an algorithm in a base type while allowing subclasses to customize selected steps.

## Problem
Several implementations follow the same overall process but duplicate its structure, differing only in a few steps.

## When to Use
- The overall algorithm sequence is stable but some steps vary.
- You want to reuse common workflow logic while allowing controlled customization.
- Subclasses can provide meaningful implementations of defined steps.

## When NOT to Use
- Composition or injected functions provide more flexible variation.
- The algorithm steps change independently or the inheritance relationship is artificial.

## Structure
- Abstract Base: defines the template method and common steps.
- Concrete Subclasses: implement or override variable steps.
- Template Method: orchestrates the fixed sequence.

## Example
A data import workflow validates input, parses records, transforms data, and saves results; subclasses customize parsing and transformation.

## Key Considerations
- Keep the template method's sequence understandable and stable.
- Limit overridable hooks to genuine variation points.
- Prefer composition when runtime flexibility or independent reuse is important.

## Reference
- [Refactoring.Guru — Template Method](https://refactoring.guru/design-patterns/template-method)
