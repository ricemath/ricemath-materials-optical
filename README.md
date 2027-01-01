# ricemath-materials-optical

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

The crate uses the Sellmeier, Cauchy, Conrady, Herzberger, Drude, Lorentz and Brendel-Bormann models.
It also uses formulas 1 to 9 of the refractiveindex.info database.

- `no_std`: the `std` feature is on by default, and you can turn it off. Then the crate needs no operating system.
- No allocation: the library allocates no heap memory.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64`: each calculation accepts the two types through the sealed `Float` trait.
- Same bits on every platform: all float math goes through `libm`. The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`, the shared number crate, for the measured-value and fraction types.
- 13 built-in material records. The loader reads other refractiveindex.info YAML data.

The [bibliography](docs/pages/bibliography.md) names the source of each function.

## Install

Run this command in your project:

```sh
cargo add ricemath-materials-optical
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-materials-optical = "0.1"
```

For `no_std`, add `default-features = false` to the dependency.

See the [worked examples](docs/pages/examples.md) for Rust and Python calculations.

For Perl, install the CPAN distribution with `cpanm Math::RiceMath::MaterialsOptical`. See [docs/perl.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md).

- Supported Rust: version 1.85 or newer, edition 2024.
- Supported platforms: all platforms that Rust supports. The library also builds for `no_std` targets such as `thumbv7em-none-eabihf`, and for `wasm32-unknown-unknown`.

Import the functions that you need:

```rust,ignore
use ricemath_materials_optical::{
    Error, find, refractive_index, sellmeier,
};
```

## Quick start

### A program that gives a result

This program reads a built-in material and prints its refractive index at 0.55 micrometres (um).

```rust
use ricemath_materials_optical::{Error, find, refractive_index};
fn main() -> Result<(), Error> {
    let glass = find("fused_silica").expect("built-in record");
    let n = refractive_index(glass, 0.55_f64)?;
    println!("fused_silica at 0.55 um: n = {n:.6}");
    Ok(())
}
```

The program prints:

```text
fused_silica at 0.55 um: n = 1.459911
```

### A program that shows an error

A wavelength must be above 0. This program gives a bad wavelength and prints the error.

```rust
use ricemath_materials_optical::sellmeier;
fn main() {
    match sellmeier(-1.0_f64, 0.0, &[[0.7, 0.07]]) {
        Ok(n) => println!("n = {n}"),
        Err(error) => println!("error: {error}"),
    }
}
```

The program prints:

```text
error: invalid input lambda: must be finite and greater than 0
```

## Functions

The library has 34 functions at the crate root. This table is the index: each name links to its section.
Each function accepts `f32` and `f64`. Each section shows the call with a type `T`, which is `f32` or `f64`.
The wavelength unit is micrometres (um) for the refractiveindex.info coefficients.
`material` and `find` give an `Option<&Material>`. Scalar calculations give a `Result<value, Error>`. The batch functions and selector have the return types shown below.

