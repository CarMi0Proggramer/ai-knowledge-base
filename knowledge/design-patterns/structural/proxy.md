# Proxy Pattern

## Intent
Provide a substitute object that controls access to another object while preserving the same interface.

## Problem
Direct access to an object is expensive, remote, sensitive, or requires additional control logic that should not be spread across clients.

## When to Use
- You need lazy initialization of an expensive object.
- You need access control, caching, logging, or remote access around an object.
- The client should use the same interface regardless of whether it accesses the real object or a proxy.

## When NOT to Use
- The proxy adds latency or complexity without a meaningful access-control or lifecycle benefit.
- A straightforward service boundary or middleware is more appropriate.

## Structure
- Subject: interface shared by proxy and real subject.
- Real Subject: performs the actual work.
- Proxy: controls access and delegates to the real subject when appropriate.
- Client: interacts through the subject interface.

## Example
A virtual image proxy delays loading a large image until it is actually displayed.

## Key Considerations
- Keep observable behavior compatible with the real subject.
- Be explicit about caching, failure, and lifecycle semantics.
- A proxy is not automatically a security boundary; enforce authorization at the correct layer.

## Reference
- [Refactoring.Guru — Proxy](https://refactoring.guru/design-patterns/proxy)
