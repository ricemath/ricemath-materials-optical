I will check the repository instructions and the Rust 1.85 compiler failures in the named C API area.
I will update only syntax or defaults that block the declared minimum compiler, preserving public behavior.
I will add the requested optional MSRV gate step and verify it with the installed 1.85 toolchain.
I will run focused checks only because the full gate exceeds this run's time budget.
The baseline Rust 1.85 check failed only on the three raw pointer Default fields; the manual zero/null implementation is in place.
The gate now reads rust-version from Cargo.toml, checks the matching rustup toolchain, fails on a CI miss, and skips locally when absent.
The focused Rust 1.85 workspace library check is running now; next I will run the C API tests and validate gate shell syntax.
The Rust 1.85 workspace check passed. C API tests have passed through the main, workflow, and measured suites so far.
Rustfmt 1.85 is not installed, but current-toolchain `cargo fmt --all --check` passed; the full gate remains out of scope for this run by its time-budget instruction.
All C API crate tests passed (74 unit tests plus integration test binaries); targeted clippy, formatting, shell syntax, and diff whitespace checks passed.
The requested Rust 1.85 workspace library gate command passed. The complete tools/gate.sh was not run because this task's run budget explicitly forbids its long execution.
