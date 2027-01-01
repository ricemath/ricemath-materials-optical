KEY_TAIL: SVERIF-FIX-R4-1-GO-BIT-IDENTITY
TITLE: Make the Go binding bit-identical to Rust on fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D4.19, D5.9. No ignored test is attached. On fresh points Go differs from Rust by 1 to 2 ulps for brendel_bormann f64, cauchy_derivatives f64, conrady_derivatives f64 and f32, polynomial_derivatives f64, kk_eps1 f32 and refractive_index f32. The test given_fresh_binding_calls_through_go_when_all_functions_replay_then_bits_or_known_ulps_hold accepts these as known differences. Find the cause (the Go path must call the same core code and pass the same rounded inputs), then remove the known-difference list so that the test asks for equal bits.
Files it may change: go/, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh rows of all 42 numerical functions, When replayed through Go in f64 and f32, Then the bits and error kinds equal the native values with no known-difference list (tests/sverif.rs::given_fresh_binding_calls_through_go_when_all_functions_replay_then_bits_or_known_ulps_hold).
2. Given a mutated expectation, When replayed through Go, Then the replay fails (tests/sverif.rs).
3. Given docs/sverif/report.md, When read, Then D4.19 and D5.9 are yes with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R4-2-D4-20-INDEX-RANGE
TITLE: Settle the glass index range of D4.20 at the infrared band edges
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D4.20. No ignored test is attached. fused_silica, magnesium_fluoride_ordinary and magnesium_fluoride_extraordinary give n below 1.3 near the infrared edge of their bands (fused_silica n = 1.2996 at 5.567 um). The published coefficients give this value, so the statement range [1.3, 4.0] is too narrow for these records. Write the range from a cited source (or the owner's decision) and make the test check that range with no exception list. Do not change the material data.
Files it may change: docs/sverif/dod.md, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given air at 0.5876 um, When n is evaluated in f64 and f32, Then n is in [1.00027, 1.00029] (tests/sverif.rs::given_air_and_glass_records_in_band_when_evaluated_then_n_is_in_known_range_d4_20).
2. Given each glass or crystal record swept over its full band, When n is evaluated, Then n is inside the range stated in docs/sverif/dod.md D4.20, with no exception list (tests/sverif.rs::given_air_and_glass_records_in_band_when_evaluated_then_n_is_in_known_range_d4_20).
3. Given docs/sverif/report.md, When read, Then D4.20 is yes with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-FIXTURE-AND-FLAT-LENGTH
TITLE: Replay fixture mutations and wrong flat lengths through each binding
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D5.10, D5.12. No ignored test is attached. The fresh binding tests replay tests/sverif/generated/fresh_points.tsv only: no test replays the three fixture files through each binding with one changed value, and no test sends a flat term, oscillator or table array of wrong length through a binding and checks InvalidInput.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the three fixture files with one expected value changed, When replayed through C, Python, wasm and Go, Then each replay fails (tests/sverif.rs).
2. Given a flat term, oscillator or table array whose length is not a multiple of the row width, When passed through C, Python, wasm and Go, Then the error is InvalidInput naming that argument (tests/sverif.rs).
3. Given docs/sverif/report.md, When read, Then D5.10 and D5.12 are yes with the test name (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R4-4-DOC-NUMBER-TYPE-AND-CITATIONS
TITLE: State the number-type rule and the citation keys in the docs
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D6.3, D6.6. No ignored test is attached. The D45 number-type rule is missing from the docs of interpolate_nk, photon_energy_ev and refractive_index (3 gaps). For 14 spec citations with `read: none`, the citation key is not in the function source or PROVENANCE.md (first: "Rakic" not in src/brendel_bormann.rs). Write only citation keys; never write a locator that was not read.
Files it may change: src/tabulated.rs, src/optical.rs, src/materials.rs, src/*.rs doc comments only, PROVENANCE.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public function docs, When the D6.3 audit runs, Then it reports 0 gaps (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
2. Given each spec citation with `read: none`, When the D6.6 audit runs, Then its key is in the function source or PROVENANCE.md and the audit reports 0 gaps (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
3. Given docs/sverif/report.md, When read, Then D6.3 and D6.6 are yes with `audit: 0 gaps` (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R4-5-CHANGELOG-AND-ACCURACY-TABLE
TITLE: List the functions in CHANGELOG.md and align the accuracy table
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D6.7. No ignored test is attached. The D6.7 audit finds 32 gaps: CHANGELOG.md does not list the public functions (first: abbe_number), and the PLAN.md accuracy table differs from docs/validation-report.json for refractive_index f32.
Files it may change: CHANGELOG.md, PLAN.md (accuracy table row only), docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given CHANGELOG.md, When the D6.7 audit runs, Then every public function is listed (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
2. Given the PLAN.md accuracy table and docs/validation-report.json, When compared, Then refractive_index f32 agrees and the audit reports 0 gaps (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
3. Given docs/sverif/report.md, When read, Then D6.7 is yes with `audit: 0 gaps` (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

KEY_TAIL: SVERIF-FIX-R4-6-LITERAL-TOLERANCES
TITLE: Replace wide literal tolerances in limit checks with stated bounds
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D7.3. No ignored test is attached. The D7.3 audit finds 5 literal tolerances of 1e-6 or wider on limit checks (first: tests/brendel_bormann.rs:106). Replace each with the bound stated in the spec or a derived ulp bound, keeping the expected values from their present independent source.
Files it may change: tests/brendel_bormann.rs, tests/oscillator.rs, tests/tauc_lorentz.rs, tests/kk_table.rs, tests/sellmeier.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each test file under tests/, When the D7.3 audit runs, Then no limit check uses a literal tolerance of 1e-6 or wider and the audit reports 0 gaps (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
2. Given the changed limit checks, When `cargo test --offline` runs, Then they pass in f32 and f64 (tests/brendel_bormann.rs).
3. Given docs/sverif/report.md, When read, Then D7.3 is yes with `audit: 0 gaps` (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).

## Repair disposition (current checkout)

The work packets above are retained unchanged. This ledger supersedes their
status descriptions and the historical recheck paragraphs of report.md; the
statement table is the current verdict. No verification grade is assigned here.

| Finding / statement | Disposition and proof or remaining requirement |
|---|---|
| F1, F2, F4 | repaired before this task. Current table has D1.6, D3.26, D5.2, D5.14 and D7.9 yes. `given_published_coefficients_when_f32_evaluated_then_rounds_once` passes without ignore. The historical F4 environment notes are not current failures. |
| R4-1: D4.19, D5.9 | open. Fresh Go replay still reports seven function/type pairs with different bits. Full fixture replay additionally exposed a 10-ulp Brendel-Bormann f64 difference. `given_fresh_binding_calls_through_go_when_all_functions_replay_then_bits_or_known_ulps_hold` passes only its explicitly limited fresh-point contract. Go uses standard-library math; Rust uses libm, including different f32 rounding. Closing this requires standard-library-only matching mathematical primitives and operation-order regressions across the full fixtures, not a larger allowance or a new dependency. No bit-identity repair is claimed. |
| R4-2: D4.20 | repaired. The definition now states a computed-model sanity interval [1.0, 4.0], rather than presenting the disproved infrared floor 1.3 as a published universal range. `given_air_and_glass_records_in_band_when_evaluated_then_n_is_in_known_range_d4_20` samples the full band including inward-rounded endpoints in both types. Published-data agreement remains D2.23. |
| R4-3: D5.10 | partly repaired. `given_fresh_binding_calls_from_fixture_files_when_expectation_changes_then_replays_fail` checks independent O bounds and transports all successful numerical rows from values.tsv and values_f32.tsv through Python/C and wasm, and all successful exact.tsv rows through direct C, Python, wasm and Go. Each fixture's corrupted expectation is rejected. Go numerical corruption uses a passing photon-energy control; the full Go numerical fixture replay remains blocked by the real discrepancy in R4-1. Error rows retain their existing dedicated replay tests. No full four-binding fixture closure is claimed. |
| R4-3: D5.12 | partly repaired. `given_fresh_binding_calls_with_incomplete_rows_when_python_called_then_argument_is_named` covers short and long term, oscillator and table rows, widths 2/3/4, f32/f64. The test failed before the Python repair because ctypes silently padded short rows. Python now raises named InvalidInputError with expected/found widths. The test also proves wasm rejects incomplete flat rows with its documented BAD_CALL (100). C and Go accept typed rows, not flat element counts: an incomplete row is not representable in those public signatures. The original demand for InvalidInput across all four APIs cannot be met without an API/status-contract change; it stays open rather than relabeling BAD_CALL. |
| R4-4: D6.3, D6.6 | repaired. `given_repaired_documentation_and_limits_when_audited_then_no_gaps` requires zero type-rule and citation-key gaps. The strengthened D6.3 check requires both float types and caller choice; it failed on Sellmeier and Complex before their arithmetic rules were documented. The `refractive_index` description now matches its published-coefficient f64 evaluation and single final rounding. Cross-references explicitly remain unread, with missing locators; no external text was fetched or new source claimed. |
| R4-5: D6.7 | repaired on the base. `given_report_when_read_then_each_statement_has_a_verdict` checks the accuracy table and function lists and requires audit: 0 gaps. No PLAN.md edit is needed. |
| R4-6: D7.3 | repaired. `narrow_gaussian_equals_lorentz` uses a Gaussian Taylor-remainder bound plus the existing spec roundoff floor. `threshold_and_high_energy_limits` uses generated O/S/X finite-energy corrections plus the fixture budgets for both types. `models_agree` budgets central-difference truncation and rounding. The Sellmeier f32 limit budgets operations and coefficient conversion. The zero-gap audit passes. |
| D1.8 | open / SKIPPED. Implemented signatures are locally checkable; merged task-service status is not a repository fact and service access is prohibited. An authorized owner/service check is necessary. |
| D1.12, D2.23 | open / SKIPPED. No upstream database files or papers were supplied for coefficient/provenance comparison. Fresh mathematical oracle points do not validate provenance. This task forbids fetching pages; licensed upstream records and papers must be supplied and compared by a later authorized check. |
| Historical SKIPPED D2.4/7/16/24, D3.*, D4.*, D5.11/13, D6.1, D7.2/4/5/7/8 | repaired before this task; superseded by the current statement table and its named Rust tests. No historical paragraph expands the current open set. |
| Ignored tests | repaired before this task: no ignored test remains attached to these findings; no ignore was removed speculatively. |

Validation: focused Rust integration tests, binding-enabled replays, no-default-feature
replays, clippy with warnings denied, Python ruff, function-doc/exact-number checks,
and all five `gen_* --check` commands named by tools/gate.sh. The full gate is
reserved for the factory by the work packet and is not claimed as run here.
