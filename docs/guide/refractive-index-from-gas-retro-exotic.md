# Compute refractive index with gas, Lorentz-Lorenz and exotic forms

Compute dimensionless gas refractive index (formula 6), the Lorentz-Lorenz form (formula 8, retro) and the exotic form (formula 9), with wavelengths in micrometres (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, forms::{exotic, gas, retro}};
fn main() -> Result<(), Error> {
    let n = gas(2.0_f64, 0.0, &[[0.25, 1.0]])?; // lambda in um.
    let nr = retro(2.0, &[0.0; 4])?;
    let ne = exotic(2.0, &[4.0, 0.0, 0.0, 0.0, 0.0, 1.0])?;
    assert!(n > 1.0);
    println!("Gas n={n}, retro n={nr}, exotic n={ne}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `lambda` | um | Finite, > 0 | `InvalidInput` |
| Gas `a`, rows `[b,c]` | 1, [um⁻², um⁻²] | All finite | `InvalidInput` |
| Retro `[C1,...,C4]` | 1, 1, um², um⁻² | All finite | `InvalidInput` |
| Exotic `[C1,...,C6]` | 1, um², um², um, um, um² | All finite | `InvalidInput` |

Gas fits `n = 1 + a + sum b/(c-lambda^-2)`. Retro uses `r = C1 + C2 lambda²/(lambda²-C3) + C4 lambda²`, then `n² = (1+2r)/(1-r)`.
Exotic uses `n² = C1 + C2/(lambda²-C3) + C4 (lambda-C5)/((lambda-C5)²+C6)`.
Use consistent coefficient units and the fitted interval; no material interval is enforced. Gas is not a full humidity, temperature or pressure model.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument (`terms` or `c` for arrays). `NoValue` means a zero denominator, nonpositive/nonfinite `n` or `n²`, or retro's `r >= 1`.
Retro and exotic check denominators even with zero numerator coefficients. Avoid poles.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/forms.yaml) and [oracle/property tests](../../tests/forms.rs). Citation status remains `read: none`.

## Related

Compare [sellmeier functions](refractive-index-from-sellmeier.md); [all models](../../README.md#what-you-can-compute).
