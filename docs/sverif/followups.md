# Follow-ups after recheck 4 (base e44a301)

Open findings only. Each one is named again in the disposition table below.
Go bit identity (R4-1) needs a change of the Go numerical primitives; the flat
length contract (R4-3) needs an owner decision on the wasm status word.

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
| R4-5: D6.7 | repaired (rechecked 2027-01-01). `given_report_when_read_then_each_statement_has_a_verdict` checks the accuracy table and function lists and requires audit: 0 gaps. No PLAN.md edit is needed. |
| R4-6: D7.3 | repaired. `narrow_gaussian_equals_lorentz` uses a Gaussian Taylor-remainder bound plus the existing spec roundoff floor. `threshold_and_high_energy_limits` uses generated O/S/X finite-energy corrections plus the fixture budgets for both types. `models_agree` budgets central-difference truncation and rounding. The Sellmeier f32 limit budgets operations and coefficient conversion. The zero-gap audit passes. |
| D1.8 | open / SKIPPED. Implemented signatures are locally checkable; merged task-service status is not a repository fact and service access is prohibited. An authorized owner/service check is necessary. |
| D1.12, D2.23 | open / SKIPPED. No upstream database files or papers were supplied for coefficient/provenance comparison. Fresh mathematical oracle points do not validate provenance. This task forbids fetching pages; licensed upstream records and papers must be supplied and compared by a later authorized check. |
| Historical SKIPPED D2.4/7/16/24, D3.*, D4.*, D5.11/13, D6.1, D7.2/4/5/7/8 | repaired before this task; superseded by the current statement table and its named Rust tests. No historical paragraph expands the current open set. |
| Ignored tests | repaired before this task: no ignored test remains attached to these findings; no ignore was removed speculatively. |

Validation: focused Rust integration tests, binding-enabled replays, no-default-feature
replays, clippy with warnings denied, Python ruff, function-doc/exact-number checks,
and all five `gen_* --check` commands named by tools/gate.sh. The full gate is
reserved for the factory by the work packet and is not claimed as run here.
