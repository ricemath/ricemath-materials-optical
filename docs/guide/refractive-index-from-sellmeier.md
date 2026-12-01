# Compute refractive index and derivatives with Sellmeier

Compute dimensionless refractive index and wavelength derivatives with W. Sellmeier’s dispersion formulas 1 and 2, using wavelengths in micrometres (um).

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives, sellmeier2};
fn main() -> Result<(), Error> {
    let terms = [[1.25, 1.0]]; // Test strength and resonance wavelength in um.
    let n = sellmeier(2.0_f64, 0.0, &terms)?;
    let [same_n, dn, d2n] = sellmeier_derivatives(2.0, 0.0, &terms)?;
    let n2 = sellmeier2(2.0, 0.0, &[[1.25, 1.0]])?; // Squared resonance: um^2.
    assert_eq!(n.to_bits(), same_n.to_bits());
    assert!((n - n2).abs() <= 4.0 * f64::EPSILON);
    assert!(dn < 0.0 && d2n.is_finite());
    assert!(matches!(
        sellmeier(1.0, 0.0, &terms),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sellmeier(0.0, 0.0, &terms),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_sellmeier_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_sellmeier_example`.

## Inputs and units

`lambda` must be finite and greater than zero. `a` and each strength `b` must be finite.
Rows are `[b, c]`: formula 1 requires finite `c >= 0` in um; formula 2 allows any finite `c` in um².
`a` and `b` are dimensionless. Empty terms are allowed.
The result is `n`; derivatives return `[n, dn/dlambda, d²n/dlambda²]` in dimensionless, um⁻¹ and um⁻² units.
Other wavelength units work when coefficients use those units. Use the fit’s validity interval; the API does not enforce a material range.

## Handle errors

`InvalidInput` names the first invalid argument; a bad row names `terms`.
`NoValue` means a pole, nonpositive or nonfinite `n²`, or a nonfinite derivative.
Do not evaluate at a resonance or interpret a real-index fit inside an absorption band.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

The factored formula 1 denominator limits cancellation near resonances; formula 2 uses fused multiply-add.
The derivative result’s `n` matches formula 1 bit for bit.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/sellmeier.yaml), [rustdoc source](../../src/sellmeier.rs),
[replay tests](../../tests/sellmeier.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
