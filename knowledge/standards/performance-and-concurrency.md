# Performance and Concurrency

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

[MUST] Every request that leaves the process (database, HTTP API, microservice, queue, cache, file system) is optimized to the maximum from the first version. Every operation that touches shared state is free of race conditions, and both properties are proven with tests, not assumed.

## Scope: what "optimize to the maximum" means

- [MUST] I/O is always optimized: number of round trips, size of each payload, rows read, connections opened. This is never "premature optimization". A round trip costs milliseconds; a CPU instruction costs nanoseconds.
- [MUST] Optimization stays inside the other standards: readable code, logical spacing, the 500-line limit, separation of concerns. Never trade correctness, security or readability for speed.
- [AVOID] Micro-optimizing in-process CPU code (loop tricks, manual inlining, clever bit operations) without a measurement that shows a bottleneck. Choose the right data structure and algorithm complexity instead.

## Requests: database, APIs and services

### No request inside a loop (N+1)

[MUST] Never query a database or call a service once per item. Fetch all items in one batched request.

**Not allowed**

```
for each order in orders
  order.customer = customer_repository.find(order.customer_id)
```

**Preferred**

```
customer_ids = unique(orders.map(order -> order.customer_id))
customers_by_id = customer_repository.find_many(customer_ids).index_by(customer -> customer.id)

for each order in orders
  order.customer = customers_by_id[order.customer_id]
```

- [MUST] Use joins, eager loading, `IN (...)` lookups or bulk endpoints. If the remote API has no bulk endpoint, run the calls concurrently with a bounded limit (see below) and state the limitation.
- [MUST] Writes of many rows use bulk insert, bulk update or upsert in one statement or one transaction, never one round trip per row.

### Fetch only what is used

- [MUST] Select only the columns and fields the caller uses. No `SELECT *`, no loading full entities to read one field. Use field selection on APIs that support it.
- [MUST] Every list query and list endpoint is paginated with a maximum page size. Use cursor (keyset) pagination for large or frequently changing tables.
- [MUST] Filter, sort, aggregate and count in the database, not in memory after loading everything.
- [MUST] Do not fetch the same data twice in one flow. Pass it down, or memoize it for the duration of the request.
- [SHOULD] Stream large results and payloads instead of loading them fully into memory.

### Indexes and query plans

- [MUST] Every column used to filter, join or sort in a new or changed query is covered by an index, or the reason it is not is stated.
- [MUST] Check the query plan (`EXPLAIN` or equivalent) of every new or changed non-trivial query. No full table scan on a table that grows.

### Independent requests run concurrently

[MUST] Requests that do not depend on each other run at the same time. Sequential execution is only for requests that need a previous result.

**Not allowed**

```
user = user_service.get(user_id)
orders = order_service.list_by_user(user_id)
notifications = notification_service.list_by_user(user_id)
```

**Preferred**

```
[user, orders, notifications] = await_all([
  user_service.get(user_id),
  order_service.list_by_user(user_id),
  notification_service.list_by_user(user_id),
])
```

- [MUST] Concurrency over a collection is bounded (a pool, semaphore or batch size). Never open one unbounded request per item: it exhausts connections and triggers rate limits.
- [AVOID] Chatty calls between services. When one screen or use case needs several calls to the same service, add or use an aggregated endpoint.

### Connections, timeouts and retries

- [MUST] Reuse connections: one database pool and one HTTP client with keep-alive per process, created once and injected. Never create a client or connection per request.
- [MUST] Every external call has an explicit timeout. No call may wait forever.
- [MUST] Retry only idempotent operations and only on transient errors (timeouts, connection resets, 429, 503), with exponential backoff, jitter and a maximum number of attempts.
- [MUST] Database transactions are short. Never hold a transaction or a lock open across a network call to another service.

### Caching

- [SHOULD] Cache data that is read often and changes rarely, with an explicit expiration and a clear invalidation point.
- [MUST] A cache key includes every value that changes the result (tenant, user, permissions, parameters). Never serve one user's cached data to another.
- [AVOID] Caching to hide an unoptimized query. Fix the query first.

## Race conditions

