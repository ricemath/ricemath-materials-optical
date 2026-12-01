# Compute refractive index with polynomial formula 3 and formula 4

Compute dimensionless refractive index from a polynomial in wavelength (formula 3) or the general refractiveindex.info formula 4, using wavelengths in micrometres (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, polynomial::{formula4, polynomial}};
fn main() -> Result<(), Error> {
    let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]])?; // lambda in um.
    let mut c = [0.0; 17];
    c[0] = 1.0;
    c[9] = 2.0; // C10 in um^-2.
    c[10] = 2.0; // C11, dimensionless exponent.
    let n4 = formula4(2.0, &c)?;
    assert_eq!(n.to_bits(), n4.to_bits());
    println!("Polynomial n={n}, formula 4 n={n4}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `lambda` | um | Finite, > 0 | `InvalidInput` |
| Polynomial `a`, rows `[c,p]` | 1, [um⁻ᵖ, 1] | All finite | `InvalidInput` |
| Formula 4 `[C1,...,C17]` | See below | All finite; C4,C8 >= 0 | `InvalidInput` |

Formula 3 fits `n² = a + sum c lambda^p`. Formula 4 sums C1, rational terms `(k,e,r,f)` from C2–C5 and C6–C9, and power pairs C10–C17.
Rational terms are `k lambda^e/(lambda²-r^f)`: `r^f` uses um² and `k` uses um²⁻ᵉ. Power terms use `k` in um⁻ᵉ; exponents and C1 are dimensionless.
Use the fit's wavelength unit and interval; no material interval is enforced.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument, including inactive coefficients. `NoValue` means an active rational pole or nonpositive/nonfinite `n²`.
Zero coefficients skip their terms, including unused formula 4 poles. Both models return the positive square root.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/polynomial.yaml) and [oracle/property tests](../../tests/polynomial.rs). Citation status remains `read: none`.

## Related

Compare [forms functions](refractive-index-from-gas-retro-exotic.md); [all models](../../README.md#what-you-can-compute).
