# Adapter Pattern

## Intent
Convert one interface into another interface that a client expects, allowing incompatible components to collaborate.

## Problem
A useful existing class or external library has an interface that does not match the interface required by your application.

## When to Use
- Integrating a legacy component or third-party library with a different API.
- You want to isolate vendor-specific interfaces from application code.
- Several implementations need to conform to one application-facing contract.

## When NOT to Use
- You control both sides and can make their interfaces consistent directly.
- The adapter only forwards calls without resolving a real mismatch.

## Structure
- Target: interface expected by the client.
- Adaptee: existing component with an incompatible interface.
- Adapter: translates calls and data between Target and Adaptee.
- Client: depends on Target.

## Example
An application expects a standard PaymentGateway interface; an adapter translates those calls into a payment provider's SDK methods.

## Key Considerations
- Keep translation logic inside the adapter, not scattered through clients.
- Map errors, units, data formats, and lifecycle semantics—not just method names.
- Avoid leaking the adaptee's types through the target interface.

## Reference
- [Refactoring.Guru — Adapter](https://refactoring.guru/design-patterns/adapter)
