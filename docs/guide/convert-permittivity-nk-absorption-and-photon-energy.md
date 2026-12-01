# Convert permittivity, n and k, absorption and photon energy

Convert complex relative permittivity to refractive index n and extinction coefficient k, compute absorption in inverse wavelength units, and convert photon energy (eV) to wavelength (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

```rust
use ricemath_materials_optical::{Error, optical};
fn main() -> Result<(), Error> {
    let eps = optical::permittivity_from_nk(2.0_f64, 0.25)?;
    let nk = optical::nk_from_permittivity(eps)?;
    let alpha = optical::absorption_coefficient(nk.im, 2.0)?; // um^-1.
    let energy = optical::photon_energy_ev(2.0_f64)?; // eV.
    let lambda = optical::wavelength_um(energy)?; // um.
    assert!((lambda - 2.0).abs() < 1e-12);
    println!("n+ik={nk:?}, alpha={alpha}, E={energy}, lambda={lambda}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range |
|---|---|---|
| `eps.re`; `eps.im`, `n`, `k` | 1 | Finite; imaginary part, n and k >= 0 |
| `lambda`; `lambda_um`; `energy_ev` | Coefficient wavelength unit; um; eV | Finite, > 0 |

`nk_from_permittivity` returns the root with nonnegative n and k. The sign convention is exp(-i omega t). Absorption is 4 pi k / lambda; use um for an answer in um⁻¹.

## Handle errors and pitfalls

`InvalidInput` names the first invalid argument (`eps` for either component). Negative loss is rejected. `NoValue` means a nonfinite result. Propagate with `?`; avoid mixing wavelength units. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/optical.yaml) and [Rust validation tests](../../tests/optical.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
