Implement the C API document and a small C99 example within the named paths.
Add a gate check comparing static and shared example output with the document.
Verify a changed expected number fails, restore it, then run the project gate.
Keep the existing API and fixture data unchanged; launcher handles commits.
Read boundary implementation and header; preparing a table of exact C signatures and a gate comparison that fails before the example exists.
Gate comparison first failed on the missing example as intended; added the example, public text additions, and the API document with 46 paired rows plus three helpers.
Static and shared example output matches the captured document block; strict GCC C lint passes. Changed one expected number: gate step failed with exit 1; restored the block. Commit-message note: negative comparison verified.
Full gate passed fixture/spec checks, formatting and clippy so far. Confirmed 95 declarations are covered in the document and the example has 39 lines; waiting for remaining gate checks.
Full gate caught clang-tidy requiring braces around if bodies; added braces without changing behavior (45 lines). Re-running the full gate.
C lint now passes including clang-tidy; full gate is compiling the workspace tests. Base comparison confirms README, CHANGELOG and PLAN contain only the requested additions.
- 2026-12-03T13:54:22Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, capi/examples/example.c, docs/c-api.md, docs/worker-notes/demand-eb1449fa481847b9ba4bdf19d90d1eb2.md, tools/gate.sh.
Workspace tests passed, including 18 documentation tests, 73 C boundary tests and four fixture/thread replay tests. Validation report matches; gate now builds and runs no_std tests.
no_std tests, warning-free Rust documentation and microcontroller build passed. Gate continues through existing Go checks before the C example comparison.
Gate stopped at existing Go staticcheck because its default cache is read-only. Re-running with XDG_CACHE_HOME in /tmp, keeping every gate check enabled.
- 2026-12-03T13:56:23Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, capi/examples/example.c, docs/c-api.md, docs/worker-notes/demand-eb1449fa481847b9ba4bdf19d90d1eb2.md, tools/gate.sh.
Cache-adjusted gate again passed Rust, C lint, documentation and no_std checks; Go analysis is still running with its writable cache.
Go lint reports zero issues; race tests and benchmarks passed. Waiting for existing cross builds and the final C static/shared output comparison.
Complete: full gate exited 0 with final line GATE GREEN using XDG_CACHE_HOME=/tmp/matopt-c-library-8-cache. Both C link modes match the document; changed-number rejection was verified and restored. Launcher handles commits; no git writes performed.
