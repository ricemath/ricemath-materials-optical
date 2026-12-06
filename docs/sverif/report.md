# Release verification
Checked 2026-12-06 against base 90351d4659ecb88bdfdab214d5f56fee52b19f7c. Grade D: D45 computation policy fails in the main material range; existing oracle tolerances do not detect that policy mismatch. Product code is unchanged.
Evidence below separates fresh-point requirements from existing fixture evidence. A yes records the cited finite check; it does not prove a statement for every real input. All SKIPPED statements belong to F3.
| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.2 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.3 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.4 | yes | python3 -I tools/check_specs.py: 19 specs, 46 functions, 46 implemented, all consistent. |
| D1.5 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.6 | no | F1: PLAN.md Scope cuts excludes Tauc-Lorentz, KK and extra unit conversion; src/oscillator.rs, tabulated.rs and optical.rs implement them. |
| D1.7 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.8 | SKIPPED | F3: implemented signatures verified by check_specs; merged-row status cannot be checked without task-service access (prohibited here). |
| D1.9 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.10 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.11 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D1.12 | SKIPPED | F3: embedded records are the 13 allowed records, but original database/papers unavailable for data provenance verification. |
| D1.13 | yes | src/lib.rs public modules/re-exports; module signatures; tests/fixtures.rs and tests/materials.rs; workspace tests and no_std gate checks. |
| D2.1 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.2 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.3 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.4 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.5 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.6 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.7 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.8 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.9 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.10 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.11 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.12 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.13 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.14 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.15 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.16 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.17 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.18 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.19 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.20 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.21 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.22 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.23 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.24 | SKIPPED | F3: fresh independent O/S/X points unavailable: mpmath and scipy missing; existing per-module oracle replay is supporting evidence only, not a fresh-point check. |
| D2.25 | no | F2: D45 regression in tests/sverif.rs fails for fused_silica at 0.271_f32; bits 1069527333 versus round-once 1069527334. |
| D3.1 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.2 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.3 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.4 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.5 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.6 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.7 | SKIPPED | F3: existing fixture rule/error rows replay; exhaustive every-argument and every-function extreme-value matrix not established. New sverif energy extreme checks cover both types only. |
| D3.8 | yes | src/error.rs and tests/sverif.rs; existing Rust tests exercise the stated behavior. |
| D3.9 | yes | tests/sellmeier.rs and tests/mutants_2_oscillator_sellmeier.rs; existing Rust tests exercise the stated behavior. |
| D3.10 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.11 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.12 | yes | tests/cauchy.rs::results_without_an_index; existing Rust tests exercise the stated behavior. |
| D3.13 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.14 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.15 | yes | tests/forms.rs; existing Rust tests exercise the stated behavior. |
| D3.16 | yes | tests/formula.rs::dispatch_properties_both_precisions; existing Rust tests exercise the stated behavior. |
| D3.17 | yes | tests/formula.rs::validation_order_and_model_errors; existing Rust tests exercise the stated behavior. |
| D3.18 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.19 | yes | tests/oscillator.rs fixture replay; existing Rust tests exercise the stated behavior. |
| D3.20 | yes | tests/optical.rs::permittivity_round_trips_and_zero_is_exact; existing Rust tests exercise the stated behavior. |
| D3.21 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.22 | yes | tests/sverif.rs::given_extreme_positive_inputs_when_converted_then_finite_or_no_value; existing Rust tests exercise the stated behavior. |
| D3.23 | yes | tests/derived.rs::abbe_number_of_equal_indices_has_no_value; existing Rust tests exercise the stated behavior. |
| D3.24 | SKIPPED | F3: existing pole/band/cancellation fixtures pass; requested fresh near-boundary oracle comparison unavailable. |
| D3.25 | yes | tests/tabulated.rs; existing Rust tests exercise the stated behavior. |
| D3.26 | no | F1: Rust refractive_index accepts &Material, not an index; material(13) is None. Range rejection passes new sverif test; index error statement does not describe Rust API. |
| D3.27 | yes | tests/loader.rs and exact.tsv replay; existing Rust tests exercise the stated behavior. |
| D3.28 | yes | tests/loader.rs::exact_capacity_and_text_before_out; existing Rust tests exercise the stated behavior. |
| D3.29 | yes | tests/brendel_bormann.rs; existing Rust tests exercise the stated behavior. |
| D3.30 | yes | tests/cauchy_derivatives.rs, forms_derivatives.rs, polynomial_derivatives.rs; existing Rust tests exercise the stated behavior. |
| D3.31 | yes | tests/tauc_lorentz.rs; existing Rust tests exercise the stated behavior. |
| D3.32 | yes | tests/kk_table.rs; existing Rust tests exercise the stated behavior. |
| D3.33 | yes | tests/optical_units.rs; existing Rust tests exercise the stated behavior. |
| D3.34 | yes | tests/cauchy.rs::input_rules_in_signature_order and tests/polynomial.rs::validation_precedes_calculation_in_signature_order; existing Rust tests exercise the stated behavior. |
| D3.35 | yes | tests/loader.rs and tests/formula.rs; existing Rust tests exercise the stated behavior. |
| D4.1 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D4.2 | yes | tests/oscillator.rs fixture monotonic checks; finite test domain only, not a universal numerical proof. |
| D4.3 | yes | tests/oscillator.rs::fixture_values_are_absorbing and tests/brendel_bormann.rs::value_rows_are_passive; finite test domain only, not a universal numerical proof. |
| D4.4 | yes | tests/optical.rs::permittivity_round_trips_and_zero_is_exact; finite test domain only, not a universal numerical proof. |
| D4.5 | yes | tests/optical.rs::energy_and_wavelength_are_inverse and tests/optical_units.rs; finite test domain only, not a universal numerical proof. |
| D4.6 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D4.7 | yes | tests/derived.rs::group_index_without_dispersion_is_the_index; finite test domain only, not a universal numerical proof. |
| D4.8 | yes | tests/derived.rs::dispersion_parameter_follows_from_beta2 and silica_dispersion_changes_sign; finite test domain only, not a universal numerical proof. |
| D4.9 | yes | tests/sellmeier.rs::models_agree and dispersion_is_normal_and_order_free; finite test domain only, not a universal numerical proof. |
| D4.10 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D4.11 | yes | tests/cauchy.rs::constants_are_exact and tests/polynomial.rs::constant_and_power_terms_reduce_in_both_types; finite test domain only, not a universal numerical proof. |
| D4.12 | yes | tests/oscillator.rs::limiting_models_and_poles; finite test domain only, not a universal numerical proof. |
| D4.13 | yes | tests/brendel_bormann.rs::narrow_gaussian_equals_lorentz; finite test domain only, not a universal numerical proof. |
| D4.14 | yes | tests/tabulated.rs::results_lie_between_the_nodes and nodes_return_their_rows; finite test domain only, not a universal numerical proof. |
| D4.15 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D4.16 | yes | tests/formula.rs::dispatch_properties_both_precisions; finite test domain only, not a universal numerical proof. |
| D4.17 | yes | tests/tauc_lorentz.rs; finite test domain only, not a universal numerical proof. |
| D4.18 | yes | tests/kk_table.rs; finite test domain only, not a universal numerical proof. |
| D4.19 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D4.20 | SKIPPED | F3: fresh sweep/constant/limit/derivative or cross-binding bit check not established; upstream ranges and scipy.constants unavailable. Existing property tests provide partial evidence. |
| D5.1 | yes | C header declares 95 functions; Rust models have f64/f32 ABI twins (material/find are type-independent); header generation/symbol check in gate. |
| D5.2 | no | F1: capi/tests/replay.rs::compare expects 1 + 256 * argument position for InvalidInput; 1 is the kind, not the complete status code. |
| D5.3 | yes | capi/tests/smoke.c null input/output checks and capi/tests/mutants_1_error_kind.rs::null_pointer_code_and_detail_text_through_export. |
| D5.4 | yes | capi/src/lib.rs::run uses catch_unwind with AssertUnwindSafe and maps panic to Fault kind 4; no injected panic test established. |
| D5.5 | yes | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.6 | yes | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.7 | yes | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.8 | yes | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.9 | SKIPPED | F3: fresh points unavailable; C scoped thread test covers C, Python has test_threads.py; thread tests for every binding not established. |
| D5.10 | SKIPPED | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.11 | SKIPPED | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.12 | SKIPPED | Replay sources read (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py); corresponding gate steps passed. No missing base-surface function identified; fresh-point and exhaustive negative checks remain F3. |
| D5.13 | SKIPPED | F3: fresh points unavailable; C scoped thread test covers C, Python has test_threads.py; thread tests for every binding not established. |
| D5.14 | no | F1: PLAN.md Scope cuts still says C ABI and other languages are later despite present bindings; packed status wording must distinguish kind from status. |
| D6.1 | no | F1/F2: src/materials.rs::refractive_index explicitly converts coefficients to T; public docs do not consistently state D45/citation policy; crate docs claim all public functions have root exports but extra functions lack them. PLAN.md accuracy table lists original scope only. |
| D6.2 | yes | cargo test --doc via gate; python3 -I tools/lint/check_fn_docs.py: check_fn_docs: ok (section structure, not semantic accuracy). |
| D6.3 | no | F1/F2: src/materials.rs::refractive_index explicitly converts coefficients to T; public docs do not consistently state D45/citation policy; crate docs claim all public functions have root exports but extra functions lack them. PLAN.md accuracy table lists original scope only. |
| D6.4 | yes | src/lib.rs wavelength units; src/derived.rs units; src/cauchy.rs 0.028 constant; src/complex.rs sign convention; README.md and docs/release-checklist-0.1.md provenance warnings. |
| D6.5 | yes | src/lib.rs wavelength units; src/derived.rs units; src/cauchy.rs 0.028 constant; src/complex.rs sign convention; README.md and docs/release-checklist-0.1.md provenance warnings. |
| D6.6 | no | F1/F2: src/materials.rs::refractive_index explicitly converts coefficients to T; public docs do not consistently state D45/citation policy; crate docs claim all public functions have root exports but extra functions lack them. PLAN.md accuracy table lists original scope only. |
| D6.7 | no | F1/F2: src/materials.rs::refractive_index explicitly converts coefficients to T; public docs do not consistently state D45/citation policy; crate docs claim all public functions have root exports but extra functions lack them. PLAN.md accuracy table lists original scope only. |
| D6.8 | yes | src/lib.rs wavelength units; src/derived.rs units; src/cauchy.rs 0.028 constant; src/complex.rs sign convention; README.md and docs/release-checklist-0.1.md provenance warnings. |
| D7.1 | yes | python3 -I tools/check_fixtures.py and generator headers in tests/data; MANIFEST protects tests/fixtures and its generator sources, not every tests/data file. |
| D7.2 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.3 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.4 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.5 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.6 | yes | docs/mutants/{1-tabulated-brendel-bormann,2-oscillator-sellmeier,3-oscillator-polynomial,capi-1-error-kind}.md explain surviving equivalents; no new mutation run claimed. |
| D7.7 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.8 | SKIPPED | F3: sampled per-module independent oracle comparisons and property tests; repository-wide expected-value/tolerance/guard/error-name audit not completed. Self-replay in tests/fixtures.rs tests the harness, not model accuracy. |
| D7.9 | no | F4: prescribed gate command exits 1 at MATLAB test_pkg.m (1 of 2 passed); package temp directory is inside checkout. |

