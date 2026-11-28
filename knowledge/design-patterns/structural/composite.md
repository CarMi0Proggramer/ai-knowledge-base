# Composite Pattern

## Intent
Compose objects into tree structures and let clients treat individual objects and groups uniformly.

## Problem
Client code must distinguish between a single item and a group of items, leading to duplicated traversal and operation logic.

## When to Use
- The domain naturally forms a part-whole hierarchy or tree.
- Operations should apply consistently to leaves and containers.
- Clients need to traverse or process nested structures uniformly.

## When NOT to Use
- The domain is not hierarchical.
- Leaf and container behavior are fundamentally different and a common interface would become misleading.

## Structure
- Component: common interface for leaf and composite objects.
- Leaf: represents an individual object.
- Composite: stores child components and delegates operations to them.
- Client: works through the component abstraction.

## Example
A file explorer models files as leaves and directories as composites; calculating size works uniformly across both.

## Key Considerations
- Define which operations make sense for leaves and containers.
- Be clear about child ownership and mutation rules.
- Avoid exposing unnecessary tree-management methods on every component.

## Reference
- [Refactoring.Guru — Composite](https://refactoring.guru/design-patterns/composite)
