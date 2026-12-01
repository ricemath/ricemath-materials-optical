# Look up a built-in material and compute refractive index

Look up built-in material coefficients and compute dimensionless refractive index at a wavelength in micrometres (um), within the record’s fitted interval.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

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

## Inputs and units

| Input | Unit | Valid range |
|---|---|---|
| `name`; `index` | Exact record name; array index | Case and spaces count; valid index into MATERIALS |
| `material`; `lambda_um` | Record; um | Finite wavelength inside inclusive range_um |

The 13 records include Malitson fused silica, crystal axes, silicon, diamond, YAG, and Ciddor and Peck–Reeder air. Use MATERIALS for exact names, references and ranges. No temperature, pressure or humidity correction is applied.

## Handle errors and pitfalls

`find` and `material` return `None` for absent records. `refractive_index` returns `InvalidInput` for an out-of-range wavelength, or the model’s error. Propagate with `?`. Coefficients were recalled from sources and await the pre-publication provenance check; fixture agreement does not verify experimental accuracy. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/materials.yaml) and [Rust validation tests](../../tests/materials.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
