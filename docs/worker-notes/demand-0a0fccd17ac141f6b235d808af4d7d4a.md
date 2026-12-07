Plan: add Rust tests in tests/sverif.rs for D2.4 (fractional/zero exponent), D2.7 (zero coeff at pole), D2.16 (evaluate vs direct, formulas 1-9), D2.24 (stable vs plain at 2^-30/-20/-10); update report rows. Oracle values via independent f64/libm-free formulas in tests, no typed fixtures.
Tests in tests/sverif/boundary_cases.rs; report rows D2.4/7/16/24 now yes; running gate
- 2026-12-07T04:59:53Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-0a0fccd17ac141f6b235d808af4d7d4a.md, tests/sverif.rs, tests/sverif/boundary_cases.rs.
- 2026-12-07T05:00:54Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-0a0fccd17ac141f6b235d808af4d7d4a.md, tests/sverif.rs, tests/sverif/boundary_cases.rs.
- 2026-12-07T05:01:54Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-0a0fccd17ac141f6b235d808af4d7d4a.md, tests/sverif.rs, tests/sverif/boundary_cases.rs.
- 2026-12-07T05:02:55Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-0a0fccd17ac141f6b235d808af4d7d4a.md, tests/sverif.rs, tests/sverif/boundary_cases.rs.
- 2026-12-07T05:03:56Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-0a0fccd17ac141f6b235d808af4d7d4a.md, tests/sverif.rs, tests/sverif/boundary_cases.rs.
Gate green; done.
