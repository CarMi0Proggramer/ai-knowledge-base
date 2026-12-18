# Testing Rules

## Mandatory Testing

- Every feature must include tests
- No implementation is complete without testing
- Bug fixes must include regression tests
- Critical business logic must have property based tests
- API flows must have integration tests
- End-to-end tests are required for core user flows
- Operations that mutate shared state must have concurrency tests, and critical endpoints must have load tests (see `performance-and-concurrency.md`)

## Testing Philosophy

- Prefer reliable tests over excessive mocks
- Tests should validate behavior, not implementation details
- Keep tests simple and readable
- Avoid flaky tests
- Fast feedback is prioritized
- Never claim code works without tests passing
- When modifying existing code, update related tests if behavior changes

## Validation Before Completion

Before marking a task as complete:

1. Run relevant tests
2. Ensure existing tests still pass
3. Verify edge cases
4. Verify error handling
5. Check regression risks
