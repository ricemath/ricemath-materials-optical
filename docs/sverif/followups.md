KEY_TAIL: SVERIF-FIX-R2-1-PLAN-SCOPE-DOCS
TITLE: Reconcile PLAN.md scope cuts with bindings
SIZE: m
DEPENDS_ON: none
TEXT:
F1: D1.6, D3.26, D5.2, D5.14. No ignored test is attached. PLAN.md scope cuts still list the C ABI and other languages as later, and the supplementary functions as cut. Files it may change: PLAN.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, When the scope cuts are read, Then they match the implemented bindings and supplementary functions (tests/doc_examples.rs).
2. Given the report, When read, Then D1.6, D3.26, D5.2 and D5.14 are closed with evidence (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-CASES
TITLE: Add missing fresh cases for SKIPPED numerical rows
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D2.4, D2.7, D2.16, D2.24, D3.x boundary and validation-order cases. No ignored test is attached. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fractional and zero exponents and a zero coefficient at a pole, When replayed, Then O/S/X bounds hold (tests/sverif.rs).
2. Given all nine formula numbers, When dispatched, Then each matches the oracle (tests/sverif.rs).
3. Given offsets 2^-30, 2^-20 and 2^-10, When stable and plain methods are compared, Then the D2.24 claim is recorded with the result (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-PROPS
TITLE: Complete property and binding evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D4.x, D5.9-D5.13, D6.x, D7.2-D7.8. No ignored test is attached. Limits: tests only. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D4 property, When a fresh property test runs, Then it passes in under 5 seconds (tests/sverif.rs).
2. Given the Go, exact-text and wasm concurrent bindings, When fresh calls run, Then outputs match native values (tests/sverif.rs).
