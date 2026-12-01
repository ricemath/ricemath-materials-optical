# Compute refractive index and derivatives with Sellmeier

Compute dimensionless refractive index and wavelength derivatives with W. Sellmeier’s dispersion formulas 1 and 2, using wavelengths in micrometres (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives, sellmeier2};
fn main() -> Result<(), Error> {
    let terms = [[1.25, 1.0]]; // Strength (dimensionless), resonance (um).
    let n = sellmeier(2.0_f64, 0.0, &terms)?;
    let derivatives = sellmeier_derivatives(2.0, 0.0, &terms)?;
    let n2 = sellmeier2(2.0, 0.0, &[[1.25, 1.0]])?; // Resonance squared (um^2).
    assert_eq!(n.to_bits(), derivatives[0].to_bits());
    println!("n={n}, formula 2 n={n2}, [n, dn/um, d2n/um^2]={derivatives:?}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `lambda` | um | Finite, > 0 | `InvalidInput` |
| `a`, row strength `b` | 1 | Finite | `InvalidInput` |
| Row resonance `c`, formula 1 and derivatives | um | Finite, >= 0 | `InvalidInput` |
| Row resonance `c`, formula 2 | um² | Finite | `InvalidInput` |

Rows are `[b,c]`; empty slices are allowed. Derivatives return `[n, dn/dlambda, d²n/dlambda²]` in 1, um⁻¹, um⁻².
Use the coefficient wavelength unit and fitted interval; no material interval is enforced.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument (`terms` for rows). `NoValue` means a pole, nonpositive/nonfinite `n²`, or nonfinite derivatives.
Keep away from resonances and absorption bands. Formula 2 takes squared resonances, not formula 1 wavelengths.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/sellmeier.yaml) and [oracle/property tests](../../tests/sellmeier.rs). Citation status remains `read: none`.

## Related

Compare [cauchy functions](refractive-index-from-cauchy-conrady-herzberger.md); [all models](../../README.md#what-you-can-compute).
