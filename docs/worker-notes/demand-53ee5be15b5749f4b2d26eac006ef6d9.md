Plan: inspect the existing gate and prerequisite tests, then add the missing release metadata and CI workflow.
Keep owner identifiers blank and preserve the existing citation text.
Add failing release validation tests first, implement one gate step, then run focused tests and the project gate.
Inspection: the existing CI prerequisite tests extract individual gate steps; release tests will use the same isolation pattern.
CITATION.cff has a reference DOI that must remain unchanged; blank-field checks will apply to release and owner metadata.
Red test: all 15 release scenarios failed on the missing gate step before implementation.
Added Zenodo metadata, pinned CI actions, runner setup, and standard-library release validation; citation content is unchanged.
Focused verification: all 53 Node prerequisite and release tests pass; both shell scripts pass bash syntax checks. Full gate is running.
Added CI contract coverage; all 54 focused tests pass. Full gate has passed release checks, fixture checks, lint, and reached Rust tests.
Review: CI uses the requested hashes and Rust run step; setup fetches the root and capi manifests used by the gate. No publication command added.
Full gate continues through no_std tests; focused tests cover filled DOI in each file, owner ORCID, release dates, invalid JSON, titles, licenses, and CFF version.
First full gate stopped at Go staticcheck because its default cache is on a read-only filesystem. Rerun with XDG_CACHE_HOME under target/; no gate behavior change is needed.
Final review confirms only the requested release and workflow paths plus the required worker note changed in this task; total additions remain below 400 lines.
Rerun with a writable cache passed Go staticcheck and golangci-lint (zero issues), and is now running race tests.
- 2026-12-04T19:01:22Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-53ee5be15b5749f4b2d26eac006ef6d9.md, tools/gate.sh.
Cross builds, C checks, WebAssembly replay (1900 fixture rows), and Python binding tests (113 passed) are green. Gate is finishing Perl checks.
Completed: all 54 focused tests pass; full tools/gate.sh exits 0 with last line GATE GREEN using XDG_CACHE_HOME under target/ for this restricted environment. Final diff whitespace check passes.
