# Convert optical constants and compute dispersion

Convert complex permittivity, refractive index n, extinction coefficient k, absorption and photon energy, and compute group index, GVD and Abbe number using wavelengths in micrometres (um).

## Run the examples

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index). Save each example separately as `src/main.rs` and run `cargo run --offline`. Example numbers are test inputs.

### Convert optical constants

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

### Compute group index, GVD, dispersion and Abbe number

```rust
use ricemath_materials_optical::{Error, derived, sellmeier_derivatives};
fn main() -> Result<(), Error> {
    let [n, dn, d2n] = sellmeier_derivatives(2.0_f64, 0.0, &[[1.25, 1.0]])?;
    let ng = derived::group_index(2.0, n, dn)?;
    let gvd = derived::group_velocity_dispersion(2.0, d2n)?;
    let d = derived::dispersion_parameter(2.0, d2n)?;
    let abbe = derived::abbe_number(1.5_f64, 1.6, 1.4)?;
    println!("ng={ng}, beta2={gvd}, D={d}, V={abbe}");
    Ok(())
}
```

## Inputs and units

### Convert optical constants

| Input | Unit | Valid range |
|---|---|---|
| `eps.re`; `eps.im`, `n`, `k` | 1 | Finite; imaginary part, n and k >= 0 |
| `lambda`; `lambda_um`; `energy_ev` | Coefficient wavelength unit; um; eV | Finite, > 0 |

`nk_from_permittivity` returns the root with nonnegative n and k. The sign convention is exp(-i omega t). Absorption is 4 pi k / lambda; use um for an answer in um⁻¹.

### Compute group index, GVD, dispersion and Abbe number

| Input | Unit | Valid range |
|---|---|---|
| `lambda`; `dn_dlambda`; `d2n_dlambda2` | um; um⁻¹; um⁻² | Finite, lambda > 0 |
| `n`, `n_d`, `n_f`, `n_c` | 1 | Finite, > 0 |

Use derivatives of the same model at the same wavelength. The Abbe number is (n_d - 1)/(n_f - n_c); the caller chooses the d, F and C line wavelengths. Definitions follow the textbook forms cited with G. P. Agrawal.

## Handle errors and pitfalls

### Convert optical constants

`InvalidInput` names the first invalid argument (`eps` for either component). Negative loss is rejected. `NoValue` means a nonfinite result. Propagate with `?`; avoid mixing wavelength units. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

### Compute group index, GVD, dispersion and Abbe number

`InvalidInput` names the first invalid argument. `NoValue` means equal F and C indices or a nonfinite result. Propagate with `?`. Derivatives in other wavelength units give wrong dispersion units. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

### Convert optical constants

No aggregate validation report exists yet. See [the spec](../../spec/optical.yaml) and [Rust validation tests](../../tests/optical.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

### Compute group index, GVD, dispersion and Abbe number

No aggregate validation report exists yet. See [the spec](../../spec/derived.yaml) and [Rust validation tests](../../tests/derived.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
