# ricemath-materials-optical, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)



This page is for a person who types formulas in Excel cells. Each function has its own section below.

## Install

There are two ways to get the functions into Excel. Both give the same names, `MATOPTICAL.<ID>`.

- **Office add-in** (Office.js custom functions). It works in Excel on the web, on Mac and on Windows. It needs a small web server on your computer. The files are in this repository, in the folder `excel/`. Choose this one when you do not use Windows desktop Excel, or when you can run a local server.
- **XLL add-in.** It works only in 64-bit Excel for Windows. It is one file. It needs no web server. It is faster on large sheets. It is not signed, so Windows can show a warning. Choose this one for Windows desktop Excel. The steps are in the [XLL page](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel-xll.md).

Load only one of them in one Excel session.

Neither add-in is in a package registry or in an add-in store. You build them from a checkout of the repository.

Supported:

- Office add-in: a build with Node 22 or later and the Rust target `wasm32-unknown-unknown`. A copy of Excel that supports custom functions and a shared runtime. A trusted HTTPS certificate for `localhost:3000`.
- XLL add-in: 64-bit Excel for Windows. No 32-bit build, no Mac build, no web build.

Steps for the Office add-in, from the root of the checkout:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

1. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Use a certificate that your Excel trusts.
2. In Excel choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/manifest.xml`. The menu name can differ in your copy of Excel.
3. Type `=MATOPTICAL.PHOTON_ENERGY_EV(0.5)` in a cell.

There is no import line. All names start with `MATOPTICAL.`. Type `=MATOPTICAL.` in a cell, and Excel shows the list.

The separators in a formula depend on the language of your workbook. This page uses commas between arguments and `{1,2;3,4}` for an array constant: a comma starts a new cell in a row, and a semicolon starts a new row.

## Quick start

Type this formula in cell A1. The cell shows the energy of a photon of 0.5 micrometres, in electron volts.

```text
=MATOPTICAL.PHOTON_ENERGY_EV(0.5) | 2.47968396866
```

Type this formula in cell A2. A wavelength of 0 is not allowed, so the cell shows an error. The text in the brackets is the hover message of the cell. The page shows the cell value with 12 significant digits. Excel can show fewer digits, depending on the format of the cell.

```text
=MATOPTICAL.PHOTON_ENERGY_EV(0) | #NUM! (lambda_um: must be finite and greater than 0)
```

A second error, from a range with too few cells:

```text
=MATOPTICAL.HERZBERGER(2,{1}) | #VALUE! (too few arguments)
```

## Functions

Enter `=MATOPTICAL.<ID>(...)` in a cell. The order of the arguments is the order in each table. Each number must be finite. "Positive" means greater than 0. "Nonnegative" means 0 or greater. The wavelength unit must match the unit of the coefficients. The built-in materials use micrometres (um). All frequencies in one call use one unit. A refractive index has no unit. The coefficients are your own values. The library has no other material data than its 13 built-in records.

For a range argument, give a range of cells or an array constant. A row of terms or oscillators stays a row. A fixed list of coefficients is read row by row. A result with several numbers spills over several cells in one row, so leave the cells next to the formula free. A derivative row is `[n, dn, d2n]`: the index, its first and its second derivative, in units of 1, 1/um and 1/um squared. A complex permittivity is `[re, im]`. An index pair is `[n, k]`. They have no unit.

| Excel name | What it does |
| --- | --- |
| [`MATOPTICAL.BRENDEL_BORMANN`](#brendel_bormann) | Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. |
| [`MATOPTICAL.CAUCHY`](#cauchy) | Tells you the refractive index from a Cauchy power series. |
| [`MATOPTICAL.CONRADY`](#conrady) | Tells you the refractive index from the three Conrady numbers of a glass. |
| [`MATOPTICAL.HERZBERGER`](#herzberger) | Tells you the refractive index from the six Herzberger numbers. |
| [`MATOPTICAL.CAUCHY_DERIVATIVES`](#cauchy_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the Cauchy power series. |
| [`MATOPTICAL.CONRADY_DERIVATIVES`](#conrady_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the Conrady formula. |
| [`MATOPTICAL.HERZBERGER_DERIVATIVES`](#herzberger_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the Herzberger formula. |
| [`MATOPTICAL.GROUP_INDEX`](#group_index) | Tells you how fast a pulse of light travels in a material, as an index. |
| [`MATOPTICAL.GROUP_VELOCITY_DISPERSION`](#group_velocity_dispersion) | Tells you how much a pulse of light spreads out as it travels in a material. |
| [`MATOPTICAL.DISPERSION_PARAMETER`](#dispersion_parameter) | Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number). |
| [`MATOPTICAL.ABBE_NUMBER`](#abbe_number) | Tells you how strongly a glass spreads colours. |
| [`MATOPTICAL.GAS`](#gas) | Tells you the refractive index of a gas at one wavelength. |
| [`MATOPTICAL.GAS_DERIVATIVES`](#gas_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the gas formula. |
| [`MATOPTICAL.RETRO`](#retro) | Tells you the refractive index for formula 8 of the database. |
| [`MATOPTICAL.RETRO_DERIVATIVES`](#retro_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the retro formula. |
| [`MATOPTICAL.EXOTIC`](#exotic) | Tells you the refractive index for formula 9 of the database. |
| [`MATOPTICAL.EXOTIC_DERIVATIVES`](#exotic_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the exotic formula. |
| [`MATOPTICAL.PARSE_FORMULA`](#parse_formula) | Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. |
| [`MATOPTICAL.PARSE_TABULATED`](#parse_tabulated) | Reads the text of a data file that holds a table of wavelength, `n` and `k`. |
| [`MATOPTICAL.NK_FROM_PERMITTIVITY`](#nk_from_permittivity) | Turns a relative permittivity into the refractive index `n` and the absorption number `k`. |
| [`MATOPTICAL.PERMITTIVITY_FROM_NK`](#permittivity_from_nk) | Turns a refractive index `n` and an absorption number `k` into a relative permittivity. |
| [`MATOPTICAL.ABSORPTION_COEFFICIENT`](#absorption_coefficient) | Tells you how fast light fades inside a material, per unit of length. |
| [`MATOPTICAL.PHOTON_ENERGY_EV`](#photon_energy_ev) | Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength. |
| [`MATOPTICAL.WAVELENGTH_UM`](#wavelength_um) | Tells you the wavelength of light in micrometres (um), when you know the photon energy. |
| [`MATOPTICAL.EXTINCTION_COEFFICIENT`](#extinction_coefficient) | Tells you the extinction coefficient `k` from an absorption coefficient and a wavelength. |
| [`MATOPTICAL.WAVENUMBER_PER_CM`](#wavenumber_per_cm) | Tells you the wavenumber of light from its wavelength. |
| [`MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM`](#wavelength_from_wavenumber_um) | Tells you the wavelength of light from its wavenumber. |
| [`MATOPTICAL.FREQUENCY_THZ`](#frequency_thz) | Tells you the frequency of light from its vacuum wavelength. |
| [`MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM`](#wavelength_from_frequency_um) | Tells you the vacuum wavelength of light from its frequency. |
| [`MATOPTICAL.DRUDE`](#drude) | Tells you how a metal answers light of one frequency, in the Drude model. |
| [`MATOPTICAL.LORENTZ`](#lorentz) | Tells you how a material with bound electrons answers light of one frequency. |
| [`MATOPTICAL.DRUDE_LORENTZ`](#drude_lorentz) | Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. |
| [`MATOPTICAL.TAUC_LORENTZ`](#tauc_lorentz) | Tells you the complex relative permittivity of an amorphous semiconductor at one photon energy. |
| [`MATOPTICAL.POLYNOMIAL`](#polynomial) | Tells you the refractive index when the material is given as a power series. |
| [`MATOPTICAL.POLYNOMIAL_DERIVATIVES`](#polynomial_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for the polynomial formula. |
| [`MATOPTICAL.SELLMEIER`](#sellmeier) | Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. |
| [`MATOPTICAL.SELLMEIER_DERIVATIVES`](#sellmeier_derivatives) | Tells you the refractive index and how fast it changes with the wavelength, in one call. |
| [`MATOPTICAL.SELLMEIER2`](#sellmeier2) | Tells you the refractive index at one wavelength for the second Sellmeier form. |
| [`MATOPTICAL.FORMULA4`](#formula4) | Tells you the refractive index for formula 4 of the database. |
| [`MATOPTICAL.FORMULA4_DERIVATIVES`](#formula4_derivatives) | Tells you the refractive index and its first two derivatives at one wavelength, for formula 4 of the database. |
| [`MATOPTICAL.EVALUATE`](#evaluate) | Tells you the refractive index for any of the nine database formulas, when you know the formula number. |
| [`MATOPTICAL.MATERIAL`](#material) | Gives you one of the 13 built-in material records by its place in the list. |
| [`MATOPTICAL.FIND`](#find) | Gives you a built-in material record by its name. |
| [`MATOPTICAL.REFRACTIVE_INDEX`](#refractive_index) | Tells you the refractive index of a built-in material at one wavelength. |
| [`MATOPTICAL.INTERPOLATE_NK`](#interpolate_nk) | Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. |
| [`MATOPTICAL.KK_EPS1`](#kk_eps1) | Tells you the real part of the permittivity at one energy from a table of the imaginary part. |

`MATERIAL` and `FIND` return `[formula, lo, hi, C1, ..., C17, name, reference]` over 22 cells, with zeros for absent coefficients. They return `FALSE` when there is no match. `PARSE_FORMULA` returns `[formula, lo, hi, C1, ..., C17, count, references]`. `PARSE_TABULATED` returns `[count, lambda1, n1, k1, ...]`. The wavelength range of a formula entry is in micrometres. A table keeps the units of its source. `EVALUATE` takes the coefficient range before the wavelength. The 13 built-in records have the indexes 0 to 12. No function extrapolates a table. A pole of a model or a result without physical meaning can fail even when the inputs are inside their limits.

### `BRENDEL_BORMANN`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `=MATOPTICAL.BRENDEL_BORMANN(omega, omega_p, f0, gamma0, oscillators)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | number | one common frequency unit | Frequency | finite and greater than zero; all frequencies use one unit |
| `omega_p` | number | one common frequency unit | Plasma frequency in that unit | finite and nonnegative |
| `f0` | number | none | Dimensionless Drude strength | finite and nonnegative |
| `gamma0` | number | one common frequency unit | Damping frequency in that unit | finite and nonnegative |
| `oscillators` | range | one common frequency unit | Rows [f, wj, g, s]: finite strength; nonnegative resonance and damping; positive broadening | all frequencies in the same unit |

