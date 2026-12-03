Implement the 27 numbered WebAssembly calls in the existing ABI and document their numbers.
Read the repository rules and core signatures, then write native parity and error tests first.
Keep edits to the two task files plus this required worker record; preserve the existing ABI.
Run focused tests, the release WebAssembly build and import inspection, then the project gate.
- 2026-12-03T14:27:09Z launcher: no commit for 62 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-b550ecff938b4c6d9e4e1b55e9bba923.md.
Read the ABI, core signatures and C parameter mappings; numbers 19–45 are reserved. Material metadata must retain f64 precision in both modes, so lookup serialization will bypass float conversion.
Wrote native tests first. Parity and module-error tests fail on the unchanged dispatcher with status 100 as expected; lookup coverage includes all 13 records and absent/invalid names. Implementing dispatch next.
All eight native tests passed. Clippy required smaller dispatch and parity helpers; split them by module without lint exceptions. Next: document the record format and verify the release module.
Release wasm32 build succeeded; Node reports imports [] and 363386 bytes. Documented all function numbers, material serialization and integer rules. Added malformed-row and integer cases; running the gate next.
The gate passed fixture/spec checks, formatting, Clippy and lint checks; remaining steps are running. Reduced redundant serialization code to meet the row's line budget while retaining parity coverage.
Final native tests pass (8 tests, 0.00 s runtime). The updated release build succeeded; checking its imports and a real exported call in Node while the gate finishes.
Final artifact: 363161 bytes, imports [], and an exported photon-energy call passed in Node. Gate remains active on no_std compilation; no source changes are pending.
Gate stopped at Go staticcheck because its default cache is read-only. Rust, no_std, docs and microcontroller checks passed. Rerunning with XDG_CACHE_HOME in writable temporary storage; no repository configuration changes.
- 2026-12-03T14:35:23Z launcher: no commit for 60 s; 587 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-b550ecff938b4c6d9e4e1b55e9bba923.md, wasm/src/lib.rs.
The cache override fixed staticcheck; golangci-lint reports 0 issues. The second gate has passed all Rust checks and reached Go race tests and cross builds.
Go race tests and benchmarks passed. The gate is running cross builds before its final C ABI and example checks; implementation and documentation are complete.
Completed: gate exited 0 with final line GATE GREEN using a writable temporary XDG cache. All 27 calls, native parity/error tests and ABI docs are complete; final wasm is 363161 bytes with imports []. Launcher handles commits.
