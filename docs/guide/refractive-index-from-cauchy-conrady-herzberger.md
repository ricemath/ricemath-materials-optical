# Compute refractive index with Cauchy, Conrady and Herzberger

Compute dimensionless refractive index with Cauchy (formula 5), A. E. Conrady and Herzberger (formula 7) dispersion models, using wavelengths in micrometres (um).

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{
    Error,
    cauchy::{cauchy, conrady, herzberger},
};
fn main() -> Result<(), Error> {
    let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]])?; // Test coefficients.
    assert!((n - 1.5625).abs() <= 4.0 * f64::EPSILON);
    assert!(conrady(2.0, 1.5, 0.25, 0.0)? > 1.5);
    assert_eq!(
        herzberger(2.0_f64, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0])?.to_bits(),
        1.5_f64.to_bits()
    );
    assert!(matches!(cauchy(2.0, -1.0, &[]), Err(Error::NoValue { .. })));
    assert!(matches!(
        conrady(0.0, 1.5, 0.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_cauchy_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_cauchy_example`.

## Inputs and units

`lambda` must be finite and greater than zero; every coefficient and exponent must be finite.
Cauchy uses `n = a + sum c lambda^p`, rows `[c, p]`, dimensionless `a` and `p`, and `c` in um⁻ᵖ.
Conrady uses `n = a + b/lambda + c/lambda^3.5`: `a` is dimensionless, `b` is in um and `c` in um³⋅⁵.
Herzberger requires um because `L = 1/(lambda² - 0.028)` has units um⁻².
Its `[C1, ..., C6]` multiply `[1, L, L², lambda², lambda⁴, lambda⁶]`; units are dimensionless, um², um⁴, um⁻², um⁻⁴ and um⁻⁶.
Cauchy and Conrady can use another consistent wavelength unit. Supply the fit’s validity interval yourself; no material range is enforced.

## Handle errors

`InvalidInput` names the first invalid argument (`terms` or `c` for a bad array).
`NoValue` means nonpositive or nonfinite `n`, or the Herzberger denominator is zero.
Avoid the Herzberger pole at `lambda² = 0.028 um²`.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

These functions fit `n` directly. Formula 3 instead fits `n²`; do not exchange their coefficients.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/cauchy.yaml), [rustdoc source](../../src/cauchy.rs),
[replay tests](../../tests/cauchy.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