- **Result:** The complex relative permittivity. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or a part of the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.BRENDEL_BORMANN(1.5,9,0.05,0.05,{0.2,2,0.3,0.5}) | 4.05321224238, 7.03505118333
```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

### `CAUCHY`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `=MATOPTICAL.CAUCHY(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and greater than zero |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [coefficient, exponent] | both finite; coefficient units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.CAUCHY(0.55,1.5,{0.004,-2}) | 1.51322314050
```

- **Method:** It adds each coefficient times the wavelength to its power.

### `CONRADY`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `=MATOPTICAL.CONRADY(lambda, a, b, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and greater than zero |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `b` | number | none | Coefficient in wavelength units | finite |
| `c` | number | none | Coefficient in wavelength units to power 3.5 | finite |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.CONRADY(0.55,1.5,0.01,0.001) | 1.52628639955
```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### `HERZBERGER`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `=MATOPTICAL.HERZBERGER(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and greater than zero |
| `c` | range | um | Six finite coefficients | row by row, with units matching lambda in micrometres |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.HERZBERGER(0.55,{1.5,0.004,0.0002,0.00001,0.000001,0.0000001}) | 1.51722933949
```

- **Method:** It adds two rational terms and three power terms.

### `CAUCHY_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the Cauchy power series. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.CAUCHY_DERIVATIVES(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [coefficient, exponent] | finite; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the Cauchy has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.CAUCHY_DERIVATIVES(0.55,1.5,{0.004,-2}) | 1.51322314050, -0.0480841472577, 0.262277166860
```

- **Method:** It differentiates the Cauchy formula in closed form.

### `CONRADY_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the Conrady formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.CONRADY_DERIVATIVES(lambda, a, b, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `b` | number | none | Finite coefficient in wavelength units | as in the meaning |
| `c` | number | none | Finite coefficient in wavelength units to power 3.5 | as in the meaning |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the Conrady has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.CONRADY_DERIVATIVES(0.55,1.5,0.01,0.001) | 1.52628639955, -0.0846324599384, 0.542184439316
```

- **Method:** It differentiates the Conrady formula in closed form.

### `HERZBERGER_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the Herzberger formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.HERZBERGER_DERIVATIVES(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and positive |
| `c` | range | um | Six finite coefficients; units match lambda in micrometres | as in the meaning |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the Herzberger has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.HERZBERGER_DERIVATIVES(0.55,{1.5,0.004,0.0002,0.00001,0.000001,0.0000001}) | 1.51722933949, -0.0796551188099, 0.578916951770
```

- **Method:** It differentiates the Herzberger formula in closed form.

### `GROUP_INDEX`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `=MATOPTICAL.GROUP_INDEX(lambda, n, dn_dlambda)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and positive |
| `n` | number | none | Dimensionless refractive index | finite and positive |
| `dn_dlambda` | number | um | First derivative in inverse micrometres | finite |

- **Result:** The group index, no unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.GROUP_INDEX(0.55,1.5,-0.1) | 1.55500000000
```

- **Method:** It subtracts the wavelength times the rate of change from the index.

### `GROUP_VELOCITY_DISPERSION`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `=MATOPTICAL.GROUP_VELOCITY_DISPERSION(lambda, d2n_dlambda2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and positive |
| `d2n_dlambda2` | number | um | Second derivative in inverse square micrometres | finite |

- **Result:** The group velocity dispersion. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.GROUP_VELOCITY_DISPERSION(0.55,0.4) | 117.849239853
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### `DISPERSION_PARAMETER`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `=MATOPTICAL.DISPERSION_PARAMETER(lambda, d2n_dlambda2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um | Wavelength in micrometres | finite and positive |
| `d2n_dlambda2` | number | um | Second derivative in inverse square micrometres | finite |

- **Result:** The dispersion parameter. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.DISPERSION_PARAMETER(0.55,0.4) | -733.841009436
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### `ABBE_NUMBER`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `=MATOPTICAL.ABBE_NUMBER(n_d, n_f, n_c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_d` | number | none | Dimensionless index at the d line | finite and positive |
| `n_f` | number | none | Dimensionless index at the f line | finite and positive |
| `n_c` | number | none | Dimensionless index at the c line | finite and positive |

- **Result:** The Abbe number, no unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input breaks its rule; `n_f` equals `n_c`; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.ABBE_NUMBER(1.5168,1.5224,1.5143) | 63.8024691358
```

- **Method:** It divides `n_d - 1` by `n_f - n_c`.

### `GAS`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `=MATOPTICAL.GAS(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [b, c] | both finite; units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.GAS(0.55,1,{0.0006,0.01}) | 1.99981794930
```

- **Method:** It adds one resonance term for each pair to the constant.

### `GAS_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the gas formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.GAS_DERIVATIVES(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [b, c] | both finite; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the gas has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.GAS_DERIVATIVES(0.55,1,{0.0006,0.01}) | 1.99981794930, -0.000664011191592, -0.00122194564586
```

- **Method:** It differentiates the gas formula in closed form.

### `RETRO`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `=MATOPTICAL.RETRO(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 4 finite coefficients | row by row; units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.RETRO(0.55,{0.5,0.2,0.01,0.01}) | 2.88789349579
```

- **Method:** It solves the Lorentz-Lorenz form for the index.

### `RETRO_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the retro formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.RETRO_DERIVATIVES(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 4 finite coefficients | row by row; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the retro has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.RETRO_DERIVATIVES(0.55,{0.5,0.2,0.01,0.01}) | 2.88789349579, -0.0907895161130, 1.03463966104
```

- **Method:** It differentiates the retro formula in closed form.

### `EXOTIC`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `=MATOPTICAL.EXOTIC(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 6 finite coefficients | row by row; units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.EXOTIC(0.55,{2.5,0.1,0.02,0.05,0.5,0.01}) | 1.74756467717
```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### `EXOTIC_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the exotic formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.EXOTIC_DERIVATIVES(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 6 finite coefficients | row by row; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the exotic has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.EXOTIC_DERIVATIVES(0.55,{2.5,0.1,0.02,0.05,0.5,0.01}) | 1.74756467717, 0.292310164714, -17.8371077628
```

- **Method:** It differentiates the exotic formula in closed form.

### `PARSE_FORMULA`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `=MATOPTICAL.PARSE_FORMULA(text)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | text | none (text) | YAML text: formula 1 to 9 | positive increasing range, 1 to 17 finite coefficients |

- **Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference. The result spills over one row of 22 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The text is not in the expected form; a field is missing; or a number is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.PARSE_FORMULA("DATA:"&CHAR(10)&"- type: formula 5"&CHAR(10)&"  wavelength_range: 1 2"&CHAR(10)&"  coefficients: 3"&CHAR(10)) | 5.00000000000, 1.00000000000, 2.00000000000, 3.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 1.00000000000, 
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### `PARSE_TABULATED`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `=MATOPTICAL.PARSE_TABULATED(text, out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | text | none (text) | YAML text with finite rows and strictly increasing wavelengths | as in the meaning |
| `out` | number | none | Output row capacity | finite whole number from 0 to 33554431 |

- **Result:** The number of rows that it wrote into `out`. The result spills over one row of 10 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.PARSE_TABULATED("DATA:"&CHAR(10)&"- type: tabulated nk"&CHAR(10)&"  data: |"&CHAR(10)&"    0.4 1.5 0.01"&CHAR(10)&"    0.5 1.4 0.02"&CHAR(10)&"    0.6 1.3 0.03"&CHAR(10),4) | 3.00000000000, 0.400000000000, 1.50000000000, 0.0100000000000, 0.500000000000, 1.40000000000, 0.0200000000000, 0.600000000000, 1.30000000000, 0.0300000000000
```

- **Method:** It reads the rows in order and writes them into the space that you give.

### `NK_FROM_PERMITTIVITY`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `=MATOPTICAL.NK_FROM_PERMITTIVITY(eps)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `eps` | range | none | Two dimensionless components [re, im] | finite; im nonnegative |

- **Result:** A complex number: `n` (real part) and `k` (imaginary part). The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: A part of the input breaks its rule; or a part of the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.NK_FROM_PERMITTIVITY({2.25,0.1}) | 1.50037014198, 0.0333251099851
```

- **Method:** It takes the complex square root of the permittivity.

### `PERMITTIVITY_FROM_NK`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `=MATOPTICAL.PERMITTIVITY_FROM_NK(n, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | Dimensionless n | finite and nonnegative |
| `k` | number | none | Dimensionless k | finite and nonnegative |

- **Result:** The complex relative permittivity. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or a part of the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.PERMITTIVITY_FROM_NK(1.5,0.05) | 2.24750000000, 0.150000000000
```

- **Method:** It squares the complex index `n + i k`.

### `ABSORPTION_COEFFICIENT`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `=MATOPTICAL.ABSORPTION_COEFFICIENT(k, lambda)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number | none | Dimensionless extinction coefficient | finite and nonnegative |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |

- **Result:** The absorption per unit of length of the wavelength unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.ABSORPTION_COEFFICIENT(0.05,0.55) | 1.14239732858
```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### `PHOTON_ENERGY_EV`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `=MATOPTICAL.PHOTON_ENERGY_EV(lambda_um)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda_um` | number | um | Vacuum wavelength in micrometres | finite and positive |

- **Result:** The energy in eV. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The wavelength breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.PHOTON_ENERGY_EV(0.5) | 2.47968396866
```

- **Method:** It divides a constant by the wavelength.

### `WAVELENGTH_UM`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `=MATOPTICAL.WAVELENGTH_UM(energy_ev)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy_ev` | number | eV | Photon energy in eV | finite and positive |

- **Result:** The vacuum wavelength in um. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The energy breaks its rule; or the result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.WAVELENGTH_UM(2.5) | 0.495936793733
```

- **Method:** It divides a constant by the energy.

### `EXTINCTION_COEFFICIENT`

- **In plain words:** Tells you the extinction coefficient `k` from an absorption coefficient and a wavelength. Use it to change an absorption value into `k`.

- **Call:** `=MATOPTICAL.EXTINCTION_COEFFICIENT(alpha, lambda)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | number | none | Absorption in inverse wavelength units | finite and nonnegative |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |

- **Result:** The extinction coefficient `k`, one number, no unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The absorption is negative or not finite, or the wavelength is not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.EXTINCTION_COEFFICIENT(1.2,0.55) | 0.0525211312203
```

- **Method:** It computes `k = alpha * lambda / (4 * pi)`.

### `WAVENUMBER_PER_CM`

- **In plain words:** Tells you the wavenumber of light from its wavelength. Use it to change micrometres into inverse centimetres.

- **Call:** `=MATOPTICAL.WAVENUMBER_PER_CM(lambda_um)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda_um` | number | um | Vacuum wavelength in micrometres | finite and positive |

- **Result:** The wavenumber in 1/cm, one number. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The wavelength is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.WAVENUMBER_PER_CM(10) | 1000.00000000
```

- **Method:** It computes `10000 / lambda_um`.

### `WAVELENGTH_FROM_WAVENUMBER_UM`

- **In plain words:** Tells you the wavelength of light from its wavenumber. Use it to change inverse centimetres into micrometres.

- **Call:** `=MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM(wavenumber_per_cm)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `wavenumber_per_cm` | number | 1/cm | Wavenumber per cm | finite and positive |

- **Result:** The wavelength in micrometres, one number. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The wavenumber is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM(1000) | 10.0000000000
```

- **Method:** It computes `10000 / wavenumber`.

### `FREQUENCY_THZ`

- **In plain words:** Tells you the frequency of light from its vacuum wavelength. Use it to change micrometres into terahertz.

- **Call:** `=MATOPTICAL.FREQUENCY_THZ(lambda_um)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda_um` | number | um | Vacuum wavelength in micrometres | finite and positive |

- **Result:** The frequency in THz, one number. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The wavelength is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.FREQUENCY_THZ(1.55) | 193.414489032
```

- **Method:** It divides the speed of light by the wavelength.

### `WAVELENGTH_FROM_FREQUENCY_UM`

- **In plain words:** Tells you the vacuum wavelength of light from its frequency. Use it to change terahertz into micrometres.

- **Call:** `=MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM(frequency_thz)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency_thz` | number | THz | Frequency in THz | finite and positive |

- **Result:** The wavelength in micrometres, one number. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The frequency is not finite or not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM(193.4) | 1.55011612203
```

- **Method:** It divides the speed of light by the frequency.

### `DRUDE`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `=MATOPTICAL.DRUDE(omega, eps_inf, omega_p, gamma)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | number | one common frequency unit | Frequency | finite and positive; all frequencies use one unit |
| `eps_inf` | number | none | Dimensionless background permittivity | finite |
| `omega_p` | number | one common frequency unit | Plasma frequency in the same unit | finite and nonnegative |
| `gamma` | number | one common frequency unit | Damping frequency in the same unit | finite and nonnegative |

- **Result:** The complex relative permittivity. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input breaks its rule; or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.DRUDE(1,1,2,0.1) | -2.96039603960, 0.396039603960
```

- **Method:** It subtracts the free-electron term from the high-frequency value.

### `LORENTZ`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `=MATOPTICAL.LORENTZ(omega, eps_inf, oscillators)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | number | one common frequency unit | Frequency | finite and positive; all frequencies use one unit |
| `eps_inf` | number | none | Dimensionless background permittivity | finite |
| `oscillators` | range | one common frequency unit | Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit | as in the meaning |

- **Result:** The complex relative permittivity. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.LORENTZ(1.5,1,{0.5,3,0.2}) | 1.07392804337, 0.00328569081649
```

- **Method:** It adds one resonance term for each row to the high-frequency value.

### `DRUDE_LORENTZ`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `=MATOPTICAL.DRUDE_LORENTZ(omega, omega_p, f0, gamma0, oscillators)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | number | one common frequency unit | Frequency | finite and positive; all frequencies use one unit |
| `omega_p` | number | one common frequency unit | Plasma frequency in the same unit | finite and nonnegative |
| `f0` | number | none | Dimensionless free-electron strength | finite and nonnegative |
| `gamma0` | number | one common frequency unit | Damping frequency in the same unit | finite and nonnegative |
| `oscillators` | range | one common frequency unit | Rows [strength, resonance, damping]: finite strength; finite nonnegative frequencies in the same unit | as in the meaning |

- **Result:** The complex relative permittivity. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.DRUDE_LORENTZ(1.5,9,0.8,0.1,{0.5,3,0.2}) | -21.6843948586, 2.17764538091
```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

### `TAUC_LORENTZ`

- **In plain words:** Tells you the complex relative permittivity of an amorphous semiconductor at one photon energy. Use it for materials that publish Tauc-Lorentz numbers.

- **Call:** `=MATOPTICAL.TAUC_LORENTZ(energy, eps_inf, a, e0, c, eg)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | number | one common frequency unit | Energy | finite and positive; all energies use one unit |
| `eps_inf` | number | none | Dimensionless background permittivity | finite |
| `a` | number | one common energy unit | Amplitude in energy units | finite and nonnegative |
| `e0` | number | one common energy unit | Resonance energy | finite and positive |
| `c` | number | one common energy unit | Broadening energy | finite and positive, less than 2 e0 |
| `eg` | number | one common energy unit | Gap energy | finite and nonnegative |

- **Result:** Two numbers in one row, `[re, im]`: the real and the imaginary part of the permittivity, no unit. The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: An input is outside the limits in the table, or the broadening `c` is not less than 2 times `e0`. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.TAUC_LORENTZ(2,1,50,3.5,1,1.5) | 7.09421474975, 0.303555941023
```

- **Method:** It evaluates the Tauc-Lorentz model of the imaginary part and its Kramers-Kronig real part.

### `POLYNOMIAL`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `=MATOPTICAL.POLYNOMIAL(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [coefficient, exponent] | both finite; units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.POLYNOMIAL(0.55,1.5,{0.004,-2}) | 1.23013135091
```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### `POLYNOMIAL_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for the polynomial formula. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.POLYNOMIAL_DERIVATIVES(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | um, or the unit of the coefficients | Rows [coefficient, exponent] | both finite; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the polynomial has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.POLYNOMIAL_DERIVATIVES(0.55,1.5,{0.004,-2}) | 1.23013135091, -0.0195443141995, 0.106294830317
```

- **Method:** It differentiates the polynomial formula in closed form.

### `SELLMEIER`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `=MATOPTICAL.SELLMEIER(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | none | Rows [dimensionless strength, resonance wavelength] | finite; resonance nonnegative |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.SELLMEIER(0.55,0,{1.04,0.006}) | 1.42832901788
```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### `SELLMEIER_DERIVATIVES`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `=MATOPTICAL.SELLMEIER_DERIVATIVES(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | none | Rows [dimensionless strength, resonance wavelength] | finite; resonance nonnegative |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.SELLMEIER_DERIVATIVES(0.55,0,{1.04,0.006}) | 1.42832901788, -0.000157587907042, 0.000859689426208
```

- **Method:** It differentiates the Sellmeier sum term by term.

### `SELLMEIER2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `=MATOPTICAL.SELLMEIER2(lambda, a, terms)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `a` | number | none | Dimensionless constant coefficient | finite |
| `terms` | range | none | Rows [dimensionless strength, squared resonance wavelength] | finite; resonance nonnegative |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.SELLMEIER2(0.55,0,{1.04,0.077}) | 1.54761815420
```

- **Method:** It adds one term for each pair and takes the square root.

### `FORMULA4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `=MATOPTICAL.FORMULA4(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 17 finite coefficients C1 to C17 | row by row; C4 and C8 nonnegative; units match lambda |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.FORMULA4(0.55,{2.3,0.5,0.1,0.5,0,0,0,0.5,0.1,0.2,0.05,0,0,0,0,0,0}) | 1.34865267383
```

- **Method:** It adds two rational terms and a power series, and takes the square root.

### `FORMULA4_DERIVATIVES`

- **In plain words:** Tells you the refractive index and its first two derivatives at one wavelength, for formula 4 of the database. Use it when you need the index and how fast it changes.

- **Call:** `=MATOPTICAL.FORMULA4_DERIVATIVES(lambda, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `c` | range | um, or the unit of the coefficients | 17 finite coefficients C1 to C17 | row by row; C4 and C8 nonnegative; units match lambda |

- **Result:** Three numbers in one row: the index `n`, the first derivative `dn` and the second derivative `d2n`. The result spills over one row of 3 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The inputs are outside the limits in the table, or the formula 4 has no real value at this wavelength. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.FORMULA4_DERIVATIVES(0.55,{2.3,0.5,0.1,0.5,0,0,0,0.5,0.1,0.2,0.05,0,0,0,0,0,0}) | 1.34865267383, -0.433777298119, -2.18298266901
```

- **Method:** It differentiates the formula 4 formula in closed form.

### `EVALUATE`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `=MATOPTICAL.EVALUATE(formula, coefficients, lambda)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `formula` | number | none | Dimensionless formula number | finite integer 1 to 9 |
| `coefficients` | range | um, or the unit of the coefficients | At most 17 finite coefficients C1 onward | row by row; units match lambda |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.EVALUATE(1,{1.5,0.004,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},0.55) | 1.58240323559
```

- **Method:** It sends the numbers to the function for that formula.

### `MATERIAL`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `=MATOPTICAL.MATERIAL(index)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | number | none | Dimensionless index | finite integer in [0, 33554432); records 0 to 12 exist |

- **Result:** The record, or nothing when the place does not exist. The result spills over one row of 24 cells. Leave the cells to the right free.

- **Errors:**

  - `FALSE`: It gives nothing for an index of 13 or more. Check the index or the name.
  - `#VALUE!`: an argument has the wrong kind, for example text where a number is needed. Correct the argument.

- **Example:**

```text
=MATOPTICAL.MATERIAL(0) | 1.00000000000, 0.210000000000, 6.70000000000, 0.00000000000, 0.696166300000, 0.0684043000000, 0.407942600000, 0.116241400000, 0.897479400000, 9.89616100000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, fused_silica, I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, J. Opt. Soc. Am. 55, 1205-1209 (1965)
```

- **Method:** It reads one place in the table of records.

### `FIND`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `=MATOPTICAL.FIND(name)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | text | none (text) | Exact material name | case and spaces count; unitless text |

- **Result:** The record, or nothing when the name is not in the table. The result spills over one row of 24 cells. Leave the cells to the right free.

- **Errors:**

  - `FALSE`: It gives nothing for an unknown name. Check the index or the name.
  - `#VALUE!`: an argument has the wrong kind, for example text where a number is needed. Correct the argument.

- **Example:**

```text
=MATOPTICAL.FIND("fused_silica") | 1.00000000000, 0.210000000000, 6.70000000000, 0.00000000000, 0.696166300000, 0.0684043000000, 0.407942600000, 0.116241400000, 0.897479400000, 9.89616100000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, fused_silica, I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, J. Opt. Soc. Am. 55, 1205-1209 (1965)
```

- **Method:** It compares the name with the name of each record.

### `REFRACTIVE_INDEX`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `=MATOPTICAL.REFRACTIVE_INDEX(material, lambda_um)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `material` | number | none | Dimensionless material index | finite integer in [0, 33554432); records 0 to 12 exist |
| `lambda_um` | number | um | Wavelength in micrometres | finite and inside the material range |

- **Result:** The refractive index, a number without a unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: The wavelength is not finite or is outside the range of the record; or the formula of the record fails. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.REFRACTIVE_INDEX(0,0.55) | 1.45991088647
```

- **Method:** It checks the range and then runs the formula of the record.

### `INTERPOLATE_NK`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `=MATOPTICAL.INTERPOLATE_NK(lambda, table)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | um, or the unit of the coefficients | Wavelength in the coefficient unit | finite and positive |
| `table` | range | none | At least two [wavelength, n, k] rows: positive wavelengths strictly increasing; n and k finite nonnegative; lambda inside range | as in the meaning |

- **Result:** A complex number: `n` (the real part) and `k` (the imaginary part). The result spills over one row of 2 cells. Leave the cells to the right free.

- **Errors:**

  - `#NUM!`: The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.INTERPOLATE_NK(0.45,{0.4,1.5,0.01;0.5,1.4,0.02;0.6,1.3,0.03}) | 1.45000000000, 0.0150000000000
```

- **Method:** It draws a straight line between the two rows that surround the wavelength.

### `KK_EPS1`

- **In plain words:** Tells you the real part of the permittivity at one energy from a table of the imaginary part. Use it to get the bending of light from measured absorption.

- **Call:** `=MATOPTICAL.KK_EPS1(energy, eps_inf, table)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | number | one common frequency unit | Energy | finite and positive; all energies use one unit |
| `eps_inf` | number | none | Dimensionless background permittivity | finite |
| `table` | range | none | At least two [energy, eps2] rows: positive strictly increasing energies; finite nonnegative dimensionless loss; zero loss outside table | as in the meaning |

- **Result:** The real part of the relative permittivity, one number, no unit. The result is one number in one cell.

- **Errors:**

  - `#NUM!`: An input is outside the limits in the table, or the table has fewer than 2 rows or energies that do not rise. Correct the input so that it is inside the limits of the table.
  - `#VALUE!`: a range has the wrong number of cells, or a cell holds text where a number is needed. Correct the range or the cell.

- **Example:**

```text
=MATOPTICAL.KK_EPS1(2,1,{1,0.5;2,1;3,0.5}) | 1.12151434753
```

- **Method:** It integrates the table with the Kramers-Kronig relation. The loss is zero outside the table.

## Uncertain results

The [guide to numbers with an uncertainty](guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

A cell holds one number, so the plain function cannot also give a standard deviation. For this reason each function that takes measured inputs has a second function with `_U` at the end of the name. The plain functions do not change: existing formulas keep the same arguments, the same results and the same errors.

Plain call and uncertain call side by side (the first with exact inputs, the second with a standard deviation of 0.001 for the wavelength):

```text
=MATOPTICAL.PHOTON_ENERGY_EV(0.55)
=MATOPTICAL.PHOTON_ENERGY_EV_U(0.55,0.001)
```

The arguments of a `_U` function are the inputs of the plain function in the same order, then one standard deviation for each input in the same order. A standard deviation has the unit of its input; for a temperature it is a difference. An empty standard deviation cell counts as 0, which is an exact input. A standard deviation that is negative, infinite or not a number gives the error that the add-in uses for bad input.

The result is a row of three cells: value, std_dev and note. A function with more than one output gives one row for each output. The value has the same bits as the result of the plain function. The note cell is empty, or has text that starts with `near_limit` and names the input: the nominal value plus or minus 2 standard deviations leaves the range of that input. The result is complete in that case. An output that is not available has #N/A in the first two cells and the reason in the note cell; the other outputs are normal.

| Excel name | Arguments | Rows of the result |
| --- | --- | --- |
| `MATOPTICAL.CONRADY_U` | `lambda`, `a`, `b`, `c`, `lambda_sd`, `a_sd`, `b_sd`, `c_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.CONRADY_DERIVATIVES_U` | `lambda`, `a`, `b`, `c`, `lambda_sd`, `a_sd`, `b_sd`, `c_sd` | 3 (one row for each output) |
| `MATOPTICAL.GROUP_INDEX_U` | `lambda`, `n`, `dn_dlambda`, `lambda_sd`, `n_sd`, `dn_dlambda_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.GROUP_VELOCITY_DISPERSION_U` | `lambda`, `d2n_dlambda2`, `lambda_sd`, `d2n_dlambda2_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.DISPERSION_PARAMETER_U` | `lambda`, `d2n_dlambda2`, `lambda_sd`, `d2n_dlambda2_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.ABBE_NUMBER_U` | `n_d`, `n_f`, `n_c`, `n_d_sd`, `n_f_sd`, `n_c_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.PERMITTIVITY_FROM_NK_U` | `n`, `k`, `n_sd`, `k_sd` | 2 (one row for each output) |
| `MATOPTICAL.ABSORPTION_COEFFICIENT_U` | `k`, `lambda`, `k_sd`, `lambda_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.PHOTON_ENERGY_EV_U` | `lambda_um`, `lambda_um_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.WAVELENGTH_UM_U` | `energy_ev`, `energy_ev_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.EXTINCTION_COEFFICIENT_U` | `alpha`, `lambda`, `alpha_sd`, `lambda_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.WAVENUMBER_PER_CM_U` | `lambda_um`, `lambda_um_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM_U` | `wavenumber_per_cm`, `wavenumber_per_cm_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.FREQUENCY_THZ_U` | `lambda_um`, `lambda_um_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM_U` | `frequency_thz`, `frequency_thz_sd` | 1 (value, std_dev, note) |
| `MATOPTICAL.DRUDE_U` | `omega`, `eps_inf`, `omega_p`, `gamma`, `omega_sd`, `eps_inf_sd`, `omega_p_sd`, `gamma_sd` | 2 (one row for each output) |
| `MATOPTICAL.TAUC_LORENTZ_U` | `energy`, `eps_inf`, `a`, `e0`, `c`, `eg`, `energy_sd`, `eps_inf_sd`, `a_sd`, `e0_sd`, `c_sd`, `eg_sd` | 2 (one row for each output) |
| `MATOPTICAL.REFRACTIVE_INDEX_U` | `material`, `lambda_um`, `lambda_um_sd` | 1 (value, std_dev, note) |

Not in the `_U` list: `NK_FROM_PERMITTIVITY` takes its input as one range of two cells, which has no place for the standard deviations. The functions that Excel does not have today (the batch functions, the oscillator sums, the table readers and the other functions that take a range of terms) are not in scope.

## Errors

| Cell | Cause | What to do |
| --- | --- | --- |
| `#NUM!` | An input is outside its limits, or the function has no value for it. | Read the limits in the table of the function. |
| `#VALUE!` | A range has the wrong number of cells, text stands where a number is needed, or a whole number is not whole. | Correct the range or the cell. |
| `FALSE` | `MATERIAL` or `FIND` found no record. | Check the index (0 to 12) or the exact name. |

Point at the error cell. Excel shows a message with the name of the input and the reason. An unexpected failure of the add-in itself, for example a module that did not load, is not turned into a cell error. Reload the add-in.

## Number types

- Every calculation uses double precision: 64-bit floating-point numbers (`f64`).
- Excel has no single precision (`f32`) mode in this library.
- A whole number argument (`index`, `formula`, `out`) must have no fraction. A number such as 2.5 gives an error.
- `PARSE_FORMULA`, `PARSE_TABULATED` and `FIND` take text. All other arguments are numbers or ranges of numbers.
- A text result is a name or a reference. A missing record is the Excel value `FALSE`.

## Accuracy

The library runs the same Rust core in Excel, through WebAssembly in the Office add-in and through a C library in the XLL. The tests of this repository compared the results of the WebAssembly module with the results of the native core, on the same inputs. The bits were equal on every compared input, so the largest difference was 0 on those inputs. This does not extend to other inputs. The tests also check every example of this page against the module. The errors of the core against 200-bit reference values are in the [validation report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json). They are scaled errors. They do not show how well a material fit matches an experiment.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Release notes

Newest first. These are the changes that you can see from Excel. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

- **Unreleased:** Excel is in this repository, in no package registry. Build it from a checkout, as the Install section shows.
- **Unreleased:** Each function that takes measured numbers has a `_U` function that also gives a standard deviation. The plain functions do not change.
- **Unreleased:** There are plain-language pages for the library and for each function, including this page.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

## Technical notes

This part is for maintainers. The XLL has its own page with the build and the technical text: [XLL page](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel-xll.md).

### How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` in a shared
runtime page. Registration waits for `Office.onReady()`, fetches the wasm module,
sets the engine and the Office error factory, and associates every ID with its
TypeScript function. The functions dispatch through the wrapper's `f64` object.
The engine instance holds the wasm argument and result areas.

`excel/generated/functions.json` is generated from the `@customfunction`, `@param`
and return types in the TypeScript JSDoc. Do not edit the generated file by hand.
`excel/manifest.xml` connects the namespace, metadata and shared runtime URLs.
The build emits the compiled TypeScript, wrapper, metadata, manifest, runtime page
and (when already built) `ricemath_materials_optical_wasm.wasm`.
The Rust `wasm/` member forwards calls to the core and shares C error details with
`capi/`; see the [WebAssembly guide](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/wasm.md) for its ABI and validation limits.

### Build and sideload

Owner steps: these require a local Excel host, a trusted HTTPS certificate and an
HTTPS static server. The gate does not serve files, sideload Excel or run the online
manifest validator. Nothing here publishes the add-in.

1. Install Node 22 or later and the Rust `wasm32-unknown-unknown` target. Install the
   host lint tools below and put their `node_modules/.bin` directory on `PATH`.
2. Build and stage the module, then build the add-in from the repository root:

   ```sh
   cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate
   trusted by the Excel host. The manifest URLs are placeholders for this local
   origin, not a deployed service. Keep every resource URL consistent if adapting
   the manifest for another origin. Check that `functions.html`, `functions.json`,
   `excel/src/register.js` and the wasm module load from the served directory.
4. In a host that supports custom functions and a shared runtime, choose
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. Menu availability depends on the Excel host.
   Try `=MATOPTICAL.PHOTON_ENERGY_EV(0.5)`. Formula separators and array constant
   separators depend on the workbook locale; the example uses comma arguments
   and US array syntax.
5. Run the online `office-addin-manifest validate target/excel/dist/manifest.xml`
   as a separate owner check, using the owner's installed validation CLI. It may
   require network access. The gate's offline manifest check covers local shape,
   namespace, version and resource paths; it does not replace Office validation
   or an Excel host check.

### Lint and tests

Install host tools separately (never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tool prefix. `excel/package.json`
is private and has no runtime dependency. Source is erasable TypeScript.
Use lint exceptions only in this form, with a named rule and a reason:
`// eslint-disable-next-line <rule> -- <reason>`.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `node excel/tools/addin.mjs functions-json --check`: compare metadata with JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`, plus a strict check of source and Node tests
  with host `@types/node` when available.
- ESLint with `excel/eslint.config.mjs`, strict typescript-eslint rules and zero
  warnings for source and tests; an exception syntax check; Prettier over `excel/`.
- `node excel/tools/addin.mjs check-manifest`: offline manifest consistency.
- Node custom function tests through the built wasm, including generated fixture
  replay, error cases and `excel/tests/docs.test.ts`; no running Excel is required.
- `node excel/tools/addin.mjs build target/excel/dist`: compiled add-in resources.

The gate builds wasm and exports native fixture results before the Excel tests.
To rerun all Excel tests after that preparation:

```sh
RICEMATH_MATERIALS_OPTICAL_WASM="$PWD/target/wasm/ricemath_materials_optical_wasm.wasm" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The documentation test compares each output line and names a differing line,
compares the TypeScript block with the example source, checks every metadata ID
and checks the required sections. Its mutation case verifies a changed line fails.
These tests check documentation consistency and wrapper behavior; numerical
accuracy claims remain limited to the oracle fixtures described in the wasm guide.
A successful full gate ends with `GATE GREEN`.

### Example

Run from the repository root with Node 22 or later:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_materials_optical_wasm.wasm
```

Inputs are test numbers, not a material fit. The example loads the module given
as its first argument and calls `setEngine`. It prints five formulas from different
modules, including a spilled complex result, then two error cells. Values use
12 significant digits. Excel may display fewer digits depending on cell formatting.
The output and source below are checked by `excel/tests/docs.test.ts`.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell value (12 significant digits; spilled cells separated by commas)
=MATOPTICAL.CAUCHY(2,1.5,{0.25,-2}) | 1.56250000000
=MATOPTICAL.SELLMEIER(2,0,{1.25,1}) | 1.63299316186
=MATOPTICAL.PHOTON_ENERGY_EV(0.5) | 2.47968396866
=MATOPTICAL.GROUP_INDEX(1,1.5,-0.1) | 1.60000000000
=MATOPTICAL.DRUDE(1,1,2,0.1) | -2.96039603960, 0.396039603960
=MATOPTICAL.PHOTON_ENERGY_EV(0) | #NUM! (lambda_um: must be finite and greater than 0)
=MATOPTICAL.HERZBERGER(2,{1}) | #VALUE! (too few arguments)
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

type Cell = number | number[][];
function show(formula: string, evaluate: () => Cell): void {
  let result: string;
  try {
    const value = evaluate();
    result =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(", "),
            )
            .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    result = `${String(error.code)} (${error.message})`;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Cell value (12 significant digits; spilled cells separated by commas)");
show("=MATOPTICAL.CAUCHY(2,1.5,{0.25,-2})", (): Cell => f.cauchy(2, 1.5, [[0.25, -2]]));
show("=MATOPTICAL.SELLMEIER(2,0,{1.25,1})", (): Cell => f.sellmeier(2, 0, [[1.25, 1]]));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0.5)", (): Cell => f.photon_energy_ev(0.5));
show("=MATOPTICAL.GROUP_INDEX(1,1.5,-0.1)", (): Cell => f.group_index(1, 1.5, -0.1));
show("=MATOPTICAL.DRUDE(1,1,2,0.1)", (): Cell => f.drude(1, 1, 2, 0.1));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0)", (): Cell => f.photon_energy_ev(0));
show("=MATOPTICAL.HERZBERGER(2,{1})", (): Cell => f.herzberger(2, [[1]]));
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
