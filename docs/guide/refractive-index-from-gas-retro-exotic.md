# Compute refractive index with gas, Lorentz-Lorenz and exotic forms

Compute dimensionless gas refractive index (formula 6), the Lorentz-Lorenz form (formula 8, retro) and the exotic form (formula 9), with wavelengths in micrometres (um).

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{
    Error,
    forms::{exotic, gas, retro},
};
fn main() -> Result<(), Error> {
    let n = gas(2.0_f64, 0.0, &[[0.25, 1.0]])?; // Test coefficients.
    assert!(n > 1.0);
    assert_eq!(retro(2.0_f64, &[0.0; 4])?.to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        exotic(2.0_f64, &[4.0, 0.0, 0.0, 0.0, 0.0, 1.0])?.to_bits(),
        2.0_f64.to_bits()
    );
    assert!(matches!(
        gas(1.0, 0.0, &[[0.25, 1.0]]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        retro(0.0, &[0.0; 4]),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_forms_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_forms_example`.

## Inputs and units

`lambda` must be finite and greater than zero; all other inputs must be finite.
Gas uses `n = 1 + a + sum b/(c-lambda^-2)`: `a` is dimensionless; rows `[b,c]` have units um⁻² for both values.
Retro uses `r = C1 + C2 lambda²/(lambda²-C3) + C4 lambda²`, then `n² = (1+2r)/(1-r)`.
Its `[C1,C2,C3,C4]` units are dimensionless, dimensionless, um² and um⁻².
Exotic uses `n² = C1 + C2/(lambda²-C3) + C4 (lambda-C5)/((lambda-C5)²+C6)`.
Its `[C1,...,C6]` units are dimensionless, um², um², um, um and um².
Another consistent wavelength unit is allowed. Stay within the supplied fit’s range; no material interval is checked.
The gas form is not a full temperature, pressure or humidity model.

## Handle errors

`InvalidInput` names the first invalid argument (`terms` or `c` for arrays).
`NoValue` means a zero denominator, nonpositive or nonfinite `n` or `n²`, or retro’s `r >= 1`.
Retro and exotic check denominators even when a numerator coefficient is zero.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

Retro and exotic use fused multiply-add for their `lambda²-C3` denominators. Gas sums the correction before adding one.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/forms.yaml), [rustdoc source](../../src/forms.rs),
[replay tests](../../tests/forms.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
