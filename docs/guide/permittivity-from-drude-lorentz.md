# Compute complex relative permittivity with Drude and Lorentz models

Compute dimensionless complex relative permittivity (dielectric function) with P. Drude, H. A. Lorentz and Rakic Drude-Lorentz models, using frequencies in rad/s or energy equivalents in eV.

## Run the example

Use the local dependency setup in the [README](../../README.md#install-and-compute-a-refractive-index).
Save this complete example as `src/main.rs` in your application and run `cargo run --offline`.
These are test numbers, not material coefficients. All arguments in a call use the same float type.

```rust
use ricemath_materials_optical::{
    Error,
    oscillator::{drude, drude_lorentz, lorentz},
};
fn main() -> Result<(), Error> {
    let eps = drude(1.0_f64, 1.0, 2.0, 1.0)?; // Test energy parameters in eV.
    assert_eq!(eps.re.to_bits(), (-1.0_f64).to_bits());
    assert_eq!(eps.im.to_bits(), 2.0_f64.to_bits());
    assert!(lorentz(1.0, 1.0, &[[1.0, 2.0, 0.25]])?.im > 0.0);
    let combined = drude_lorentz(1.0_f64, 2.0, 1.0, 1.0, &[])?;
    assert_eq!(combined.re.to_bits(), eps.re.to_bits());
    assert!(matches!(
        lorentz(2.0, 1.0, &[[1.0, 2.0, 0.0]]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        drude(0.0, 1.0, 2.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
```

The same block runs in [`tests/doc_examples.rs`](../../tests/doc_examples.rs), test `guide_oscillator_example`.
From this checkout, run `cargo test --offline --locked -j 2 --test doc_examples guide_oscillator_example`.

## Inputs and units

`omega` must be finite and greater than zero. All inputs must be finite.
Use one frequency unit throughout, such as rad/s, or eV for every energy equivalent; never mix them.
Drude takes dimensionless `eps_inf`, nonnegative plasma frequency `omega_p` and damping `gamma`.
Lorentz rows are `[A,w,g]`: strength `A` has squared frequency units; resonance `w` and damping `g` are nonnegative frequencies.
Rakic Drude-Lorentz rows are `[f,w,g]`, with dimensionless `f`; `omega_p`, dimensionless `f0` and `gamma0` must be nonnegative.
Both row strengths `A` and `f` may have either sign. `eps_inf` may have either sign.
No universal upper frequency bound is enforced; use the fitted model’s interval.
The output `Complex { re, im }` is `eps1 + i eps2`. Nonnegative strengths and damping give the passive sign `eps2 >= 0`.

## Handle errors

`InvalidInput` names the first invalid argument; bad rows name `oscillators`.
`NoValue` means either result component is nonfinite or an oscillator has an undamped pole.
Even a zero-strength Lorentz oscillator at an undamped pole returns `NoValue`.
Match `Error` with a fallback arm because it is non-exhaustive.

## Check accuracy

Oscillator denominators use `(w-omega)(w+omega)` near resonance and Smith complex division.
The imaginary component follows the crate’s `n + i k` convention; these results are permittivity, not `n` and `k`.
Both `f32` and `f64` are supported. Fixture checks use `|y-o| <= k (eps scale + tiny)`,
with row-specific scales and bounds, not a fixed decimal accuracy guarantee.
Route O uses high-precision mpmath; route S checks another form; route X uses NumPy/SciPy;
route P checks Rust properties. This validates calculation, not experimental fit accuracy.
No aggregate validation report is present in this checkout.
See the [spec](../../spec/oscillator.yaml), [rustdoc source](../../src/oscillator.rs),
[replay tests](../../tests/oscillator.rs) and [validation rules](../../PLAN.md#sources-and-validation-routes).
Citations in the spec remain `read: none`, with `locator: missing`; no source review is claimed here.

[Choose another model](../../README.md#what-you-can-compute).
