I will read the project plan and inspect the Rust 1.85-incompatible code and gate setup.
I will replace incompatible constructs while preserving behavior, then add the requested MSRV check with missing-toolchain handling.
I will run focused checks for the changed files and document each result here as I go.
- 2026-12-27T01:16:16Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-f8e95ca22a5842bcae3c0f81fe1723f0.md, tools/gate.sh.
Rust 1.85 workspace release check passed; the gate already had a Cargo.toml-derived MSRV step, so I retained it.
C API library tests passed (74/74) on Rust 1.85. Next I am checking formatting and the gate step syntax/version path, then I will finish with the focused evidence.
Rust 1.85 rustfmt component is unavailable, so formatting was checked with the installed formatter; shell syntax and the exact gate MSRV command passed.
