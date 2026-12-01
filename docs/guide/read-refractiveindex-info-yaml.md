# Read refractiveindex.info YAML formulas and tables

Read refractiveindex.info YAML formula coefficients and tabulated n or nk optical constants with wavelengths in micrometres (um), using a caller-owned output buffer.

## Run the example

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index), save as `src/main.rs`, and run `cargo run --offline`. Example numbers are test inputs.

```rust
use ricemath_materials_optical::{Error, loader};
fn main() -> Result<(), Error> {
    let text =
        "DATA:\n  - type: formula 1\n    wavelength_range: 1 3\n    coefficients: 0 1.25 1\n";
    let entry = loader::parse_formula::<f64>(text)?;
    let table_text = "DATA:\n  - type: tabulated n\n    data: |\n      1 1.5\n      3 2.5\n";
    let mut out = [[0.0_f64; 3]; 2];
    let count = loader::parse_tabulated(table_text, &mut out)?;
    println!("Formula={}, table={:?}", entry.formula, &out[..count]);
    Ok(())
}
```

## Inputs and units

| Input | Unit | Valid range |
|---|---|---|
| `text` | UTF-8 text; wavelength in um | Supported YAML subset in the module doc |
| `out` | `[lambda_um,n,k]` rows | Enough rows for the complete table |

The reader takes the first matching entry, not every entry. Formulas require numbers 1–9, 1–17 finite coefficients and a positive increasing range. Tables require increasing wavelengths and at least one row; tabulated n sets k to zero. Interpolation needs two rows.

## Handle errors and pitfalls

`InvalidInput` names `text` for malformed or unsupported data, then `out` for a short buffer. Validation precedes writes. This is not a general YAML parser. Block REFERENCES gives an empty reference; inline references borrow the input. Load files yourself; no manufacturer data is embedded. Both f32 and f64 work; numbers must remain finite in the selected type. See the module grammar for supported syntax.

## Check accuracy

No aggregate validation report exists yet. See [the spec](../../spec/loader.yaml) and [Rust validation tests](../../tests/loader.rs) for route coverage. Route X checks float-type agreement, not an independent YAML implementation. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
