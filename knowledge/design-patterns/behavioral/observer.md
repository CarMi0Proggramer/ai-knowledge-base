# Observer Pattern

## Intent
Define a one-to-many dependency so observers are notified when a subject changes state or emits an event.

## Problem
A component must notify multiple interested components without knowing their concrete types or creating direct dependencies.

## When to Use
- Several consumers need to react to changes or events from a producer.
- Subscribers should be added or removed independently.
- You want to decouple event production from event handling.

## When NOT to Use
- There is only one known consumer and a direct call is clearer.
- Event ordering, delivery guarantees, or debugging become too opaque for the use case.

## Structure
- Subject/Publisher: maintains subscribers and sends notifications.
- Observer/Subscriber: defines the notification contract.
- Concrete Observers: react to notifications.

## Example
An order service publishes an OrderPlaced event; inventory, notifications, and analytics handlers subscribe independently.

## Key Considerations
- Define synchronous versus asynchronous delivery and failure handling.
- Prevent memory leaks by unsubscribing when appropriate.
- Avoid hidden event flows that make business behavior difficult to trace.

## Reference
- [Refactoring.Guru — Observer](https://refactoring.guru/design-patterns/observer)
