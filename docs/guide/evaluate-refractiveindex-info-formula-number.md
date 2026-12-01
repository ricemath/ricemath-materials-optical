# Evaluate a refractiveindex.info formula by number

Evaluate dimensionless refractive index from a refractiveindex.info formula number (1–9), coefficient list C1 through C17, and wavelength in micrometres (um).

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

```rust
use ricemath_materials_optical::{Error, formula, sellmeier};
fn main() -> Result<(), Error> {
    let n = formula::evaluate(1, &[0.0_f64, 1.25, 1.0], 2.0)?;
    let direct = sellmeier(2.0_f64, 0.0, &[[1.25, 1.0]])?;
    assert_eq!(n.to_bits(), direct.to_bits());
    println!("Formula 1 n={n}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range |
|---|---|---|
| `formula`; `coefficients` | Number; fitted coefficient units | 1–9; at most 17 finite values |
| `lambda` | Coefficient wavelength unit (usually um) | Finite, > 0 |

Missing coefficients are padded with zeros. Zero-strength pairs are skipped; formula 4 skips zero-coefficient terms. Model-specific rules still apply. Parsed range limits are not enforced by evaluate; check them before calling.

## Handle errors and pitfalls

`InvalidInput` reports an invalid formula, coefficient list, wavelength or model argument. `NoValue` propagates a pole, nonpositive n² or nonfinite result. Use `?`. Formula 2 resonances are squared wavelengths; formula 7 uses um. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/formula.yaml) and [Rust validation tests](../../tests/formula.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
