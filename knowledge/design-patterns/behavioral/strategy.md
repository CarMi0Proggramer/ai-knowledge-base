# Strategy Pattern

## Intent
Define a family of interchangeable algorithms, encapsulate each one, and make them selectable independently from the client that uses them.

## Problem
A class contains multiple algorithm variants selected through conditionals, making it difficult to add, test, or change behavior without modifying the class.

## When to Use
- Several algorithms solve the same task with different trade-offs.
- The algorithm should be selected by configuration or runtime context.
- You want to isolate algorithm implementations and test them independently.

## When NOT to Use
- There is only one simple algorithm.
- A small conditional or a function parameter is clearer than a hierarchy of strategies.

## Structure
- Strategy: common interface for algorithms.
- Concrete Strategies: implement each algorithm.
- Context: delegates work to the selected strategy.

## Example
A shipping calculator selects standard, express, or international pricing strategies based on the delivery option.

## Key Considerations
- Prefer composition and dependency injection over inheritance-heavy designs.
- Keep strategies focused on the algorithm, not unrelated orchestration.
- Do not create a strategy class for every tiny variation.

## Reference
- [Refactoring.Guru — Strategy](https://refactoring.guru/design-patterns/strategy)
