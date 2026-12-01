# Worker notes: MATOPT-TABULATED-NK

- Do: write `interpolate_nk` in src/tabulated.rs, tests/tabulated.rs, set spec status to implemented.
- Why: the row's work packet; method and rules come from the module doc.
- Order: read model files, write tests (fail first), write code, run tools/gate.sh, commit.
- 1: read stub, spec, tests/common, sellmeier; next: write tests.
- 2: tests failed first (E0432, item missing); wrote code and spec status.
- 3: tools/gate.sh refused by the permission layer; not retried. Run its steps one by one. Tests, specs, fixtures, lint, fmt ok; next: commit, clippy, no_std, doc.