| Function | What it gives |
|---|---|
| [`absorption_coefficient_batch`](#absorption_coefficient_batch) | Computes the absorption for each pair of extinction coefficient and wavelength. |
| [`photon_energy_ev_batch`](#photon_energy_ev_batch) | Converts each vacuum wavelength in micrometres to photon energy in eV. |
| [`batch_kernel`](#batch_kernel) | Tells you which implementation runs the batch functions. |
| [`sellmeier`](#sellmeier) | Refractive index from the Sellmeier formula 1 |
| [`sellmeier2`](#sellmeier2) | Refractive index from the Sellmeier formula 2 |
| [`sellmeier_derivatives`](#sellmeier_derivatives) | Index and two derivatives from the Sellmeier formula 1 |
| [`polynomial`](#polynomial) | Refractive index from the polynomial formula 3 |
| [`formula4`](#formula4) | Refractive index from the general formula 4 |
| [`cauchy`](#cauchy) | Refractive index from the Cauchy formula 5 |
| [`conrady`](#conrady) | Refractive index from the Conrady formula |
| [`herzberger`](#herzberger) | Refractive index from the Herzberger formula 7 |
| [`gas`](#gas) | Refractive index of a gas, formula 6 |
| [`retro`](#retro) | Refractive index from formula 8 (Lorentz-Lorenz form) |
| [`exotic`](#exotic) | Refractive index from formula 9 |
| [`evaluate`](#evaluate) | Refractive index from a formula number from 1 to 9 |
| [`material`](#material) | A built-in material record by place in the list |
| [`find`](#find) | A built-in material record by name |
| [`refractive_index`](#refractive_index) | Refractive index of a built-in material |
| [`interpolate_nk`](#interpolate_nk) | `n` and `k` from a table of measured values |
| [`parse_formula`](#parse_formula) | Formula entry from refractiveindex.info text |
| [`parse_tabulated`](#parse_tabulated) | Table rows from refractiveindex.info text |
| [`drude`](#drude) | Permittivity from the Drude model |
| [`lorentz`](#lorentz) | Permittivity from the Lorentz model |
| [`drude_lorentz`](#drude_lorentz) | Permittivity from the Drude-Lorentz model |
| [`brendel_bormann`](#brendel_bormann) | Permittivity from the Brendel-Bormann model |
| [`nk_from_permittivity`](#nk_from_permittivity) | `n` and `k` from a permittivity |
| [`permittivity_from_nk`](#permittivity_from_nk) | Permittivity from `n` and `k` |
| [`absorption_coefficient`](#absorption_coefficient) | Absorption per unit of length from `k` |
| [`photon_energy_ev`](#photon_energy_ev) | Photon energy in eV from a wavelength |
| [`wavelength_um`](#wavelength_um) | Wavelength in um from a photon energy |
| [`group_index`](#group_index) | Group index of a pulse |
| [`group_velocity_dispersion`](#group_velocity_dispersion) | Pulse spreading in ps²/km |
| [`dispersion_parameter`](#dispersion_parameter) | Pulse spreading in ps/(nm km) |
| [`abbe_number`](#abbe_number) | Abbe number of a glass |

`Complex`, `Error` and the sealed `Float` trait are also at the crate root. `VERSION` is a constant.
`FormulaEntry`, `Material` and `MATERIALS` are also at the crate root.

Each example below is the body of a function that returns `Result<(), Error>`.
The numbers in the examples are test numbers, not a material fit, except where the example reads a built-in record.
The printed result of each example is real: the tests of this crate run each example and compare the output.

These guides give a longer path for each task. Each guide has a runnable example, the input units and ranges, the errors and the validation limits.

- [Calculate the refractive index and its wavelength derivatives with Sellmeier formulas 1 and 2](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/refractive-index-from-sellmeier.md).
- [Calculate the refractive index with the Cauchy, Conrady and Herzberger models](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/refractive-index-from-cauchy-conrady-herzberger.md).
- [Calculate the refractive index with polynomial formula 3 and general formula 4](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/refractive-index-from-polynomial-and-formula-4.md).
- [Calculate the gas refractive index, the Lorentz-Lorenz form and the exotic form (formulas 6, 8 and 9)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/refractive-index-from-gas-retro-exotic.md).
- [Calculate the complex relative permittivity with the Drude, Lorentz and Rakic Drude-Lorentz models](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/permittivity-from-drude-lorentz.md).
- [Calculate the complex relative permittivity with Gaussian broadening (Brendel-Bormann)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/permittivity-from-brendel-bormann.md).

### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:**

```rust,ignore
pub fn sellmeier<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant offset. Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: `b`: none, `c`: um. List of `[b, c]` pairs: strength and resonance wavelength. Limits: `b` finite; `c` finite and not negative; an empty list is allowed.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` names the argument (`lambda`, `a` or `terms`) when a value is not finite, when the wavelength is not above 0, or when a `c` is negative. Correct the value. `Error::NoValue` means the wavelength is at a resonance (a pole of the model), or `n²` is not above 0. This can happen when all inputs obey their rules. Choose another wavelength or other numbers.

- **Example:**

```rust
use ricemath_materials_optical::sellmeier;
// Test numbers, not a material fit.
let n = sellmeier(0.55_f64, 0.0, &[[0.7, 0.07], [0.4, 0.1]])?;
println!("n = {n:.6}");
```

```text
n = 1.457807
```

- **Method:** Sellmeier formula 1: `n² = 1 + a + sum of b * lambda² / (lambda² - c²)`.

### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:**

```rust,ignore
pub fn sellmeier2<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant offset. Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: `b`: none, `c`: um². List of `[b, c]` pairs. Limits: Both numbers finite; a negative `c` is allowed.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when a term has a zero denominator or `n²` is not above 0. Choose another wavelength or other numbers.

- **Example:**

```rust
use ricemath_materials_optical::sellmeier2;
let n = sellmeier2(0.55_f64, 0.0, &[[0.7, 0.005]])?;
println!("n = {n:.6}");
```

```text
n = 1.308344
```

- **Method:** Sellmeier formula 2: `n² = 1 + a + sum of b * lambda² / (lambda² - c)`.

### `sellmeier_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:**

```rust,ignore
pub fn sellmeier_derivatives<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<[T; 3], Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant offset. Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: `b`: none, `c`: um. List of `[b, c]` pairs. Limits: `b` finite; `c` finite and not negative.

- **Result:** Three numbers `[n, dn, d2n]`: the index (no unit), its first derivative (um⁻¹) and its second derivative (um⁻²). The `n` matches `sellmeier` bit for bit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, a coefficient is not finite, or a `c` is negative. Correct the value. `Error::NoValue` when the wavelength is at a pole, `n²` is not above 0, or a derivative is not finite. Choose another wavelength.

- **Example:**

```rust
use ricemath_materials_optical::sellmeier_derivatives;
let [n, dn, d2n] =
    sellmeier_derivatives(0.55_f64, 0.0, &[[0.7, 0.07]])?;
println!("n = {n:.6}, dn = {dn:.6}, d2n = {d2n:.6}");
```

```text
n = 1.308253, dn = -0.016282, d2n = 0.090556
```

- **Method:** It differentiates the Sellmeier formula 1 sum term by term.

### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:**

```rust,ignore
pub fn polynomial<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant offset (the first term of `n²`). Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: coefficient: um⁻ᵖ, power: none. List of `[coefficient, power]` pairs. Limits: Both numbers finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when the sum is not above 0. Choose other numbers.

- **Example:**

```rust
use ricemath_materials_optical::polynomial;
let n = polynomial(0.55_f64, 2.0, &[[0.1, 2.0], [0.01, -2.0]])?;
println!("n = {n:.6}");
```

```text
n = 1.436422
```

- **Method:** Formula 3: `n²` is `a` plus the sum of `coefficient * lambda^power`. The result is the square root.

### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:**

```rust,ignore
pub fn formula4<T: Float>(lambda: T, c: &[T; 17]) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `c`: type `&[T; 17]`; unit: The units make `n²` dimensionless. The 17 coefficients `C1` to `C17` of the formula. Limits: All finite; `C4` and `C8` not negative.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient breaks its rule. Correct the value. `Error::NoValue` when a term is at a pole, or the sum is not above 0. Choose another wavelength.

- **Example:**

```rust
use ricemath_materials_optical::formula4;
let c = [
    2.0, 0.5, 2.0, 0.1, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0,
];
let n = formula4(0.55_f64, &c)?;
println!("n = {n:.6}");
```

```text
n = 1.657382
```

- **Method:** Formula 4: two rational terms and a power series give `n²`. The result is the square root.

### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:**

```rust,ignore
pub fn cauchy<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. The constant term. Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: coefficient: um⁻ᵖ, power: none. List of `[coefficient, power]` pairs. Limits: Both numbers finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when the index is not finite or not above 0. Choose other numbers.

- **Example:**

```rust
use ricemath_materials_optical::cauchy;
let n = cauchy(0.55_f64, 1.5, &[[0.004, -2.0]])?;
println!("n = {n:.6}");
```

```text
n = 1.513223
```

- **Method:** Formula 5: `n = a + sum of coefficient * lambda^power`.

### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:**

```rust,ignore
pub fn conrady<T: Float>(
    lambda: T,
    a: T,
    b: T,
    c: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant term. Limits: Finite.
  - `b`: type `T`; unit: um. Coefficient of the `1 / lambda` term. Limits: Finite.
  - `c`: type `T`; unit: um³·⁵. Coefficient of the `1 / lambda^3.5` term. Limits: Finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a number is not finite. Correct the value. `Error::NoValue` when the index is not finite or not above 0. Choose other numbers.

- **Example:**

```rust
use ricemath_materials_optical::conrady;
let n = conrady(0.55_f64, 1.5, 0.004, 0.0001)?;
println!("n = {n:.6}");
```

```text
n = 1.508083
```

- **Method:** The Conrady formula: `n = a + b / lambda + c / lambda^3.5`.

### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:**

```rust,ignore
pub fn herzberger<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light (the formula has a fixed constant of 0.028 um²). Limits: Finite, above 0.
  - `c`: type `&[T; 6]`; unit: The units follow the formula. The 6 coefficients. Limits: All finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when a denominator is 0, or the index is not finite or not above 0. Choose another wavelength.

- **Example:**

```rust
use ricemath_materials_optical::herzberger;
let n = herzberger(0.55_f64, &[1.5, 0.004, 0.0001, 0.0, 0.0, 0.0])?;
println!("n = {n:.6}");
```

```text
n = 1.515899
```

- **Method:** Formula 7: two rational terms and three power terms.

### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:**

```rust,ignore
pub fn gas<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `a`: type `T`; unit: none. Constant offset. Limits: Finite.
  - `terms`: type `&[[T; 2]]`; unit: `b`: none, `c`: um⁻². List of `[b, c]` pairs: strength and resonance. Limits: Both numbers finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when a denominator is 0, or the index is not finite or not above 0. Choose another wavelength.

- **Example:**

```rust
use ricemath_materials_optical::gas;
let n = gas(0.55_f64, 0.0, &[[0.0006, 100.0]])?;
println!("n = {n:.8}");
```

```text
n = 1.00000621
```

- **Method:** Formula 6: `n = 1 + a + sum of b / (c - 1 / lambda²)`.

### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:**

```rust,ignore
pub fn retro<T: Float>(lambda: T, c: &[T; 4]) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `c`: type `&[T; 4]`; unit: The units make the Lorentz-Lorenz ratio dimensionless. The 4 coefficients. Limits: All finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when a denominator is 0, the right-hand side is 1 or more, or the result is not finite or not above 0. Choose other numbers.

- **Example:**

```rust
use ricemath_materials_optical::retro;
let n = retro(0.55_f64, &[0.2, 0.1, 0.01, 0.0])?;
println!("n = {n:.6}");
```

```text
n = 1.518798
```

- **Method:** Formula 8: it solves the Lorentz-Lorenz form `(n² - 1) / (n² + 2) = ...` for the index.

### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:**

```rust,ignore
pub fn exotic<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.
  - `c`: type `&[T; 6]`; unit: The units make `n²` dimensionless. The 6 coefficients. Limits: All finite.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or not above 0, or a coefficient is not finite. Correct the value. `Error::NoValue` when a denominator is 0, or the result is not finite or not above 0. Choose other numbers.

- **Example:**

```rust
use ricemath_materials_optical::exotic;
let n = exotic(0.55_f64, &[2.0, 0.1, 0.01, 0.1, 0.3, 0.1])?;
println!("n = {n:.6}");
```

```text
n = 1.579787
```

- **Method:** Formula 9: a constant, a resonance term and a ratio term give `n²`. The result is the square root.

### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:**

```rust,ignore
pub fn evaluate<T: Float>(
    formula: u8,
    coefficients: &[T],
    lambda: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `formula`: type `u8`; unit: none. The formula number. Limits: 1 to 9.
  - `coefficients`: type `&[T]`; unit: The units follow the formula. The list `C1`, `C2` and so on. Limits: At most 17 numbers; a missing number counts as 0.
  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the formula number is not 1 to 9, or there are more than 17 coefficients. Correct the argument. The chosen formula can also give its own errors: see the section of that formula.

- **Example:**

```rust
use ricemath_materials_optical::evaluate;
let n = evaluate(1, &[0.0, 0.7, 0.07, 0.4, 0.1], 0.55_f64)?;
println!("n = {n:.6}");
```

```text
n = 1.457807
```

- **Method:** It sends the numbers to the function for that formula.

### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:**

```rust,ignore
pub fn material(index: usize) -> Option<&'static Material>
```

- **Inputs:**

  - `index`: type `usize`; unit: none. Place in the list, from 0. Limits: 0 to 12.

- **Result:** `Option<&'static Material>`. The record, or `None` when the place does not exist. A `Material` has these fields:
  - `name`: `&'static str`, the name of the record, for example `fused_silica`.
  - `formula`: `u8`, the formula number from 1 to 9.
  - `coefficients`: `&'static [f64]`, the published coefficients.
  - `range_um`: `[f64; 2]`, the first and last wavelength of the valid range, in um.
  - `references`: `&'static str`, the reference text of the record.

  `MATERIALS` is the list of all 13 records.

- **Errors:** None. It never fails. It gives `None` for an index of 13 or more.

- **Example:**

```rust
use ricemath_materials_optical::material;
let record = material(0).expect("record 0");
println!("{} uses formula {}", record.name, record.formula);
```

```text
fused_silica uses formula 1
```

- **Method:** It reads one place in the table of records. It does no float arithmetic.

### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:**

```rust,ignore
pub fn find(name: &str) -> Option<&'static Material>
```

- **Inputs:**

  - `name`: type `&str`; unit: none. The exact name of the record. Limits: Capital letters and spaces count.

- **Result:** `Option<&'static Material>`. The record, or `None` when the name is not in the table. The fields of `Material` are in the section of [`material`](#material).

- **Errors:** None. It never fails. It gives `None` for an unknown name.

- **Example:**

```rust
use ricemath_materials_optical::find;
let record = find("silicon").expect("built-in record");
println!(
    "{} works from {} um to {} um",
    record.name, record.range_um[0], record.range_um[1]
);
```

```text
silicon works from 1.36 um to 11 um
```

- **Method:** It compares the name with the name of each record. It does no float arithmetic.

### `refractive_index`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:**

```rust,ignore
pub fn refractive_index<T: Float>(
    material: &Material,
    lambda_um: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `material`: type `&Material`; unit: none. A record from `find` or `material`, or a record that you build. Limits: Any record.
  - `lambda_um`: type `T`; unit: um. Wavelength of the light. Limits: Finite, inside the inclusive `range_um` of the record.

- **Result:** `T`, the refractive index `n`. It has no unit.

- **Errors:** `Error::InvalidInput` when the wavelength is not finite or is outside the range of the record. Choose a wavelength inside `range_um`. The formula of the record can also fail: see its section.

- **Example:**

```rust
use ricemath_materials_optical::{find, refractive_index};
let glass = find("fused_silica").expect("built-in record");
let n = refractive_index(glass, 0.55_f64)?;
println!("n = {n:.6}");
```

```text
n = 1.459911
```

- **Method:** It checks the range and then runs the formula of the record.

### `interpolate_nk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:**

```rust,ignore
pub fn interpolate_nk<T: Float>(
    lambda: T,
    table: &[[T; 3]],
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. Wavelength of the light. Limits: Finite, above 0, inside the range of the table.
  - `table`: type `&[[T; 3]]`; unit: wavelength: um, `n` and `k`: none. Rows of `[wavelength, n, k]`. Limits: At least 2 rows; wavelength above 0 and rising; `n` and `k` finite and not negative.

- **Result:** `Complex<T>`. The real part `re` is `n`. The imaginary part `im` is `k`. `Complex` has two public fields, `re` and `im`.

- **Errors:** `Error::InvalidInput` when the wavelength is outside the table, a row breaks its rule, the table has fewer than 2 rows, or the wavelengths do not rise. Correct the table or the wavelength.

- **Example:**

```rust
use ricemath_materials_optical::interpolate_nk;
let table = [[1.0_f64, 1.50, 0.0], [2.0, 1.40, 0.1]];
let nk = interpolate_nk(1.5, &table)?;
println!("n = {:.6}, k = {:.6}", nk.re, nk.im);
```

```text
n = 1.450000, k = 0.050000
```

- **Method:** Linear interpolation: it draws a straight line between the two rows that surround the wavelength.

### `parse_formula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:**

```rust,ignore
pub fn parse_formula<T: Float>(
    text: &str,
) -> Result<FormulaEntry<'_, T>, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit: none. The file text in the YAML layout of the database. Limits: A formula entry with a type from 1 to 9, a rising wavelength range, and 1 to 17 numbers.

- **Result:** `FormulaEntry<'_, T>`, with these fields:
  - `formula`: `u8`, the formula number.
  - `range_um`: `[T; 2]`, the wavelength range in um.
  - `coefficients`: `[T; 17]`, the coefficients. Unused places are 0.
  - `count`: `usize`, how many coefficients the text has.
  - `references`: `&str`, the reference text of the file.

- **Errors:** `Error::InvalidInput` with the name `text` when the text is not in the expected form, a field is missing, or a number is not finite. Correct the text.

- **Example:**

```rust
use ricemath_materials_optical::parse_formula;
let text = concat!(
    "DATA:\n- type: formula 1\n",
    "  wavelength_range: 0.2 2.0\n",
    "  coefficients: 0 0.7 0.07\n",
);
let entry = parse_formula::<f64>(text)?;
println!(
    "formula {}, {} coefficients, range {:?}",
    entry.formula, entry.count, entry.range_um
);
```

```text
formula 1, 3 coefficients, range [0.2, 2.0]
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database. It allocates nothing.

### `parse_tabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:**

```rust,ignore
pub fn parse_tabulated<T: Float>(
    text: &str,
    out: &mut [[T; 3]],
) -> Result<usize, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit: none. The file text with rows of three numbers. Limits: The YAML layout of the database.
  - `out`: type `&mut [[T; 3]]`; unit: none. The space for the rows that you give. Limits: Large enough for all rows.

- **Result:** `usize`, the number of rows that it wrote into `out`.

- **Errors:** `Error::InvalidInput` when the text is not in the expected form, rows are missing, the wavelengths do not rise, or `out` is too small. Correct the text or give a larger `out`.

- **Example:**

```rust
use ricemath_materials_optical::parse_tabulated;
let text = concat!(
    "DATA:\n- type: tabulated nk\n",
    "  data: |\n",
    "    1 1.5 0\n",
    "    2 1.4 0.1\n",
);
let mut rows = [[0.0_f64; 3]; 4];
let count = parse_tabulated(text, &mut rows)?;
println!("{count} rows, first row {:?}", rows[0]);
```

```text
2 rows, first row [1.0, 1.5, 0.0]
```

- **Method:** It reads the rows in order and writes them into the space that you give.

### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:**

```rust,ignore
pub fn drude<T: Float>(
    omega: T,
    eps_inf: T,
    omega_p: T,
    gamma: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `omega`: type `T`; unit: One frequency unit (for example eV). The frequency of the light. Limits: Finite, above 0.
  - `eps_inf`: type `T`; unit: none. The permittivity at very high frequency. Limits: Finite.
  - `omega_p`: type `T`; unit: The same frequency unit. The plasma frequency. Limits: Finite, not negative.
  - `gamma`: type `T`; unit: The same frequency unit. The damping. Limits: Finite, not negative.

- **Result:** `Complex<T>`, the complex relative permittivity. The real part `re` and the imaginary part `im` have no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when a result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::drude;
let eps = drude(2.0_f64, 1.0, 9.0, 0.07)?;
println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
```

```text
re = -19.225224, im = 0.707883
```

- **Method:** The Drude free-electron model: it subtracts the free-electron term from the high-frequency value.

### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:**

```rust,ignore
pub fn lorentz<T: Float>(
    omega: T,
    eps_inf: T,
    oscillators: &[[T; 3]],
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `omega`: type `T`; unit: One frequency unit. The frequency of the light. Limits: Finite, above 0.
  - `eps_inf`: type `T`; unit: none. The permittivity at very high frequency. Limits: Finite.
  - `oscillators`: type `&[[T; 3]]`; unit: strength: none; the others: the frequency unit. Rows of `[strength, resonance frequency, damping]`. Limits: Strength finite; the other two finite and not negative.

- **Result:** `Complex<T>`, the complex relative permittivity. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the frequency is at an undamped resonance, or a result is not finite. Choose another frequency or add damping.

- **Example:**

```rust
use ricemath_materials_optical::lorentz;
let eps = lorentz(2.0_f64, 1.0, &[[1.0, 3.0, 0.1]])?;
println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
```

```text
re = 1.199681, im = 0.007987
```

- **Method:** The Lorentz model: it adds one resonance term for each row to the high-frequency value.

### `drude_lorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:**

```rust,ignore
pub fn drude_lorentz<T: Float>(
    omega: T,
    omega_p: T,
    f0: T,
    gamma0: T,
    oscillators: &[[T; 3]],
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `omega`: type `T`; unit: One frequency unit. The frequency of the light. Limits: Finite, above 0.
  - `omega_p`: type `T`; unit: The same frequency unit. The plasma frequency. Limits: Finite, not negative.
  - `f0`: type `T`; unit: none. The strength of the free-electron term. Limits: Finite, not negative.
  - `gamma0`: type `T`; unit: The same frequency unit. The damping of that term. Limits: Finite, not negative.
  - `oscillators`: type `&[[T; 3]]`; unit: strength: none; the others: the frequency unit. Rows of `[strength, resonance frequency, damping]`. Limits: Strength finite; the other two finite and not negative.

- **Result:** `Complex<T>`, the complex relative permittivity. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the frequency is at an undamped resonance, or a result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::drude_lorentz;
let eps = drude_lorentz(2.0_f64, 9.0, 0.8, 0.07, &[[0.5, 3.0, 0.1]])?;
println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
```

```text
re = -7.093119, im = 0.889789
```

- **Method:** The model of Rakic and others: a free-electron term plus one bound term for each row.

### `brendel_bormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:**

```rust,ignore
pub fn brendel_bormann<T: Float>(
    omega: T,
    omega_p: T,
    f0: T,
    gamma0: T,
    oscillators: &[[T; 4]],
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `omega`: type `T`; unit: One frequency unit. The frequency of the light. Limits: Finite, above 0.
  - `omega_p`: type `T`; unit: The same frequency unit. The plasma frequency. Limits: Finite, not negative.
  - `f0`: type `T`; unit: none. The strength of the free-electron term. Limits: Finite, not negative.
  - `gamma0`: type `T`; unit: The same frequency unit. The damping of that term. Limits: Finite, not negative.
  - `oscillators`: type `&[[T; 4]]`; unit: strength: none; the others: the frequency unit. Rows of `[strength, resonance frequency, damping, width]`. Limits: Strength finite; resonance and damping not negative; width above 0.

- **Result:** `Complex<T>`, the complex relative permittivity. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when a part of the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::brendel_bormann;
let eps =
    brendel_bormann(2.0_f64, 9.0, 0.8, 0.07, &[[0.5, 3.0, 0.1, 0.5]])?;
println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
```

```text
re = -4.847745, im = 4.288536
```

- **Method:** The Brendel-Bormann model: it averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

### `nk_from_permittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:**

```rust,ignore
pub fn nk_from_permittivity<T: Float>(
    eps: Complex<T>,
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `eps`: type `Complex<T>`; unit: none. The complex relative permittivity. Limits: Real part finite; imaginary part finite and not negative.

- **Result:** `Complex<T>`. The real part is `n`. The imaginary part is `k`. Both have no unit.

- **Errors:** `Error::InvalidInput` when a part of the input breaks its rule. Correct the value. `Error::NoValue` when a part of the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::{Complex, nk_from_permittivity};
let nk = nk_from_permittivity(Complex::new(2.25_f64, 0.1))?;
println!("n = {:.6}, k = {:.6}", nk.re, nk.im);
```

```text
n = 1.500370, k = 0.033325
```

- **Method:** It takes the principal complex square root of the permittivity.

### `permittivity_from_nk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:**

```rust,ignore
pub fn permittivity_from_nk<T: Float>(
    n: T,
    k: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:**

  - `n`: type `T`; unit: none. The refractive index. Limits: Finite, not negative.
  - `k`: type `T`; unit: none. The extinction coefficient. Limits: Finite, not negative.

- **Result:** `Complex<T>`, the complex relative permittivity. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when a part of the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::permittivity_from_nk;
let eps = permittivity_from_nk(1.5_f64, 0.01)?;
println!("re = {:.6}, im = {:.6}", eps.re, eps.im);
```

```text
re = 2.249900, im = 0.030000
```

- **Method:** It squares the complex index `n + i k`.

### `absorption_coefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:**

```rust,ignore
pub fn absorption_coefficient<T: Float>(
    k: T,
    lambda: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `k`: type `T`; unit: none. The extinction coefficient. Limits: Finite, not negative.
  - `lambda`: type `T`; unit: Any unit of length. The wavelength. Limits: Finite, above 0.

- **Result:** `T`, the absorption coefficient. Its unit is the inverse of the unit of `lambda`.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::absorption_coefficient;
let alpha = absorption_coefficient(0.01_f64, 0.55)?;
println!("alpha = {alpha:.6} per um");
```

```text
alpha = 0.228479 per um
```

- **Method:** `4 * pi * k / lambda`.

### `photon_energy_ev`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:**

```rust,ignore
pub fn photon_energy_ev<T: Float>(lambda_um: T) -> Result<T, Error>
```

- **Inputs:**

  - `lambda_um`: type `T`; unit: um. The vacuum wavelength. Limits: Finite, above 0.

- **Result:** `T`, the energy in eV.

- **Errors:** `Error::InvalidInput` when the wavelength breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::photon_energy_ev;
let energy = photon_energy_ev(0.55_f64)?;
println!("{energy:.6} eV");
```

```text
2.254258 eV
```

- **Method:** It divides a constant (from the SI defining constants) by the wavelength.

### `wavelength_um`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:**

```rust,ignore
pub fn wavelength_um<T: Float>(energy_ev: T) -> Result<T, Error>
```

- **Inputs:**

  - `energy_ev`: type `T`; unit: eV. The photon energy. Limits: Finite, above 0.

- **Result:** `T`, the vacuum wavelength in um.

- **Errors:** `Error::InvalidInput` when the energy breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::wavelength_um;
let lambda = wavelength_um(2.25_f64)?;
println!("{lambda:.6} um");
```

```text
0.551041 um
```

- **Method:** It divides a constant by the energy.

### `group_index`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:**

```rust,ignore
pub fn group_index<T: Float>(
    lambda: T,
    n: T,
    dn_dlambda: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: Any unit of length. The wavelength. Limits: Finite, above 0.
  - `n`: type `T`; unit: none. The refractive index. Limits: Finite, above 0.
  - `dn_dlambda`: type `T`; unit: The inverse of the unit of `lambda`. The rate of change of `n` with the wavelength. Limits: Finite.

- **Result:** `T`, the group index. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::group_index;
let ng = group_index(0.55_f64, 1.46, -0.03)?;
println!("group index = {ng:.6}");
```

```text
group index = 1.476500
```

- **Method:** `n - lambda * dn/dlambda`.

### `group_velocity_dispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:**

```rust,ignore
pub fn group_velocity_dispersion<T: Float>(
    lambda: T,
    d2n_dlambda2: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. The wavelength. Limits: Finite, above 0.
  - `d2n_dlambda2`: type `T`; unit: um⁻². The second rate of change of `n` with the wavelength. Limits: Finite.

- **Result:** `T`, the group velocity dispersion in ps²/km.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::group_velocity_dispersion;
let gvd = group_velocity_dispersion(0.55_f64, 0.12)?;
println!("{gvd:.4} ps^2/km");
```

```text
35.3548 ps^2/km
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### `dispersion_parameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:**

```rust,ignore
pub fn dispersion_parameter<T: Float>(
    lambda: T,
    d2n_dlambda2: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `lambda`: type `T`; unit: um. The wavelength. Limits: Finite, above 0.
  - `d2n_dlambda2`: type `T`; unit: um⁻². The second rate of change of `n` with the wavelength. Limits: Finite.

- **Result:** `T`, the dispersion parameter in ps/(nm km).

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when the result is not finite.

- **Example:**

```rust
use ricemath_materials_optical::dispersion_parameter;
let d = dispersion_parameter(1.55_f64, 0.002)?;
println!("{d:.4} ps/(nm km)");
```

```text
-10.3405 ps/(nm km)
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### `abbe_number`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:**

```rust,ignore
pub fn abbe_number<T: Float>(n_d: T, n_f: T, n_c: T) -> Result<T, Error>
```

- **Inputs:**

  - `n_d`: type `T`; unit: none. The index at the yellow d line. Limits: Finite, above 0.
  - `n_f`: type `T`; unit: none. The index at the blue F line. Limits: Finite, above 0.
  - `n_c`: type `T`; unit: none. The index at the red C line. Limits: Finite, above 0.

- **Result:** `T`, the Abbe number. It has no unit.

- **Errors:** `Error::InvalidInput` when an input breaks its rule. Correct the value. `Error::NoValue` when `n_f` equals `n_c`, or the result is not finite. Give two different indices.

- **Example:**

```rust
use ricemath_materials_optical::abbe_number;
let v = abbe_number(1.5168_f64, 1.5224, 1.5143)?;
println!("Abbe number = {v:.2}");
```

```text
Abbe number = 63.80
```

- **Method:** `(n_d - 1) / (n_f - n_c)`.

### More functions in modules

The API has 34 root re-exports and 15 supplementary module functions.
The supplementary functions have no root re-export. Prefix each path with `ricemath_materials_optical::`.
Wavelengths must be finite and above 0. Poles, index squares that are not above 0, and results that are not finite give `NoValue`.
The derivative functions return `[n, dn/dlambda, d²n/dlambda²]` in the units none, U⁻¹ and U⁻², where U is the wavelength unit of the coefficients.

| Access path | What it does, units and rules | Specification |
|---|---|---|
| `cauchy::cauchy_derivatives` | Derivatives of `cauchy`; terms are `[coefficient U⁻ᵖ, power]` | [Cauchy derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_derivatives.yaml) |
| `cauchy::conrady_derivatives` | Derivatives of `conrady`; `b` in U, `c` in U³⋅⁵ | [Conrady derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_derivatives.yaml) |
| `cauchy::herzberger_derivatives` | Derivatives of `herzberger`; the wavelength is in um | [Herzberger derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_derivatives.yaml) |
| `polynomial::polynomial_derivatives` | Derivatives of `polynomial` | [Polynomial derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/polynomial_derivatives.yaml) |
| `polynomial::formula4_derivatives` | Derivatives of `formula4`; `C4` and `C8` not negative | [Formula 4 derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/polynomial_derivatives.yaml) |
| `forms::gas_derivatives` | Derivatives of `gas`; rows `[b U⁻², c U⁻²]` | [Gas derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/forms_derivatives.yaml) |
| `forms::retro_derivatives` | Derivatives of `retro` | [Retro derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/forms_derivatives.yaml) |
| `forms::exotic_derivatives` | Derivatives of `exotic` | [Exotic derivatives](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/forms_derivatives.yaml) |
| `oscillator::tauc_lorentz` | Complex permittivity of the Tauc-Lorentz model; energy, `a`, `e0`, `c`, `eg` in one energy unit; `c < 2 e0` | [Tauc-Lorentz](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/tauc_lorentz.yaml) |
| `optical::extinction_coefficient` | `k` from `alpha` (U⁻¹, not negative) and `lambda` (U, above 0) | [Optical units](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_units.yaml) |
| `optical::wavenumber_per_cm` | cm⁻¹ from a vacuum wavelength in um | [Optical units](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_units.yaml) |
| `optical::wavelength_from_wavenumber_um` | um from cm⁻¹ | [Optical units](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_units.yaml) |
| `optical::frequency_thz` | THz from a vacuum wavelength in um | [Optical units](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_units.yaml) |
| `optical::wavelength_from_frequency_um` | um from THz | [Optical units](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_units.yaml) |
| `tabulated::kk_eps1` | Real permittivity from a table of `[energy, loss]` rows (Kramers-Kronig); at least 2 rows; rising positive energies; loss not negative | [Kramers-Kronig table](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/kk_table.yaml) |

### Uncertain forms

Each `_u` function takes one measured number (value, standard deviation) for each real input and gives the result with its standard deviation. Each `_propagate` function takes arrays and an optional correlation matrix and also gives the gradient.

| Access path | What it does | Specification |
|---|---|---|
| `cauchy::cauchy_u` | Independent measured inputs; units follow `cauchy` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/cauchy.md) |
| `cauchy::herzberger_u` | Independent measured inputs; units follow `herzberger` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/cauchy.md) |
| `forms::gas_u` | Independent measured inputs; units follow `gas` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/forms.md) |
| `forms::retro_u` | Independent measured inputs; units follow `retro` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/forms.md) |
| `forms::exotic_u` | Independent measured inputs; units follow `exotic` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/forms.md) |
| `polynomial::formula4_u` | Independent measured inputs; units follow `formula4` | [Method](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/methods/polynomial.md) |
| `cauchy::conrady_u` | Value with its standard deviation from measured inputs; same value bits as `conrady` | [Uncertain cauchy](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_uncertain.yaml) |
| `cauchy::conrady_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `conrady` | [Uncertain cauchy](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_uncertain.yaml) |
| `cauchy::conrady_derivatives_u` | Value with its standard deviation from measured inputs; same value bits as `conrady_derivatives` | [Uncertain cauchy](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_uncertain.yaml) |
| `cauchy::conrady_derivatives_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `conrady_derivatives` | [Uncertain cauchy](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_uncertain.yaml) |
| `derived::group_index_u` | Value with its standard deviation from measured inputs; same value bits as `group_index` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::group_index_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `group_index` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::group_velocity_dispersion_u` | Value with its standard deviation from measured inputs; same value bits as `group_velocity_dispersion` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::group_velocity_dispersion_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `group_velocity_dispersion` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::dispersion_parameter_u` | Value with its standard deviation from measured inputs; same value bits as `dispersion_parameter` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::dispersion_parameter_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `dispersion_parameter` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::abbe_number_u` | Value with its standard deviation from measured inputs; same value bits as `abbe_number` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `derived::abbe_number_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `abbe_number` | [Uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml) |
| `optical::absorption_coefficient_u` | Value with its standard deviation from measured inputs; same value bits as `absorption_coefficient` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::absorption_coefficient_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `absorption_coefficient` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::extinction_coefficient_u` | Value with its standard deviation from measured inputs; same value bits as `extinction_coefficient` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::extinction_coefficient_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `extinction_coefficient` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::photon_energy_ev_u` | Value with its standard deviation from measured inputs; same value bits as `photon_energy_ev` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::photon_energy_ev_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `photon_energy_ev` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_um_u` | Value with its standard deviation from measured inputs; same value bits as `wavelength_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_um_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `wavelength_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavenumber_per_cm_u` | Value with its standard deviation from measured inputs; same value bits as `wavenumber_per_cm` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavenumber_per_cm_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `wavenumber_per_cm` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_from_wavenumber_um_u` | Value with its standard deviation from measured inputs; same value bits as `wavelength_from_wavenumber_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_from_wavenumber_um_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `wavelength_from_wavenumber_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::frequency_thz_u` | Value with its standard deviation from measured inputs; same value bits as `frequency_thz` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::frequency_thz_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `frequency_thz` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_from_frequency_um_u` | Value with its standard deviation from measured inputs; same value bits as `wavelength_from_frequency_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::wavelength_from_frequency_um_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `wavelength_from_frequency_um` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::nk_from_permittivity_u` | Value with its standard deviation from measured inputs; same value bits as `nk_from_permittivity` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::nk_from_permittivity_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `nk_from_permittivity` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::permittivity_from_nk_u` | Value with its standard deviation from measured inputs; same value bits as `permittivity_from_nk` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `optical::permittivity_from_nk_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `permittivity_from_nk` | [Uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml) |
| `oscillator::drude_u` | Value with its standard deviation from measured inputs; same value bits as `drude` | [Uncertain oscillator](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator_uncertain.yaml) |
| `oscillator::drude_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `drude` | [Uncertain oscillator](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator_uncertain.yaml) |
| `oscillator::tauc_lorentz_u` | Value with its standard deviation from measured inputs; same value bits as `tauc_lorentz` | [Uncertain oscillator](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator_uncertain.yaml) |
| `oscillator::tauc_lorentz_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `tauc_lorentz` | [Uncertain oscillator](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator_uncertain.yaml) |
| `materials::refractive_index_u` | Value with its standard deviation from measured inputs; same value bits as `refractive_index` | [Uncertain materials](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/materials_uncertain.yaml) |
| `materials::refractive_index_propagate` | Value, standard deviation and gradient from arrays and an optional correlation matrix; same value bits as `refractive_index` | [Uncertain materials](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/materials_uncertain.yaml) |

Each specification file gives the formula, the argument order, the input range and the validation of its functions:
[Sellmeier](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/sellmeier.yaml),
[Cauchy family](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy.yaml),
[polynomial models](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/polynomial.yaml),
[formulas 6, 8 and 9](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/forms.yaml),
[uncertain cauchy](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy_uncertain.yaml),
[uncertain derived](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived_uncertain.yaml),
[uncertain optical](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical_uncertain.yaml),
[uncertain oscillator](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator_uncertain.yaml),
[uncertain materials](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/materials_uncertain.yaml),
[oscillators](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator.yaml),
[Brendel-Bormann](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/brendel_bormann.yaml),
[optical conversions](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical.yaml),
[derived quantities](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/derived.yaml),
[tabulated interpolation](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/tabulated.yaml),
[YAML reader](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/loader.yaml),
[formula dispatch](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/formula.yaml),
[material lookup](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/material_table.yaml) and
[material evaluation](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/materials.yaml).

`material(index)` takes a zero-based `usize`. `refractive_index(&Material, lambda_um)` takes a record, including a record that you build.
The index of a record selects the record before the evaluation. The wavelength must be inside the inclusive `range_um` of the record.

The batch functions are in the Rust library only. They accept `f32` or `f64`, allocate nothing, and use stack chunks of at most 64 lanes. Each lane has the same bits or error as its scalar call. See the [batch specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/batch.yaml).

#### The feature `simd`

The feature `simd` is off by default. To turn it on, add it to your dependency:

```toml
ricemath-materials-optical = { version = "0.1", features = ["simd"] }
```

It gives AVX2 kernels on x86-64 and NEON kernels on ARM64 for the two batch functions. The crate then contains `unsafe` code. Without the feature, the crate forbids `unsafe` code. The kernel is chosen at run time. Results do not change: each lane has the same bits as the scalar function. The measured speed is in [docs/benchmarks.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/benchmarks.md).

### `absorption_coefficient_batch`

- **In plain words:** Computes the absorption for each pair of extinction coefficient and wavelength.

- **Call:** `absorption_coefficient_batch(k: &[T], lambda: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`
- **Inputs:** All slices have equal lengths.

  - k: type &[T]; unit: none. Extinction coefficients. Limits: Finite and nonnegative.
  - lambda: type &[T]; unit: Wavelength unit. Wavelengths. Limits: Finite and positive.
  - out: type &mut [Result<T, Error>]; unit: Inverse wavelength unit. Lane results. Limits: Same length as k.

- **Result:** `Ok(())` after all scalar values or errors are stored.
- **Errors:** `BatchError::LengthMismatch` writes nothing; checks `lambda` before `out`. Lane errors are scalar `InvalidInput` or `NoValue`.
- **Example:** k = [0.0] and lambda = [1.0] give [Ok(0.0)].
- **Method:** Calls absorption_coefficient for each lane.

### `photon_energy_ev_batch`

- **In plain words:** Converts each vacuum wavelength in micrometres to photon energy in eV.

- **Call:** `photon_energy_ev_batch(lambda_um: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`
- **Inputs:** All slices have equal lengths.

  - lambda_um: type &[T]; unit: um. Vacuum wavelengths. Limits: Finite and positive.
  - out: type &mut [Result<T, Error>]; unit: eV. Lane results. Limits: Same length as lambda_um.

- **Result:** `Ok(())` after all scalar values or errors are stored.
- **Errors:** `BatchError::LengthMismatch` writes nothing. Lane errors are scalar `InvalidInput` or `NoValue`.
- **Example:** [1.0, -1.0] gives one value and one InvalidInput error.
- **Method:** Calls photon_energy_ev for each lane.

### `batch_kernel`

- **In plain words:** Tells you which implementation runs the batch functions.

- **Call:** `batch_kernel() -> &'static str`
- **Inputs:** None.

  - none: type none; unit: none. No inputs. Limits: none.

- **Result:** The string `"scalar"`. With the feature `simd` it can also be `"avx2"` or `"neon"`.
- **Errors:** None.
- **Example:** batch_kernel() returns scalar.
- **Method:** Returns a constant string.

## Errors

The crate uses the non-exhaustive `Error` enum. It has two variants:

- `Error::InvalidInput { name, reason }`: an argument is not valid. `name` is the argument name as in the signature. `reason` says what is wrong.
- `Error::NoValue { reason }`: the arguments are valid, but the model has no finite value there.

`Error` implements `Display`. For example, `invalid input lambda: must be finite and greater than 0`.

Rules for the checks:

- The functions check the arguments in signature order.
- `lambda` must be finite and greater than 0. A coefficient must be finite.
- Sellmeier formula 1 and its derivatives need a finite, not negative `c`. Formula 2 accepts any finite `c`.
- A bad row in a list names the list, for example `terms`. An empty list of terms is allowed.
- `NoValue` means one of these: a term is at a resonance, `n²` is not above 0, or a result is not finite.
  This error can occur when all inputs obey their rules. The model gives no real index inside a band where `n² <= 0`.

For the C interface, the status is a number. `InvalidInput` has kind 1. A known argument position gives `kind + 256 * (position + 1)`.
The position is the zero-based C signature position, and it includes pointer lengths.
Thus the first argument gives 257, and the second gives 513. An error with no argument gives its kind alone.
Decode the kind with `status & 255`. When the high part is not zero, decode the position with `(status / 256) - 1`.
`NoValue` has kind and status 2. See [the C API guide](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md).

## Numbers with an uncertainty

This section is for readers who measured an input. Without it, nothing changes: the calls above keep the same arguments, types, errors and result bits.
To add an uncertainty, give one measured number (a value and its standard deviation) for each input, in the same order. Add `_u` to the name.

```rust
use ricemath_materials_optical::{optical, uncertain::Measured};
let plain = optical::photon_energy_ev(0.55_f64).expect("valid");
let lambda = Measured::new(0.55_f64, 0.001).expect("valid std_dev");
let r = optical::photon_energy_ev_u(lambda).expect("valid");
println!("{plain:.6}");
println!("{:.6} {:.6}", r.value, r.std_dev);
```

The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`).


```text
2.254258
2.254258 0.004099
```

The value of the measured call has the same bits as the plain call. Read [Numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, correlated inputs and the limits of the method.

## Number types

Choose the type with a suffix, such as `2.0_f32` or `2.0_f64`. All numbers in one call use that type through the `Float` trait.

Each numeric function `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers or exact ratios. A ratio result is exact for forms marked `exact` in `docs/number-forms.tsv`; other ratio forms round each ratio input once to `f64` and follow the plain function. An integer that `f64` cannot hold is an error. For example, `photon_energy_ev(0.55_f64)` gives about `2.254258`, `photon_energy_ev_f32(0.55_f32)` gives about `2.254258`, `optical::photon_energy_ev_u(Measured::new(0.55_f64, 0.001).unwrap())` gives `2.254258` with uncertainty `0.004099`, and `wavenumber_per_cm_ratio(2_i32)` gives the exact result `5000`. The complete list is in `docs/number-forms.tsv`.

- An input that overflows to infinity in `f32` is invalid. A result that is not finite is `NoValue`.
- Keep the wavelengths in the unit of the coefficient fit. The unit of the database is um.
- The algorithms calculate in the caller type `T` (`f32` or `f64`). This applies to the models, derivatives, optical conversions, dispersion, interpolation, Kramers-Kronig and formula dispatch. It also applies to the `Complex` operations and to the Brendel-Bormann calculation. The constants are converted to `T` before use.
- `parse_formula` and `parse_tabulated` parse number text into `T`. They do not evaluate a material model.

The policy for published `f64` material coefficients is: evaluate in `f64` and round once at the return boundary for an `f32` caller.
The current `refractive_index` converts published f64 coefficients to T before evaluation. Thus it does not obey that policy.
[The verification report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/sverif/report.md) and [the regression test](https://github.com/ricemath/ricemath-materials-optical/blob/main/tests/sverif.rs) record this known discrepancy.
A change to the documents does not correct it.

## Accuracy

We compared each function with a reference that uses 200 bits of precision (the Python package mpmath). The test inputs are fixed sets of values.
The rule is `|y - o| <= k * (eps * scale + tiny)`. Here `y` is the result of this crate, `o` is the reference value, `eps` is the rounding step of the type, and `k` is a bound for each row.
The table gives the largest measured error of each function in units of `eps * scale + tiny`, before the multiplication by `k`.
The largest error is 4.258 (`brendel_bormann`, `f64`). A dash means that the type has no separate row.
These are scaled errors, not relative errors. They give no guarantee outside the tested inputs.
Agreement with the reference checks the code against the formulas. It does not show the experimental accuracy of a material fit.
[The validation report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json) records the row counts and the worst error for each function that has reference rows, for each type. A test checks that every documented function is in the report or has a written reason to be left out.

| Function | Largest error `f64` | Largest error `f32` |
|---|---|---|
| `sellmeier` | 0.7206 | 0.8165 |
| `sellmeier2` | 0.8036 | 0.3684 |
| `sellmeier_derivatives` | 1.210 | 1.113 |
| `cauchy` | 0.6638 | 0.5227 |
| `conrady` | 0.6642 | 0.2600 |
| `herzberger` | 0.7228 | 0.6610 |
| `polynomial` | 0.6694 | 0.4081 |
| `formula4` | 0.6313 | 0.4575 |
| `gas` | 0.1359 | 0.4195 |
| `retro` | 0.3587 | 0.2922 |
| `exotic` | 0.6633 | 0.6032 |
| `drude` | 0.6504 | 0.4566 |
| `lorentz` | 0.5752 | 0.9437 |
| `drude_lorentz` | 0.8830 | 1.118 |
| `brendel_bormann` | 4.258 | 2.439 |
| `nk_from_permittivity` | 0.5000 | 0.2358 |
| `permittivity_from_nk` | 0 | 0.1371 |
| `absorption_coefficient` | 0.9900 | 0.5547 |
| `photon_energy_ev` | 0.6452 | 0.3133 |
| `wavelength_um` | 0.6452 | 0.3133 |
| `group_index` | 0 | 0.2312 |
| `group_velocity_dispersion` | 0.8824 | 0.4404 |
| `dispersion_parameter` | 0 | 0.5497 |
| `abbe_number` | 0 | 0.001060 |
| `interpolate_nk` | 0 | 0.1090 |
| `evaluate` | 0.6638 | 0.4959 |
| `refractive_index` | 0.8219 | 0.8931 |
| `cauchy_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `conrady_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `herzberger_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `gas_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `retro_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `exotic_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `polynomial_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `formula4_derivatives` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `extinction_coefficient` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `wavenumber_per_cm` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `wavelength_from_wavenumber_um` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `frequency_thz` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `wavelength_from_frequency_um` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `tauc_lorentz` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `kk_eps1` | see `docs/validation-report.json` | see `docs/validation-report.json` |
| `parse_formula`, `parse_tabulated`, `material`, `find` | exact match | exact match |

## Sources

Most formulas are the published dispersion formulas of the refractiveindex.info database (formulas 1 to 9, CC0 1.0). The code is written new from the mathematics. It ports no code from another library.

- Sellmeier: the dispersion formula of W. Sellmeier, and the database formulas 1 and 2. See the [Sellmeier specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/sellmeier.yaml).
- Cauchy, Conrady and Herzberger: the textbook forms. See the [Cauchy specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/cauchy.yaml).
- Drude-Lorentz: the form of Rakic, Djurisic, Elazar and Majewski. See the [oscillator specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/oscillator.yaml).
- Brendel-Bormann: the Gaussian-broadened model of Brendel and Bormann. See the [Brendel-Bormann specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/brendel_bormann.yaml).
- The 13 built-in records: the refractiveindex.info database and the papers of Malitson; Malitson and Dodge; Dodge; Connolly and others; Salzberg and Villa; Peter; Zelmon and others; Ciddor; Peck and Reeder.
- Unit conversions: the SI defining constants. See the [optical specification](https://github.com/ricemath/ricemath-materials-optical/blob/main/spec/optical.yaml).

The specifications record `read: none` and `locator: missing` for their citations. Nobody has checked the source text yet.
The coefficients and references of the built-in records are not yet compared with the source files.
This page does not say that a source was read when the table says `none`.
[PROVENANCE.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/PROVENANCE.md) has the details: each source, its licence, and the table with the Read column.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- This page now has a plain-language section for the library and for each function.

### 0.1.1 (2026-12-08)

- Patch release of the crate on crates.io. It has the same version number as the Python package.

### 0.1.0 (2026-12-08)

- First release of the crate on crates.io.
- 31 public functions for the dispersion formulas 1 to 9 of refractiveindex.info, the Conrady, Drude, Lorentz, Drude-Lorentz and Brendel-Bormann models, the conversions between optical numbers, the derived dispersion numbers, table interpolation, YAML reading and material lookup.
- 13 built-in material records.
- The functions work with `f32` and `f64`. They work in `no_std` mode without allocation. `libm` is the only dependency.
- The functions, types and material records are all at the crate root.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
