# Guide work record

The task adds the six how-to pages linked by the README and executable Rust examples. Sources are repository specifications, rustdoc and PLAN.md only. Library code, fixtures and task plans remain unchanged. Validation uses the focused documentation tests and tools/gate.sh.

The initial Rust check failed because the linked pages were absent. Six pages now cover every implemented model, with complete application examples and matching Rust tests. Example compilation identified ambiguous float literals; explicit f64 inputs resolve those cases. The README placeholder is replaced because the pages now exist.

Validation passed: all 10 documentation tests pass in both default and no-default-features modes; each guide block matches the compiled test source. All guide links resolve locally. The full tools/gate.sh run passed formatting, clippy, fixture/spec checks, lint checks, Rust tests, rustdoc and the microcontroller no_std build, ending with GATE GREEN. No library or fixture changes were needed.
