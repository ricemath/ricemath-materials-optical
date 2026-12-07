# Worker notes demand-9d38ab481aeb4fccb85d6b1ac28eb04e

Task: MATOPT-SVERIF-FIX-R3-4 doc and test audit.
Plan: read AGENTS.md, tests/sverif.rs and docs/sverif/report.md; add Rust tests in tests/sverif.rs that compare public fn docs (errors, bounds) to spec files, and trace test expected values; check report verdicts.
Why: definition_of_done names tests in tests/sverif.rs.
- 06:43 added audit helpers to tests/sverif.rs; cargo not on PATH, locating it
