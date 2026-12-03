Will inspect the C ABI, fixtures, and gate before adding the C99 smoke program.
Will cover exported functions, layouts, values, and error details with shared typed checks.
Will verify a deliberately reordered result layout fails, restore it, then run the project gate.
Inspected the ABI header and gate; the CodeGraph index is empty, so source reads are direct.
- 2026-12-03T12:58:39Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-b51f304ca9ea4aa99a58b1abfa88eccc.md.
Added the shared f64/f32 C smoke checks; building the static library for the first focused run.
The first focused run compiled cleanly and ran 776 checks; five assertions need the exact public error strings.
Mutation experiment: exchanged Complex re/im fields in capi/src/lib.rs and regenerated the header; smoke exited 1 with offset failures for both types. Restored source and header byte for byte. Current smoke: 778 checks pass.
Confirmed smoke object references all 95 header exports. The full gate is running, including installed C analyzers and sanitizers.
Added successful formula/table parsing, borrowed-reference checks, null table output preservation, and NoValue coverage; focused smoke passes 854 checks.
Updated smoke passes clang-tidy and cppcheck; GCC analyzer and sanitizer rerun are in progress while the gate completes no_std tests.
All 854 checks pass under ASan/UBSan and GCC analyzer. Clang-tidy and cppcheck pass. Gate has passed workspace/no_std tests, rustdoc, and microcontroller build; Go steps remain.
First gate stopped at staticcheck because its default cache is read-only. Rerunning with process-local cache paths under target/check-cache; no source fix needed.
The gate rerun passes the updated C lint/sanitizer checks and Rust tests; writable linter caches are confined to ignored target/.
Go staticcheck and golangci-lint now pass with writable caches; gate is running race tests and cross-builds. No implementation faults found.
Race tests pass; waiting for Go cross-builds before the final C header and smoke steps.
Full gate exits 0 with final GATE GREEN and 854 smoke checks. Running the unchanged full gate with only cc discovery simulated unavailable to prove SKIPPED behavior.
Missing-cc simulation: full gate exits 0, C99 smoke step prints SKIPPED: cc is not installed, final line GATE GREEN.
Commit-message evidence: Add C99 smoke test (854 checks); exchanging Complex re/im fields and regenerating the header causes f64/f32 offset failures and exit 1; restored both files byte for byte.
Completed: all 95 exports covered, 854 checks pass in 0.006 seconds, installed C analyzers and ASan/UBSan pass, both gate paths are green. Launcher handles commits; no git write was attempted.
