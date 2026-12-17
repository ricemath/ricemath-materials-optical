# ricemath materials optical for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates how much a material bends, slows down and absorbs light. You give it a
wavelength and the data of a material. It gives back the refractive index or the permittivity.
The Fortran module `ricemath_materialsoptical` calls the C library through `iso_c_binding`.

Source folder: https://github.com/ricemath/ricemath-materials-optical/tree/main/fortran

## Install

You need gfortran, the Fortran package manager `fpm`, and Rust with `cargo` to build the C library.

1. Get the source: `git clone https://github.com/ricemath/ricemath-materials-optical`
2. In that folder, build the C library:
   `cargo build --release -p ricemath-materials-optical-capi`
3. In the `fpm.toml` of your program, add:

```toml
[dependencies]
ricemath_materialsoptical = { path = "../ricemath-materials-optical/fortran" }
```

4. Run your program and tell the linker where the C library is. Use the full path:

```sh
LIB=/full/path/to/ricemath-materials-optical/target/release
fpm run --link-flag "-L$LIB -Wl,-rpath,$LIB"
```

## Example

```fortran
program quickstart
  use, intrinsic :: iso_c_binding
  use ricemath_materialsoptical
  implicit none

  type(rm_error_detail) :: detail
  type(rm_optional_material) :: silica
  real(c_double) :: n
  integer(c_int32_t) :: code

  code = rm_materialsoptical_find("fused_silica", 12_c_size_t, silica, detail)
  if (code /= RM_OK .or. silica%present /= 1) error stop "no such material"

  code = rm_materialsoptical_refractive_index(silica%value, 0.5876_c_double, n, detail)
  if (code /= RM_OK) error stop "no index"
  print "(a,f7.5)", "fused silica index at 0.5876 um: ", n

  code = rm_materialsoptical_photon_energy_ev(-1.0_c_double, n, detail)
  if (code /= RM_OK) print "(2a)", "invalid input in ", rm_chars(detail%field)
end program quickstart
```

It prints:

<!-- expected output of fortran/example/quickstart.f90 -->
```text
fused silica index at 0.5876 um: 1.45846
invalid input in lambda_um
```

## How to read an error

Each function returns a status code. `RM_OK` (0) means success. On failure the function writes
only the `detail` argument, your output does not change, and your program goes on.

- `rm_error_text(code, detail)` gives one line with the kind, the input name and the reason.
- `rm_materialsoptical_error_kind(code)` gives the kind: `RM_INVALID_INPUT`, `RM_NO_VALUE`,
  `RM_NULL_POINTER`, `RM_PANIC` or `RM_UNKNOWN_ERROR`.
- `rm_chars(detail%field)` gives the name of the bad input.

`RM_INVALID_INPUT` means that an input is not allowed. `RM_NO_VALUE` means that the inputs are
allowed but there is no finite result.

## How to call

Real numbers are `real(c_double)`. Each function also has a twin with the ending `_f32` that uses
`real(c_float)`. Lengths are `integer(c_size_t)`. A list of pairs is an array `terms(2, n)`, with
one pair in each column. Triples are `(3, n)` and groups of four are `(4, n)`. Complex results
are `type(rm_complex)` with the parts `re` and `im`. A text input is the text and its length.

`rm_version()` gives the version of the C library. `rm_string(pointer, length)` copies text that
a result points to, such as the name of a material.

## Refractive index from a dispersion formula

A refractive index tells you how much a material slows down light. It changes with the colour (wavelength) of the light. These functions give that index from a set of fitted numbers.

### sellmeier

