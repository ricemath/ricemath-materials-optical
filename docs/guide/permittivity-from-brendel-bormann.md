# Compute complex relative permittivity with Brendel-Bormann

Compute dimensionless complex relative permittivity (dielectric function) with the Brendel-Bormann model of Gaussian-broadened Lorentz resonances, using frequencies in rad/s or energy equivalents in eV.

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{Error, brendel_bormann::brendel_bormann};
fn main() -> Result<(), Error> {
    // Test energy parameters in eV; row is [strength, resonance, damping, width].
    let rows = [[0.5, 2.0, 0.25, 0.1]];
    let eps = brendel_bormann(1.0_f64, 2.0, 0.5, 0.1, &rows)?;
    assert!(eps.re.is_finite() && eps.im > 0.0);
    let vacuum = brendel_bormann(1.0_f64, 0.0, 0.0, 0.0, &[])?;
    assert_eq!(vacuum.re.to_bits(), 1.0_f64.to_bits());
    assert_eq!(vacuum.im.to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        brendel_bormann(1.0, 2.0, 0.5, 0.1, &[[0.5, 2.0, 0.25, 0.0]]),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_brendel_bormann_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_brendel_bormann_example`.

## Inputs and units

All inputs must be finite. `omega > 0`; `omega_p`, `f0` and `gamma0` must be nonnegative.
Each oscillator is `[f,w,g,s]`: dimensionless strength `f` may have either sign; resonance `w` and damping `g` are nonnegative; Gaussian width `s > 0`.
`f0` is dimensionless. Use the same frequency unit for `omega`, `omega_p`, `gamma0`, `w`, `g` and `s`.
For example, use rad/s throughout or eV throughout for energy equivalents.
No universal upper frequency bound is enforced. The spec’s fixture sweep covers 0.3 to 6, not a universal material validity interval.
The output is `Complex { re, im } = eps1 + i eps2`. Positive damping and nonnegative strengths use the passive sign convention.

## Handle errors

`InvalidInput` names the first invalid argument in signature order; an invalid row names `oscillators`.
`NoValue` means either result component is nonfinite in the selected float type.
Zero Gaussian width is invalid, including for a zero-strength row. Use the unbroadened Lorentz model for that case.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

The model uses a private Faddeeva function to average Lorentz oscillators over Gaussian resonance broadening.
Its fixture bound is norm-wise with `k = 2^20` for `f64` and `k = 2^8` for `f32`, as specified in the crate.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/brendel_bormann.yaml), [rustdoc source](../../src/brendel_bormann.rs),
[replay tests](../../tests/brendel_bormann.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
