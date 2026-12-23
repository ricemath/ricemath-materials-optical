Review repository rules and the existing uncertainty work before edits.
Fix the reported generator lint findings and reduce excess test code while preserving coverage.
Run focused Rust checks, generator checks, page validation, and the declared project gate.
Removed duplicate capture names; focused tests retain all pins. Generator lint checks now pass; reducing the remaining test scaffolding before the full gate.
Generator lint checks pass; full gate running. Removed intermediate capture allocations and preserved all pinned normal points.
Test-related files now total 1000 lines including generated pins and the baseline writer. All four regression tests pass in 0.02 seconds; generators regenerated without output changes.
Full gate reached Go linting, then failed because the default staticcheck cache is outside writable roots. Retry uses a temporary cache directory; corrected the focused Clippy empty-assert finding.
Final review confirms no library-source or generated-data changes. Shared capture uses static names and one bit-encoding path for both precisions; all original regression scenarios remain.
Final focused tests: four passed in 0.02 seconds. Vulture, Refurb, Ruff, Clippy and page validation pass; the full gate is continuing with writable caches.
Full gate passed standard and no_std Rust tests and is running SIMD and binding checks; no further code changes are needed.
