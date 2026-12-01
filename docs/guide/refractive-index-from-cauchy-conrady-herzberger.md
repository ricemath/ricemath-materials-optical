# Compute refractive index with Cauchy, Conrady and Herzberger

Compute dimensionless refractive index with Cauchy (formula 5), A. E. Conrady and Herzberger (formula 7) dispersion models, using wavelengths in micrometres (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, cauchy::{cauchy, conrady, herzberger}};
fn main() -> Result<(), Error> {
    let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]])?; // lambda in um.
    let nc = conrady(2.0, 1.5, 0.25, 0.0)?;
    let nh = herzberger(2.0, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0])?;
    assert!(n > 1.5 && nc > 1.5);
    println!("Cauchy n={n}, Conrady n={nc}, Herzberger n={nh}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `lambda` | um | Finite, > 0 | `InvalidInput` |
| Cauchy `a`, rows `[c,p]` | 1, [um⁻ᵖ, 1] | All finite | `InvalidInput` |
| Conrady `a,b,c` | 1, um, um³⋅⁵ | All finite | `InvalidInput` |
| Herzberger `[C1,...,C6]` | 1, um², um⁴, um⁻², um⁻⁴, um⁻⁶ | All finite | `InvalidInput` |

Cauchy fits `n = a + sum c lambda^p`; Conrady fits `n = a + b/lambda + c/lambda^3.5`.
Herzberger uses `L = 1/(lambda² - 0.028)` in um. Cauchy and Conrady allow other consistent units; no fitted interval is enforced.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument (`terms` or `c` for arrays). `NoValue` means nonpositive/nonfinite `n`, or a Herzberger pole.
Avoid `lambda² = 0.028 um²`. These models fit `n`; polynomial formula 3 fits `n²`. Do not exchange coefficients.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/cauchy.yaml) and [oracle/property tests](../../tests/cauchy.rs). Citation status remains `read: none`.

## Related

Compare [polynomial functions](refractive-index-from-polynomial-and-formula-4.md); [all models](../../README.md#what-you-can-compute).
