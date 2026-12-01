# Guide work record

The task adds the six how-to pages linked by the README and executable Rust examples. Sources are repository specifications, rustdoc and PLAN.md only. Library code, fixtures and task plans remain unchanged. Validation uses the focused documentation tests and tools/gate.sh.

The initial Rust check failed because the linked pages were absent. Six pages now cover every implemented model, with complete application examples and matching Rust tests. Example compilation identified ambiguous float literals; explicit f64 inputs resolve those cases. The README placeholder is replaced because the pages now exist.
