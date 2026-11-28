# Memento Pattern

## Intent
Capture and restore an object's previous state without exposing its internal representation.

## Problem
An object needs undo or checkpoint behavior, but external code should not manipulate its internal state directly.

## When to Use
- You need undo/redo, snapshots, or rollback to a prior state.
- State restoration must preserve encapsulation.
- The object's state can be captured at meaningful boundaries.

## When NOT to Use
- The state is trivial and can be safely copied directly.
- Snapshots are huge or frequent enough to create unacceptable memory/storage costs.

## Structure
- Originator: owns the state and creates/restores mementos.
- Memento: stores a snapshot without exposing its internals.
- Caretaker: keeps and manages snapshots without modifying them.

## Example
A text editor stores document snapshots before edits so a user can restore an earlier version.

## Key Considerations
- Choose snapshot frequency and retention carefully.
- Consider immutable state, diffs, or event sourcing for large histories.
- Ensure snapshots are versioned if the object's structure can evolve.

## Reference
- [Refactoring.Guru — Memento](https://refactoring.guru/design-patterns/memento)
