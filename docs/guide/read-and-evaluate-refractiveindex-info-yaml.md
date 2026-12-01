# Read and evaluate refractiveindex.info YAML

Read refractiveindex.info YAML coefficients or tabulated optical constants, and evaluate refractive index by formula number (1–9) with wavelengths in micrometres (um).

## Run the examples

Use the [local dependency setup](../../README.md#install-and-compute-a-refractive-index). Save each example separately as `src/main.rs` and run `cargo run --offline`. Example numbers are test inputs.

### Read YAML formulas and tables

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

### Evaluate a formula by number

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

### Read YAML formulas and tables

| Input | Unit | Valid range |
|---|---|---|
| `text` | UTF-8 text; wavelength in um | Supported YAML subset in the module doc |
| `out` | `[lambda_um,n,k]` rows | Enough rows for the complete table |

The reader takes the first matching entry, not every entry. Formulas require numbers 1–9, 1–17 finite coefficients and a positive increasing range. Tables require increasing wavelengths and at least one row; tabulated n sets k to zero. Interpolation needs two rows.

### Evaluate a formula by number

| Input | Unit | Valid range |
|---|---|---|
| `formula`; `coefficients` | Number; fitted coefficient units | 1–9; at most 17 finite values |
| `lambda` | Coefficient wavelength unit (usually um) | Finite, > 0 |

Missing coefficients are padded with zeros. Zero-strength pairs are skipped; formula 4 skips zero-coefficient terms. Model-specific rules still apply. Parsed range limits are not enforced by evaluate; check them before calling.

## Handle errors and pitfalls

### Read YAML formulas and tables

`InvalidInput` names `text` for malformed or unsupported data, then `out` for a short buffer. Validation precedes writes. This is not a general YAML parser. Block REFERENCES gives an empty reference; inline references borrow the input. Load files yourself; no manufacturer data is embedded. Both f32 and f64 work; numbers must remain finite in the selected type. See the module grammar for supported syntax.

### Evaluate a formula by number

`InvalidInput` reports an invalid formula, coefficient list, wavelength or model argument. `NoValue` propagates a pole, nonpositive n² or nonfinite result. Use `?`. Formula 2 resonances are squared wavelengths; formula 7 uses um. Both f32 and f64 work; nonfinite inputs are invalid and nonfinite results give `NoValue`.

## Check accuracy

### Read YAML formulas and tables

No aggregate validation report exists yet. See [the spec](../../spec/loader.yaml) and [Rust validation tests](../../tests/loader.rs) for route coverage. Route X checks float-type agreement, not an independent YAML implementation. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

### Evaluate a formula by number

No aggregate validation report exists yet. See [the spec](../../spec/formula.yaml) and [Rust validation tests](../../tests/formula.rs) for route coverage. [Fixture bounds](../../PLAN.md#sources-and-validation-routes) check the formulas, not experimental fit accuracy. Citation text remains unread (`read: none`).

## Related

Find alternatives in the [guide index](index.md#which-function-do-i-need).
