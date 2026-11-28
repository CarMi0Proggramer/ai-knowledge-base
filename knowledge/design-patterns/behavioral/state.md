# State Pattern

## Intent
Allow an object to change its behavior when its internal state changes, making it appear to change its type.

## Problem
A class contains many conditionals based on a state variable, and valid transitions and behavior become difficult to maintain.

## When to Use
- An object has distinct states with different behavior.
- State-dependent conditionals are growing or repeated across methods.
- Transitions need explicit rules.

## When NOT to Use
- There are only one or two trivial states.
- A simple enum and small conditional remain clear.

## Structure
- Context: exposes the public API and holds the current state.
- State: defines state-specific behavior.
- Concrete States: implement behavior and transitions for particular states.

## Example
An order behaves differently when pending, paid, shipped, or cancelled; each state controls which operations are valid.

## Key Considerations
- Make allowed transitions explicit.
- Decide whether state objects are shared or contain per-context data.
- Avoid scattering transition logic between the context and state classes.

## Reference
- [Refactoring.Guru — State](https://refactoring.guru/design-patterns/state)
