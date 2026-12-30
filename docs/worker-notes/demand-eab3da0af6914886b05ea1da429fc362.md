Plan: add tools/gate_scope.py (text from packet), insert scoped-gate block in tools/gate.sh after cd line, add a Rust test in tests/ running --self-test, add a CHANGELOG line. Verify with --self-test and a scoped run on a temp commit.
- 2026-12-30: gate: reviews run only the steps of the languages that changed (tools/gate_scope.py).
- 10:28:39 wrote gate_scope.py (hash ok), gate.sh block, rust test, changelog; next: run rust test and scoped run
- 10:29:05 committed work + temp perl blank-line commit; scoped gate running -> /tmp/scoped.log
- 10:31:18 scoped run: cargo fmt flagged my test file; fixed with rustfmt, reset temp commit, re-running proof
