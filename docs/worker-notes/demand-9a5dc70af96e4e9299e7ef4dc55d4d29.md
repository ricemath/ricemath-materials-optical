I will inspect the repository rules and existing plain API coverage first.
I will pin public signatures and scalar result bits using a repeatable generator, without changing library sources.
I will document uncertainty scope and seams, add dependency-free call timings, and run focused tests and the project gate.
- 2026-12-23T09:50:45Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-9a5dc70af96e4e9299e7ef4dc55d4d29.md.
- 2026-12-23T09:51:46Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9a5dc70af96e4e9299e7ef4dc55d4d29.md.
Inspection found the actual generated C header is capi/include/ricemath_materialsoptical.h; the test will pin that header and the expanded Rust API, including Float and Complex helpers.
The first focused run exposed the missing benchmark target while scaffolding; that target now exists. The regression test and explicit baseline writer share only read-only capture code.
- 2026-12-23T09:53:47Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, benches/plain_calls.rs, docs/worker-notes/demand-9a5dc70af96e4e9299e7ef4dc55d4d29.md, tests/plain_api/support.rs, tests/plain_api_unchanged.rs, tools/oracle/gen_plain_api.rs.
The new regression tests first failed on the absent baseline/table, then all three passed after generation (0.01 seconds). Seam calculations now cover the root and Smith-division branches, Tauc-Lorentz gap and zero amplitude, and excluded poles/range boundaries.
All three focused tests pass. The first lint pass found formatting and function-length issues, now being corrected; page validation required the standard function descriptions, which the generator now copies from the existing public page. Scalar timings were measured for Sellmeier, absorption and photon energy.
Focused Rust lint checks now pass. The full gate reached Clippy and exposed a generator-doc markup issue, which is fixed; the next gate run is in progress. New page framing and generated function meanings pass the page checker.
Expanded the pins to include numeric Float and Complex helpers and added an explicit three-points-per-precision coverage test. All four tests pass in 0.04 seconds. Review also found zero-coefficient skip seams in Conrady derivatives; the generator now calculates their smooth limits and slopes.
The full gate has passed prerequisite, provenance/fixture, page, Clippy, and lint checks and is running the workspace tests. Generated artifacts remain separate from tests/fixtures, and no library source or C header has changed.
