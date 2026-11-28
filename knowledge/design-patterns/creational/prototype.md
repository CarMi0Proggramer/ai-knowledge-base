# Prototype Pattern

## Intent
Create new objects by copying an existing instance, without coupling the client to the object's concrete class.

## Problem
Creating an object from scratch may be expensive or require complex setup, and client code may not know the concrete type it needs to duplicate.

## When to Use
- Object initialization is expensive and a configured instance can be copied.
- The concrete types to clone are determined at runtime.
- You need copies that preserve a configured state.

## When NOT to Use
- Objects are cheap to construct and copying adds no value.
- The object contains resources or identity-sensitive state that cannot be safely duplicated.

## Structure
- Prototype: declares a clone/copy operation.
- Concrete Prototype: implements copying its state.
- Client: requests a copy without depending on the concrete class.

## Example
A diagram editor duplicates a configured shape, preserving its color, border, and dimensions while assigning the copy a new identity.

## Key Considerations
- Define whether copying is shallow or deep.
- Handle references to shared resources carefully.
- Do not assume every field should be copied; identity, locks, file handles, and connections may need special treatment.

## Reference
- [Refactoring.Guru — Prototype](https://refactoring.guru/design-patterns/prototype)
