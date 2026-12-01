# Compute complex relative permittivity with Drude and Lorentz models

Compute dimensionless complex relative permittivity (dielectric function) with P. Drude, H. A. Lorentz and Rakic Drude-Lorentz models, using frequencies in rad/s or energy equivalents in eV.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, then run `cargo run --offline`. These are test coefficients.

```rust
use ricemath_materials_optical::{Error, oscillator::{drude, drude_lorentz, lorentz}};
fn main() -> Result<(), Error> {
    let eps = drude(1.0_f64, 1.0, 2.0, 1.0)?; // Energy parameters in eV.
    let el = lorentz(1.0, 1.0, &[[1.0, 2.0, 0.25]])?;
    let edl = drude_lorentz(1.0, 2.0, 1.0, 1.0, &[])?;
    assert_eq!(eps.re.to_bits(), edl.re.to_bits());
    println!("Drude eps={eps:?}, Lorentz eps={el:?}, Drude-Lorentz eps={edl:?}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `omega` | eV or rad/s | Finite, > 0 | `InvalidInput` |
| `eps_inf`; strengths `A` (Lorentz), `f` (Rakic) | 1; eV² or (rad/s)², 1 | Finite, either sign | `InvalidInput` |
| `omega_p`, `gamma`/`gamma0`, row resonance `w`, damping `g` | eV or rad/s | Finite, >= 0 | `InvalidInput` |
| `f0` | 1 | Finite, >= 0 | `InvalidInput` |

Rows are `[A,w,g]` for Lorentz and `[f,w,g]` for Rakic Drude-Lorentz. Use one frequency unit throughout, including energy equivalents.
No upper bound or fitted interval is enforced. Output is `eps1 + i eps2`, not `n + i k`; nonnegative strengths and damping give passive `eps2 >= 0`.

## Handle errors and pitfalls

`InvalidInput` names the first bad argument (`oscillators` for rows). `NoValue` means a nonfinite component or undamped oscillator pole.
Even zero-strength Lorentz rows fail at undamped poles. Do not mix eV and rad/s in one call.
Propagate errors with `?`, as above, or match non-exhaustive `Error` with a fallback arm.
Both float types work; inputs overflowing `f32` give `InvalidInput`, nonfinite results give `NoValue`. Use `f64` when `f32` cannot resolve nearby inputs.

## Check accuracy

No `docs/validation-report.json` exists yet, so measured accuracy is unavailable. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) use `|y-o| <= k (eps scale + tiny)` with row-specific scales; they do not establish experimental fit accuracy.
See the [spec](../../spec/oscillator.yaml) and [oracle/property tests](../../tests/oscillator.rs). Citation status remains `read: none`.

## Related

Compare [brendel_bormann functions](permittivity-from-brendel-bormann.md); [all models](../../README.md#what-you-can-compute).
