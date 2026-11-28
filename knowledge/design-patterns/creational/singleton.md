# Singleton Pattern

## Intent
Ensure a type has a single shared instance and provide a well-defined way to access it.

## Problem
Some resources or coordinators are intended to have one application-wide owner, but unrestricted construction can create multiple conflicting instances.

## When to Use
- A resource truly must have one owner within a clearly defined lifecycle or scope.
- A single instance is required to coordinate access to a shared resource.

## When NOT to Use
- The only motivation is convenient global access.
- The object holds ordinary business state, makes testing difficult, or creates hidden dependencies.
- The application needs multiple instances in tests, tenants, requests, or processes.

## Structure
- Singleton type: controls instance creation and exposes access to the instance.
- Initialization mechanism: ensures safe creation according to the language/runtime concurrency model.

## Example
A process-level registry for immutable application metadata may be initialized once and shared by components.

## Key Considerations
- Singleton does not guarantee one instance across multiple processes or machines.
- Prefer dependency injection and an explicit application-scoped lifetime in most modern applications.
- Global mutable state harms test isolation and makes dependencies less visible.

## Reference
- [Refactoring.Guru — Singleton](https://refactoring.guru/design-patterns/singleton)
