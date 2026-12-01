# Compute group index, GVD, dispersion and Abbe number

Compute group index, group velocity dispersion (GVD, beta2 in ps²/km), dispersion parameter D in ps/(nm km), and dimensionless Abbe number from refractive indices and wavelength derivatives.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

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

| Input | Unit | Valid range |
|---|---|---|
| `lambda`; `dn_dlambda`; `d2n_dlambda2` | um; um⁻¹; um⁻² | Finite, lambda > 0 |
| `n`, `n_d`, `n_f`, `n_c` | 1 | Finite, > 0 |

Use derivatives of the same model at the same wavelength. The Abbe number is (n_d - 1)/(n_f - n_c); the caller chooses the d, F and C line wavelengths. Definitions follow the textbook forms cited with G. P. Agrawal.

## Handle errors and pitfalls

`InvalidInput` names the first invalid argument. `NoValue` means equal F and C indices or a nonfinite result. Propagate with `?`. Derivatives in other wavelength units give wrong dispersion units. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/derived.yaml) and [Rust validation tests](../../tests/derived.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