F1 (B), documentation/scope contradictions: D1.6, D3.26, D5.2, D5.14 and D6.1/3/6/7. Commands `python3 -I tools/check_specs.py` and `python3 -I tools/lint/check_fn_docs.py` pass; these check structure, not those semantic claims. Additional public module functions exist; their missing root exports are a documentation gap, not a missing implementation. No C/D/F ignored test is attached to a B finding.
F2 (D), D2.25/D6.3: src/materials.rs rounds published f64 coefficients into T before evaluating, contrary to owner D45. Source of expected behavior: D45, not an independently claimed oracle accuracy failure. The ignored test checks that required cross-precision property; it does not serve as an independent numerical oracle.
Command `cargo test --offline --locked -j 2 --test sverif -- --ignored` exits 101. Output: `given_published_coefficients_when_f32_evaluated_then_rounds_once ... FAILED`; `fused_silica at 0.271: actual 1.4975935, D45 1.4975936`; `left: 1069527333`, `right: 1069527334`; `0 passed; 1 failed`. The exact input is the f32 literal 0.271 widened to f64 for the comparison.
F3 (B), all SKIPPED rows: fresh exhaustive oracle checks, upstream material validation, task-service merge status, and checks lacking complete evidence remain open. Default Python provides numpy but lacks mpmath and scipy; local package caches contain neither. An offline venv install attempt failed on the shared read-only cache lock. No network download is allowed in this session. Generated TSV explicitly says zero fresh oracle rows; empty output is not correctness evidence. The generator currently covers core float fixtures when packages exist; supplementary derivative/unit/Tauc/KK and fresh exact rows remain follow-up work.
Missing tools/sources: cargo-public-api (fallback: src/lib.rs re-exports), llvm-tools-preview (cargo llvm-cov installed but cannot run; component install fails on read-only cache), mpmath, scipy, upstream database and papers. AGENTS.md prohibits reading/running upstream optics-library code, so --upstream-src never executes it. Coverage is not correctness evidence.
Binding read: capi/tests/replay.rs dispatches all 46 spec functions and compares core status/field/bits; mutants_1_error_kind.rs checks all six kinds/names, but does not inject caught panic/unknown core errors. wasm/tests/replay.mjs and python/tests/test_replay.py consume Rust result rows and demand function coverage. Go replay_test.go reads fixture routes directly. No absent pending binding chain is a finding. Fresh cross-binding points, negative replay mutation guards for every binding, and panic/unknown-error injection remain SKIPPED.
Static checks: no todo!, unimplemented!, panic! or unreachable! in src (rg exits 1 with no matches); check_specs and check_fn_docs pass. Original fixture files, oracle sources and protected code paths are unchanged. Existing Rust model tests ran during the workspace check; the initial check failed only because the report was not yet written, proving the report-completeness test detects a missing statement.
F4 (B), gate environment conflict: prescribed TMPDIR is target/sverif-tmp inside the checkout. matlab/tests/test_pkg.m calls tempname() there, but build_pkg rejects an in-checkout output. Exact gate exits 1: `test_pkg.m: 1 of 2 passed`; focused Octave verbose test reports `Output directory must be outside the checkout`. No GATE GREEN was reached. This row cannot change MATLAB code or the mandated temporary-directory policy. Earlier gate stages passed: Rust workspace/no_std/docs, validation report, Go race/cross-builds, C (854 checks), wasm native-bit replay, Python (113 tests), Perl (768 checks), and MATLAB replay (1900 rows, 46 functions, 0 differences). Focused sverif: 5 passed, 1 ignored (0.01 s).
SVERIF: D 2026-12-06 90351d4659ecb88bdfdab214d5f56fee52b19f7c