```fortran
code = rm_materialsoptical_sellmeier(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

**Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### sellmeier2

```fortran
code = rm_materialsoptical_sellmeier2(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

**Method:** It adds one term for each pair and takes the square root.

### sellmeier_derivatives

```fortran
code = rm_materialsoptical_sellmeier_derivatives(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

**Method:** It differentiates the Sellmeier sum term by term.

### polynomial

```fortran
code = rm_materialsoptical_polynomial(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

**Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### formula4

```fortran
code = rm_materialsoptical_formula4(lambda, c, out, detail)
```

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

**Method:** It adds two rational terms and a power series, and takes the square root.

### cauchy

```fortran
code = rm_materialsoptical_cauchy(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

**Method:** It adds each coefficient times the wavelength to its power.

### conrady

```fortran
code = rm_materialsoptical_conrady(lambda, a, b, c, out, detail)
```

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

**Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### herzberger

```fortran
code = rm_materialsoptical_herzberger(lambda, c, out, detail)
```

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

**Method:** It adds two rational terms and three power terms.

### gas

```fortran
code = rm_materialsoptical_gas(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

**Method:** It adds one resonance term for each pair to the constant.

### retro

```fortran
code = rm_materialsoptical_retro(lambda, c, out, detail)
```

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

**Method:** It solves the Lorentz-Lorenz form for the index.

### exotic

```fortran
code = rm_materialsoptical_exotic(lambda, c, out, detail)
```

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

**Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### evaluate

```fortran
code = rm_materialsoptical_evaluate(formula, coefficients, coefficients_len, lambda, out, &
        detail)
```

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

**Method:** It sends the numbers to the function for that formula.

## Built-in materials, data files and tables

These functions work with the 13 built-in material records, with text files that you load, and with tables.

### material

```fortran
code = rm_materialsoptical_material(index, out, detail)
```

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

**Method:** It reads one place in the table of records.

### find

```fortran
code = rm_materialsoptical_find(name, name_len, out, detail)
```

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

**Method:** It compares the name with the name of each record.

### refractive_index

```fortran
code = rm_materialsoptical_refractive_index(material, lambda_um, out, detail)
```

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

**Method:** It checks the range and then runs the formula of the record.

### interpolate_nk

```fortran
code = rm_materialsoptical_interpolate_nk(lambda, table, table_len, out, detail)
```

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

**Method:** It draws a straight line between the two rows that surround the wavelength.

### parse_formula

```fortran
code = rm_materialsoptical_parse_formula(text, text_len, out, detail)
```

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

**Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### parse_tabulated

```fortran
code = rm_materialsoptical_parse_tabulated(text, text_len, out, out_len, written, detail)
```

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

**Method:** It reads the rows in order and writes them into the space that you give.

## Models of light and electrons

These functions give the relative permittivity of a material. The relative permittivity says how the material answers an electric field. It is a complex number: the real part tells how much light bends, and the imaginary part tells how much light the material absorbs.

### drude

```fortran
code = rm_materialsoptical_drude(omega, eps_inf, omega_p, gamma, out, detail)
```

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

**Method:** It subtracts the free-electron term from the high-frequency value.

### lorentz

```fortran
code = rm_materialsoptical_lorentz(omega, eps_inf, oscillators, oscillators_len, out, &
        detail)
```

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

**Method:** It adds one resonance term for each row to the high-frequency value.

### drude_lorentz

```fortran
code = rm_materialsoptical_drude_lorentz(omega, omega_p, f0, gamma0, oscillators, oscillators_len, &
        out, detail)
```

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

**Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

### brendel_bormann

```fortran
code = rm_materialsoptical_brendel_bormann(omega, omega_p, f0, gamma0, oscillators, &
        oscillators_len, out, detail)
```

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping, width]`. The strength is finite. The resonance and the damping are not negative. The width is above 0.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

**Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

## Conversions of optical numbers

These functions change one optical quantity into another.

### nk_from_permittivity

```fortran
code = rm_materialsoptical_nk_from_permittivity(eps, out, detail)
```

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

**Method:** It takes the complex square root of the permittivity.

### permittivity_from_nk

```fortran
code = rm_materialsoptical_permittivity_from_nk(n, k, out, detail)
```

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

**Method:** It squares the complex index `n + i k`.

### absorption_coefficient

```fortran
code = rm_materialsoptical_absorption_coefficient(k, lambda, out, detail)
```

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### photon_energy_ev

```fortran
code = rm_materialsoptical_photon_energy_ev(lambda_um, out, detail)
```

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

**Method:** It divides a constant by the wavelength.

### wavelength_um

```fortran
code = rm_materialsoptical_wavelength_um(energy_ev, out, detail)
```

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

**Method:** It divides a constant by the energy.

## Derived numbers

These functions give numbers that describe how the index changes with the colour of the light. You give them the index and its derivatives (rates of change) from the same model.

### group_index

```fortran
code = rm_materialsoptical_group_index(lambda, n, dn_dlambda, out, detail)
```

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It subtracts the wavelength times the rate of change from the index.

### group_velocity_dispersion

```fortran
code = rm_materialsoptical_group_velocity_dispersion(lambda, d2n_dlambda2, out, detail)
```

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### dispersion_parameter

```fortran
code = rm_materialsoptical_dispersion_parameter(lambda, d2n_dlambda2, out, detail)
```

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### abbe_number

```fortran
code = rm_materialsoptical_abbe_number(n_d, n_f, n_c, out, detail)
```

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

**Method:** It divides `n_d - 1` by `n_f - n_c`.

Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel.

## Release notes

### 0.1.1

First Fortran binding.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
