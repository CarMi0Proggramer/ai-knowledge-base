# Abstract Factory Pattern

## Intent
Provide an interface for creating families of related objects without specifying their concrete classes.

## Problem
An application must use compatible products together, but directly constructing concrete variants throughout the code can mix incompatible families and spread platform-specific decisions.

## When to Use
- Several products must be used together as a consistent family.
- The application supports multiple platforms, themes, providers, or environments with interchangeable implementations.
- You need to centralize the choice of a product family.

## When NOT to Use
- There is only one product or no meaningful family of related products.
- Product variants change frequently in ways that make the factory interface cumbersome.

## Structure
- Abstract Factory: declares creation methods for each product type.
- Concrete Factories: create products belonging to one family.
- Abstract Products: define interfaces for each product category.
- Concrete Products: implement those interfaces for a specific family.
- Client: works with abstract interfaces rather than concrete classes.

## Example
A UI toolkit provides Windows and macOS factories. Each creates matching buttons, menus, and checkboxes for its platform.

## Key Considerations
- Adding a new product family is usually straightforward; adding a new product type can require changing every factory.
- Keep products in a family genuinely related and compatible.
- Dependency injection can select the appropriate factory at the application boundary.

## Reference
- [Refactoring.Guru — Abstract Factory](https://refactoring.guru/design-patterns/abstract-factory)
