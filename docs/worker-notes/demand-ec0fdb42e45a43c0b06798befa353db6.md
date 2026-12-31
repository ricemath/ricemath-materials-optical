Fix the reported Pyright error in the assistant result serializer.
Preserve checker behavior and the existing task implementation.
Run focused lint and assistant checks; leave the whole gate to merge tests.
Reproduced both Pyright errors; replaced the unchecked attribute call with a callable lookup.
Pyright and Ruff now pass. Initial mw-test invocation collected zero tests; correcting its Rust selector before validation.
Focused assistant suite passed: six Rust tests, including the installed-wheel resource check, in 0.42 seconds.
Final validation: Pyright reports zero errors; Ruff passes. Whole gate is reserved for merge tests.
Completed the requested type-check repair without lint exceptions; final six-test assistant run includes the installed wheel. Gate execution remains with merge tests.
