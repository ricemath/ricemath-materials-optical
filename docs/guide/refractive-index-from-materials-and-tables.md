# Compute refractive index from built-in materials and tables

Compute dimensionless refractive index n from a built-in material at a wavelength in micrometres (um), or linearly interpolate n and extinction coefficient k from a wavelength table.

## Run the examples

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index). Save each example separately as `src/main.rs` and run `cargo run --offline`. Example numbers are test inputs.

### Look up a built-in material

```rust
use ricemath_materials_optical::{Error, materials};
fn main() -> Result<(), Error> {
    let record = materials::find("fused_silica").expect("built-in record");
    let n = materials::refractive_index(record, 1.0_f64)?;
    assert!(materials::material(0).is_some());
    assert!(materials::find("unknown").is_none());
    println!("{}: n={n}, range={:?}", record.name, record.range_um);
    Ok(())
}
```

### Interpolate tabulated optical constants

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

### Look up a built-in material

| Input | Unit | Valid range |
|---|---|---|
| `name`; `index` | Exact record name; array index | Case and spaces count; valid index into MATERIALS |
| `material`; `lambda_um` | Record; um | Finite wavelength inside inclusive range_um |

The 13 records include Malitson fused silica, crystal axes, silicon, diamond, YAG, and Ciddor and Peck–Reeder air. Use MATERIALS for exact names, references and ranges. No temperature, pressure or humidity correction is applied.

### Interpolate tabulated optical constants

| Input | Unit | Valid range |
|---|---|---|
| `lambda` | Same unit as table wavelengths | Finite, > 0, within table endpoints |
| `table`: `[lambda,n,k]` rows | Wavelength unit, 1, 1 | At least 2 rows; positive finite increasing wavelengths; finite n,k >= 0 |

The endpoints are included. Exact nodes return their stored n and k. Use micrometres for refractiveindex.info tables; the algorithm does not infer units or extrapolate.

## Handle errors and pitfalls

### Look up a built-in material

`find` and `material` return `None` for absent records. `refractive_index` returns `InvalidInput` for an out-of-range wavelength, or the model’s error. Propagate with `?`. Coefficients were recalled from sources and await the pre-publication provenance check; fixture agreement does not verify experimental accuracy. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

### Interpolate tabulated optical constants

`InvalidInput` names `lambda` or `table`. Duplicate or unordered wavelengths are invalid. `NoValue` means a nonfinite interpolation result. Propagate with `?`; interpolation does not model a resonance between nodes. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

### Look up a built-in material

No aggregate validation report exists yet. See [the spec](../../spec/materials.yaml) and [Rust validation tests](../../tests/materials.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

### Interpolate tabulated optical constants

No aggregate validation report exists yet. See [the spec](../../spec/tabulated.yaml) and [Rust validation tests](../../tests/tabulated.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
