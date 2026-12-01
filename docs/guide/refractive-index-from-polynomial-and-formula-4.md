# Compute refractive index with polynomial formula 3 and formula 4

Compute dimensionless refractive index from a polynomial in wavelength (formula 3) or the general refractiveindex.info formula 4, using wavelengths in micrometres (um).

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{
    Error,
    polynomial::{formula4, polynomial},
};
fn main() -> Result<(), Error> {
    let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]])?; // Test n^2 = 9.
    let mut c = [0.0_f64; 17];
    c[0] = 1.0;
    c[9] = 2.0;
    c[10] = 2.0; // C10 lambda^C11.
    assert_eq!(n.to_bits(), 3.0_f64.to_bits());
    assert_eq!(formula4(2.0, &c)?.to_bits(), n.to_bits());
    assert!(matches!(
        polynomial(2.0, -1.0, &[]),
        Err(Error::NoValue { .. })
    ));
    c[3] = -1.0;
    assert!(matches!(formula4(2.0, &c), Err(Error::InvalidInput { .. })));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_polynomial_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_polynomial_example`.

## Inputs and units

`lambda` must be finite and greater than zero. All coefficients and exponents must be finite.
Formula 3 uses `n² = a + sum c lambda^p`, rows `[c, p]`: `a` and `p` are dimensionless; `c` is in um⁻ᵖ.
Formula 4 takes `[C1, ..., C17]`, with `C4 >= 0` and `C8 >= 0`.
It sums `C1`, rational terms `(k,e,r,f) = (C2,C3,C4,C5)` and `(C6,C7,C8,C9)`, and power pairs `(C10,C11)` through `(C16,C17)`.
Each rational term is `k lambda^e/(lambda²-r^f)`; `r^f` must be in um² and `k` in um²⁻ᵉ.
Each power term is `k lambda^e`, with `k` in um⁻ᵉ. Exponents and `C1` are dimensionless.
Use the coefficient wavelength unit and its fitted range; the API does not enforce a material interval.

## Handle errors

`InvalidInput` names `lambda`, `a`, `terms` or `c`. Even inactive coefficients must pass input checks.
`NoValue` means a nonzero rational term is at a pole, or `n²` is nonpositive or nonfinite.
Zero coefficients skip their terms, including unused formula 4 poles.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

Formula 4 uses fused multiply-add for resonance denominators. Both functions return the positive square root of `n²`.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/polynomial.yaml), [rustdoc source](../../src/polynomial.rs),
[replay tests](../../tests/polynomial.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
