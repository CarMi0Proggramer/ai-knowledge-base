# Chain of Responsibility Pattern

## Intent
Pass a request along a sequence of handlers, allowing each handler to process it or pass it to the next.

## Problem
A sender is tightly coupled to the specific receiver that handles a request, or many conditional branches choose among handlers.

## When to Use
- Several handlers may process a request depending on its content or context.
- The order of processing is meaningful.
- The sender should not know which handler will ultimately handle the request.

## When NOT to Use
- Exactly one handler is known and direct invocation is simpler.
- The chain makes it unclear whether a request will be handled or where it will stop.

## Structure
- Handler: defines handling behavior and a link to the next handler.
- Concrete Handlers: process, reject, or forward requests.
- Client: builds or invokes the chain.

## Example
An HTTP middleware pipeline handles authentication, rate limiting, logging, and routing in sequence.

## Key Considerations
- Define what happens when no handler accepts the request.
- Make ordering explicit and test it.
- Avoid handlers with hidden dependencies on specific positions in the chain.

## Reference
- [Refactoring.Guru — Chain of Responsibility](https://refactoring.guru/design-patterns/chain-of-responsibility)