A race condition happens when the result depends on the order in which concurrent operations run. Assume every endpoint, job and consumer runs many times in parallel: several users, several instances, retries, double clicks.

### No check-then-act

[MUST] Never read a value, decide in the application, and write based on that decision as separate steps. Another request can change the value between the read and the write.

**Not allowed**

```
product = product_repository.find(product_id)
if product.stock < quantity
  fail("out of stock")
product_repository.update(product_id, { stock: product.stock - quantity })
```

**Preferred**

```
updated_rows = database.execute(
  "UPDATE products SET stock = stock - :quantity WHERE id = :id AND stock >= :quantity",
  { id: product_id, quantity: quantity },
)

if updated_rows == 0
  fail("out of stock")
```

- [MUST] Use atomic operations: conditional updates, increments in the database, upserts, compare-and-set.
- [MUST] Uniqueness is enforced by a unique constraint in the database. An application check before the insert is only for a friendly error; the constraint violation is handled as the real conflict.
- [MUST] A read-modify-write that cannot be one statement runs in a transaction with the needed isolation level, or uses optimistic locking (a `version` column checked on update) or a row lock (`SELECT ... FOR UPDATE`).

### Idempotency

- [MUST] Operations that can be delivered more than once (webhooks, payments, queue consumers, client retries, form submissions) are idempotent: an idempotency key stored with a unique constraint, so the second delivery returns the first result instead of repeating the effect.

### Shared state in memory

- [MUST] No shared mutable global state. When state must be shared between threads or tasks, protect it with the language's primitive (mutex, atomic, channel) or make it immutable.
- [MUST] Acquire locks in a consistent order, hold them for the shortest time, and never across I/O.
- [SHOULD] Use a distributed lock only when the database cannot express the operation atomically. It must have an expiration.

### Clients and user interfaces

- [MUST] Ignore stale responses: cancel the previous request or discard any response that is not the latest one (search-as-you-type, filters, navigation).
- [MUST] Prevent double submission of mutating actions (disable while pending) and still make the server idempotent; the client guard alone is not enough.

## Stress and concurrency testing

[MUST] Performance and absence of races are verified with tests that run against real infrastructure (a real database, the real service or a container), not mocks. Mocks cannot show an N+1 query, a missing index or a race.

- [MUST] **Concurrency test** for every operation that mutates shared state: fire N identical requests at the same time (N ≥ 20) and assert the invariant. Examples: stock never goes negative, exactly one record is created, a coupon is redeemed once, balances add up.
- [MUST] **Request-count test** for every new or changed flow that reads lists: assert the number of queries or calls is constant as the number of items grows (for example, the same count for 1 and 50 items). This catches N+1 regressions.
- [MUST] **Load test** for new or changed critical endpoints (high traffic, payments, authentication, public APIs) with explicit targets: p95 latency, throughput and error rate. Record the baseline and compare against it on later changes. Use a load tool (for example k6, vegeta or oha).
- [SHOULD] Include a stress run beyond the expected peak to find the breaking point and confirm the system degrades cleanly (rate limit, 429, queueing) instead of failing with 500s or corrupting data.
- [MUST] Report the results in the final report's Verification line with numbers (`20 concurrent redeems → 1 success, 19 conflicts`, `p95 120 ms at 200 rps, 0% errors`). If a load test could not be run, say so in Known limitations.

**Concurrency test example**

```
test "a coupon can only be redeemed once under concurrency"
  coupon = create_coupon({ max_redemptions: 1 })

  results = await_all(repeat(20, () -> redeem_coupon(coupon.id)))

  assert count(results, result -> result.is_success) == 1
  assert coupon_repository.find(coupon.id).redemptions == 1
```

## Review checklist

- [ ] No request inside a loop; bulk reads and writes
- [ ] Only used columns and fields; every list paginated with a maximum
- [ ] Indexes for new filters, joins and sorts; query plan checked
- [ ] Independent requests run concurrently, with bounded concurrency
- [ ] Reused clients and pools; timeouts on every external call; safe retries
- [ ] No check-then-act; atomic updates, unique constraints, transactions or optimistic locking
- [ ] Idempotent handlers for anything that can be delivered twice
- [ ] Concurrency, request-count and (for critical paths) load tests run, with numbers reported
