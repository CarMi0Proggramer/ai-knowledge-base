When writting tests throw a sug-agent with just the needed context for writting those tests and you need to write the code that passes all them.

##### Unit Testing

I don't like to write unit tests for everything, I think that you should just write unit tests for critical services that need to pin a specific behavior. Avoid writing unit tests and prefer to write more complex and that encompass a bigger picture of the feature you're developing.

For `utils/helpers` and simple services that are used globally and don't depend on a big context unit testing is good.

##### Integration Testing

Use integration tests when you need to test behavior of different services based on their interaction. I don't have any restriction or preference with these kind of tests.

##### E2E Testing

Again, any restrictions about these kind of tests, just that are preferred over unit and integration testing to detect some errors like race conditions, malformed input acceptance and so on...

##### Property Based Testing (Preferred)

When developing a new feature is always good to have at least one `PBT` combined with an adversarial test or e2e test to check for non-detected and silent errors.

##### Adversarial Testing (Preferred)

When developing a new feature is always good to have at least one `Adversarial` test combined with a PBT test or e2e test to check for non-detected and silent errors.

##### Fuzzing Testing

It's rare for me to find this kind of test needed, but if you find it useful for the current task you're doing you can add one fuzzing test to check for the compliance and tolerance of the services.
