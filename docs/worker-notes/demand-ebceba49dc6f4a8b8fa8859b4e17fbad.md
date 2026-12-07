# Worker notes: deconflict tests/sverif.rs (MATOPT-SVERIF-FIX-R3-4-DOC-AND-TEST-AUDIT)

Plan: resolve the two conflict hunks in tests/sverif.rs from merging dev-001 into this branch.
Keep both sides' tests (union), drop duplicates, then run `cargo test --test sverif` and tools/gate.sh.
Git metadata is read-only for me; the launcher commits.

- Found 2 hunks: lines 90-109 (imports/helpers) and 695-1326 (test bodies).
- Removed markers: union of both sides in both hunks (HEAD F3 audit + dev-001 D4 fresh tests).
- D7.3 audit now finds 5 gaps (dev-001 D4.10 f32 1e-5 limit check); updated report.md row 4->5 gaps. Next: cargo test + gate.
