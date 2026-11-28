# Command Pattern

## Intent
Encapsulate a request as an object so it can be queued, logged, retried, scheduled, or undone.

## Problem
The component that initiates an operation is tightly coupled to the component that performs it, or operations need to be treated as data.

## When to Use
- Operations must be queued, delayed, scheduled, or recorded.
- You need undo/redo or audit history.
- The invoker should be independent of the receiver.

## When NOT to Use
- A direct method call is sufficient and no command lifecycle is needed.
- Command objects add boilerplate without enabling useful behavior.

## Structure
- Command: declares an execution operation.
- Concrete Command: stores the receiver and parameters, then invokes it.
- Receiver: performs the actual work.
- Invoker: triggers commands without knowing their implementation.
- Client: configures commands and receivers.

## Example
A text editor represents insert and delete actions as commands so they can be added to an undo history.

## Key Considerations
- Define how command state is serialized if commands are persisted or queued.
- Undo may require capturing prior state or a compensating operation.
- Handle retries and idempotency when commands can execute more than once.

## Reference
- [Refactoring.Guru — Command](https://refactoring.guru/design-patterns/command)
