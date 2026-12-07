Plan: add Rust tests in tests/sverif.rs for D2.4 (fractional/zero exponent), D2.7 (zero coeff at pole), D2.16 (evaluate vs direct, formulas 1-9), D2.24 (stable vs plain at 2^-30/-20/-10); update report rows. Oracle values via independent f64/libm-free formulas in tests, no typed fixtures.
Tests in tests/sverif/boundary_cases.rs; report rows D2.4/7/16/24 now yes; running gate
