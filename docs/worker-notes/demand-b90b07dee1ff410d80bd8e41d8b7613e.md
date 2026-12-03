Plan: add workspace member wasm/ (plain C ABI, thread_local state), the 19 calls of this row, docs/wasm.md, AGENTS.md exception text.
Function numbers follow the export lines of capi/src/lib.rs (46); numbers 19 and up answer BadCall (100) until part 2.
Core functions without a C export: none found among the root re-exports, so the count test is 46 + 0.
Tests are native unit tests in wasm/src/lib.rs; expected values come from calling the core directly.
- 2026-12-03T14:09:22Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: AGENTS.md, Cargo.toml, docs/worker-notes/demand-b90b07dee1ff410d80bd8e41d8b7613e.md, wasm/Cargo.toml.
- 2026-12-03T14:12:53Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/wasm.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-b90b07dee1ff410d80bd8e41d8b7613e.md, wasm/Cargo.toml, wasm/src/lib.rs.
- 2026-12-03T14:13:53Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/wasm.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-b90b07dee1ff410d80bd8e41d8b7613e.md, wasm/Cargo.toml, wasm/src/lib.rs.
- 2026-12-03T14:14:53Z launcher: no commit for 60 s; 481 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/wasm.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-b90b07dee1ff410d80bd8e41d8b7613e.md, wasm/Cargo.toml, wasm/src/lib.rs.
