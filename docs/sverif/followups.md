KEY_TAIL: SVERIF-FIX-1-MATERIAL-F32
TITLE: Apply D45 to published material coefficients
SIZE: m
DEPENDS_ON: none
TEXT:
F2: evaluate published f64 material coefficients in f64 at the caller's exact wavelength and round the result once. Enable tests/sverif.rs::given_published_coefficients_when_f32_evaluated_then_rounds_once. May change src/materials.rs, its spec and tests, tests/sverif.rs; oracle/fixture changes require a separately authorized generator row. Preserve general caller-type algorithms and error ordering.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a built-in material and an in-range f32 wavelength, When evaluated, Then the result equals f64 evaluation rounded once (tests/sverif.rs::given_published_coefficients_when_f32_evaluated_then_rounds_once).
2. Given nonfinite or out-of-range f32 inputs, When evaluated, Then InvalidInput still names lambda_um (tests/materials.rs).
3. Given existing f64 material fixtures, When replayed, Then values and errors remain within their existing bounds (tests/materials.rs::refractive_index_replays).

KEY_TAIL: SVERIF-FIX-2-SCOPE-DOCS
TITLE: Reconcile scope and computation policy documentation
SIZE: m
DEPENDS_ON: none
TEXT:
F1: reconcile PLAN.md scope cuts with the implemented supplementary functions, crate-root export claims, material-index wording and packed C status description. May change PLAN.md, README.md, docs/, spec/ and public source doc comments; no algorithm changes. No ignored test is attached to this grade B finding.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public function list, When compared with release scope and crate docs, Then each implemented supplementary module function is described with its actual access path (tests/doc_examples.rs).
2. Given C InvalidInput and Rust material signatures, When documentation is checked, Then status kind/argument position and Material versus index distinctions agree with the API (tests/doc_examples.rs).
3. Given every public function, When docs are checked, Then units, range, citation provenance and caller-type or round-once computation policy are present (tests/doc_examples.rs).

KEY_TAIL: SVERIF-FIX-3-VERIFICATION
TITLE: Complete skipped independent verification and binding evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F3/F4: resolve the checkout-local TMPDIR versus package-build-outside-checkout gate conflict in an owner-authorized gate/MATLAB row; these protected changes are not authorized here. Complete all SKIPPED statement checks in report.md using an available oracle environment and licensed upstream material files. Extend tools/sverif/fresh_points.py and tests/sverif.rs to cover all 46 functions, fresh exact rows, regime sides, material endpoints and both float types, with route O/S/X bounds and rounding-aware nonoverlap. May change tools/sverif/, tests/sverif.rs, tests/sverif/generated/ and docs/sverif/; product paths stay unchanged. Limits: tests only. No ignored test is attached to this grade B finding. Do not execute upstream optics-library code. Record missing source/tool checks as SKIPPED, and obtain merge status only through authorized task-id access.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given available oracle packages, When the generator runs, Then each numerical public function has 3 to 6 fresh rounded-input points and each exact function has new text/lookup cases (tests/sverif.rs).
2. Given generated points, When Rust replay runs, Then f32/f64 outputs meet unchanged O/X route bounds and no rounded input matches the existing fixtures (tests/sverif.rs).
3. Given each base binding, When fresh points, error variants, thread calls and mutated replay copies run, Then outputs match native values and mutations fail (tests/sverif.rs with authorized language-specific binding checks).
4. Given every skipped statement, When evidence is obtained, Then report.md records the actual result, source and command without inferring correctness from coverage (tests/sverif.rs::given_report_when_read_then_each_statement_has_a_verdict).
