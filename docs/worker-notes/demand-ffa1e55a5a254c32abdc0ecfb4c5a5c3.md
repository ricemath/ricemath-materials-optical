Repair the optical unit generator post-check findings within the assigned file set.
Read repository scope and provenance before changing the existing implementation.
Reduce generator complexity and function count, preserve independent oracle routes, then run focused tests and the project gate.
- 2026-12-02T05:41:25Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-ffa1e55a5a254c32abdc0ecfb4c5a5c3.md, spec/optical_units.yaml, src/optical.rs, tests/data/optical_units.tsv, tests/data/optical_units_f32.tsv, tests/optical_units.rs, tools/oracle/gen_optical_units.py.
Reproduced all three pyright errors and confirmed the existing focused Rust test passes. Refactoring to eight total functions and reusing oracle error generation; adding infinity cases.
Generator now passes pyright and ruff; regenerated both fixture files with independent O/S/X routes and infinity input errors. Corrected a delimiter introduced while consolidating test helpers.
Focused optical_units Rust test passes with expanded counts; pyright reports zero errors, ruff and vulture pass. Eight task functions remain (five API, two test, one generator); running the full gate.
Completed: focused Rust test, pyright, ruff and vulture pass; full tools/gate.sh ends GATE GREEN, including no_std and microcontroller builds. Function count reduced from 14 to 8; oracle data regenerated, no hand edits.
