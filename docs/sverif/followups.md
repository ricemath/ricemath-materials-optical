KEY_TAIL: SVERIF-FIX-R3-1-D3-BOUNDARY-CASES
TITLE: Add fresh boundary and validation-order cases for D3
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.10, D3.11, D3.13, D3.14, D3.18, D3.21, D3.24. No ignored test is attached. Each statement needs its own cases: first bad argument in signature order for NaN and both infinities, formula4 pole within 2^-25, oscillator resonance offsets 2^-30 and 2^-20 and zero damping, n near k within 2^-30, group-index cancellation. Files it may change: tests/sverif.rs, tests/sverif/boundary_cases.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each numerical function and each float argument, When the argument is NaN, +inf or -inf and all earlier arguments are valid, Then the error is InvalidInput naming that argument (tests/sverif.rs).
2. Given formula4 and polynomial inputs with n^2 <= 0 or a pole within 2^-25, When evaluated in f64 and f32, Then the result is NoValue or meets the oracle bound (tests/sverif.rs).
3. Given drude, lorentz and drude_lorentz at offsets 2^-30 and 2^-20 from a resonance, When evaluated, Then the result meets the oracle bound, and zero damping at the resonance gives NoValue (tests/sverif.rs).
4. Given permittivity_from_nk with n within 2^-30 of k and group_index with cancellation in n - l dn, When evaluated, Then the result meets the oracle bound (tests/sverif.rs).
5. Given docs/sverif/report.md, When read, Then each listed D3 row is yes or no with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R3-2-D4-PROPERTY-TESTS
TITLE: Add fresh property tests for D4.1, D4.6, D4.10, D4.15, D4.20
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D4.1, D4.6, D4.10, D4.15, D4.20. No ignored test is attached. The present property test covers round trips only; these statements need monotone sweeps of each sellmeier, cauchy and herzberger record, photon energy times wavelength against the scipy.constants value, sellmeier limits, central-difference checks of each *_derivatives function, and the air and glass index ranges of the 13 records. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each sellmeier, cauchy and herzberger record away from resonance, When n is swept over its band, Then n falls as the wavelength rises (tests/sverif.rs).
2. Given log-spaced wavelengths, When photon_energy_ev(l) * l is computed, Then it equals hc/e from the generated oracle file within the bound (tests/sverif.rs).
3. Given each value function with a *_derivatives function, When a central difference is compared with the derivative, Then they agree within the stated bound (tests/sverif.rs).
4. Given air at 0.5876 um and each glass or crystal record inside its band, When n is evaluated, Then air n is in [1.00027, 1.00029] and each other n is in [1.3, 4.0] (tests/sverif.rs).
5. Given docs/sverif/report.md, When read, Then D4.1, D4.6, D4.10, D4.15 and D4.20 are yes or no with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R3-3-GO-EXACT-BINDINGS
TITLE: Extend fresh binding replay to all Go functions and exact text
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D4.19, D5.9, D5.10, D5.11, D5.12, D5.13. No ignored test is attached. Fresh Go calls cover only the six unit conversions in f64; the other 36 numerical functions, Go f32 and the exact-text functions in every binding are not replayed. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh rows of all 42 numerical functions, When replayed through Go in f64 and f32, Then bits and error kinds equal the native values (tests/sverif.rs).
2. Given the fresh exact-text rows, When replayed through C, Python, wasm and Go, Then outputs equal the native outputs (tests/sverif.rs).
3. Given a mutated expectation, When replayed through each binding, Then the replay fails (tests/sverif.rs).
4. Given docs/sverif/report.md, When read, Then D4.19 and D5.9 to D5.13 are yes or no with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R3-4-DOC-AND-TEST-AUDIT
TITLE: Audit documentation claims and test expectations
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D6.1, D6.3, D6.6, D6.7, D7.2, D7.3, D7.4, D7.5, D7.7, D7.8. No ignored test is attached. check_fn_docs checks section structure only; the semantic documentation and citation claims and the repository-wide audit of expected values, tolerances, guards and error names are not done. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function doc, When its stated errors and bounds are compared with its spec file, Then a test in tests/sverif.rs reports no difference (tests/sverif.rs).
2. Given each test file under tests/, When its expected values are traced, Then none comes from the code under test, and the result is recorded per file in the report (tests/sverif.rs).
3. Given docs/sverif/report.md, When read, Then D6.1, D6.3, D6.6, D6.7 and D7.2 to D7.8 are yes or no with evidence (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
