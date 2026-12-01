# Interpolate tabulated refractive index and extinction coefficient

Interpolate dimensionless refractive index n and extinction coefficient k linearly in wavelength from a table of optical constants.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

```rust
use ricemath_materials_optical::{Error, tabulated};
fn main() -> Result<(), Error> {
    let table = [[1.0_f64, 1.5, 0.0], [3.0, 2.5, 0.2]];
    let nk = tabulated::interpolate_nk(2.0, &table)?;
    assert!((nk.re - 2.0).abs() < 1e-12);
    println!("Interpolated n+ik={nk:?}");
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range |
|---|---|---|
| `lambda` | Same unit as table wavelengths | Finite, > 0, within table endpoints |
| `table`: `[lambda,n,k]` rows | Wavelength unit, 1, 1 | At least 2 rows; positive finite increasing wavelengths; finite n,k >= 0 |

The endpoints are included. Exact nodes return their stored n and k. Use micrometres for refractiveindex.info tables; the algorithm does not infer units or extrapolate.

## Handle errors and pitfalls

`InvalidInput` names `lambda` or `table`. Duplicate or unordered wavelengths are invalid. `NoValue` means a nonfinite interpolation result. Propagate with `?`; interpolation does not model a resonance between nodes. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/tabulated.yaml) and [Rust validation tests](../../tests/tabulated.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
