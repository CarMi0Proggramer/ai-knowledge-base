# Visitor Pattern

## Intent
Separate operations from the object structures on which they operate, allowing new operations to be added without changing element classes.

## Problem
Many operations must be performed across a stable set of element types, and placing every operation inside those classes causes them to grow.

## When to Use
- The element hierarchy is relatively stable but new operations are added often.
- Operations need type-specific behavior across a set of element classes.
- You want to keep related operations together outside the elements.

## When NOT to Use
- The element types change frequently, since each change can require updating visitors.
- There are few operations and ordinary methods or polymorphism are simpler.

## Structure
- Visitor: declares a visit operation for each concrete element type.
- Concrete Visitors: implement operations.
- Element: declares an accept operation.
- Concrete Elements: call the matching visitor method.
- Object Structure: holds or traverses elements.

## Example
A compiler represents syntax as an AST; separate visitors perform type checking, formatting, and code generation.

## Key Considerations
- Adding a new element type can require changing every visitor.
- Double dispatch can feel unfamiliar and add boilerplate.
- Use when the element structure is stable enough to justify the trade-off.

## Reference
- [Refactoring.Guru — Visitor](https://refactoring.guru/design-patterns/visitor)
