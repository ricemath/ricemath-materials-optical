Implement the Go module foundation, typed errors, and shared fixture reader.
Write Go acceptance tests first, then add the strict lint configuration and five gate steps.
Keep existing Rust, fixtures, and gate steps unchanged; only add the authorized Go quality rule.
Run focused Go tests and the project gate, measuring the added Go steps for the launcher commit.
Tests first failed because go.mod was absent; added module, errors, reader, lint config, gate steps, and quality rule. Running race tests and lint next.
Race tests passed (1.044 s package runtime); lint found an if-chain, test complexity, and intentional caller-selected file access. Simplified control flow, split tests, and explained the gosec exception; use a writable lint cache for sandbox verification.
