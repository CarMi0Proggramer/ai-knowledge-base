# Factory Method Pattern

## Intent
Define a creation method in a base type and let specialized implementations decide which concrete product to instantiate.

## Problem
Client code needs to create objects, but directly choosing concrete classes couples the client to implementation details and makes new variants harder to add.

## When to Use
- A component must create one of several related product types based on context or configuration.
- You want subclasses or implementations to control which product is created.
- Creation logic is likely to evolve independently from the code that uses the product.

## When NOT to Use
- There is only one stable product and construction is trivial.
- A simple constructor or injected factory function already solves the problem cleanly.

## Structure
- Product: common interface for created objects.
- Concrete Products: implementations of the product interface.
- Creator: declares the factory method and may contain logic that uses the product.
- Concrete Creators: override the factory method to return a specific product.

## Example
A document-processing application defines a parser creation method. PDF, CSV, and JSON handlers provide creators that return the corresponding parser.

## Key Considerations
- Keep the product interface focused on behavior clients actually need.
- Do not introduce an inheritance hierarchy solely to wrap a simple constructor.
- In languages with first-class functions, an injected factory function may be a simpler alternative.

## Reference
- [Refactoring.Guru — Factory Method](https://refactoring.guru/design-patterns/factory-method)
