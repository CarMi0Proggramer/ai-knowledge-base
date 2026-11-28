# Builder Pattern

## Intent
Construct a complex object step by step while keeping the construction process separate from the final representation.

## Problem
Constructors with many optional parameters become difficult to read and maintain, while different construction variants can lead to many overloaded constructors or invalid intermediate states.

## When to Use
- An object has many optional or configuration-dependent fields.
- Construction requires several meaningful steps or validation.
- You need multiple representations created through a similar construction process.

## When NOT to Use
- The object has only a few required fields and a straightforward constructor is clear.
- A builder would merely duplicate a simple object literal or named-parameter constructor.

## Structure
- Builder: defines construction operations.
- Concrete Builder: implements those operations and produces a representation.
- Director (optional): defines a reusable sequence of construction steps.
- Product: the object being constructed.

## Example
A report builder configures title, sections, metadata, and output format before producing a complete report.

## Key Considerations
- Validate required fields before build() returns the object.
- Prefer an immutable result when practical.
- A fluent builder is a common implementation, but the fluent API is not the pattern itself.

## Reference
- [Refactoring.Guru — Builder](https://refactoring.guru/design-patterns/builder)
