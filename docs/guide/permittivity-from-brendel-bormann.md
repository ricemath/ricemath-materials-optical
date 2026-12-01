# Compute complex relative permittivity with Brendel-Bormann

Compute dimensionless complex relative permittivity (dielectric function) with the Brendel-Bormann model of Gaussian-broadened Lorentz resonances, using frequencies in rad/s or energy equivalents in eV.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, brendel_bormann::brendel_bormann};
fn main() -> Result<(), Error> {
    let rows = [[0.5, 2.0, 0.25, 0.1]]; // [strength, resonance, damping, width].
    let eps = brendel_bormann(1.0_f64, 2.0, 0.5, 0.1, &rows)?; // Energies in eV.
    assert!(eps.re.is_finite() && eps.im > 0.0);
    println!("Brendel-Bormann eps={eps:?}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `omega` | eV or rad/s | Finite, > 0 | `InvalidInput` |
| `omega_p`, `gamma0`, row resonance `w`, damping `g` | eV or rad/s | Finite, >= 0 | `InvalidInput` |
| `f0`; row strength `f` | 1 | Finite; f0 >= 0, f either sign | `InvalidInput` |
| Row Gaussian width `s` | eV or rad/s | Finite, > 0 | `InvalidInput` |

Rows are `[f,w,g,s]`. Use one frequency unit throughout, including energy equivalents; no universal upper bound is enforced.
Output is `eps1 + i eps2`; nonnegative strengths and damping use the passive sign convention. The spec's sweep of 0.3 to 6 is not a material validity interval.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument (`oscillators` for rows). `NoValue` means a nonfinite result component.
Zero Gaussian width is invalid even for zero strength. Use Lorentz for unbroadened resonances; do not mix eV and rad/s.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

The spec gives a norm-wise fixture bound with `k = 2^20` for `f64`, `2^8` for `f32`. No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/brendel_bormann.yaml) and [oracle/property tests](../../tests/brendel_bormann.rs). Citation status remains `read: none`.

## Related

Compare [oscillator functions](permittivity-from-drude-lorentz.md); [all models](../../README.md#what-you-can-compute).
