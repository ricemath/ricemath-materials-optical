# ricemath materials optical for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates how much a material bends, slows down and absorbs light. You give it a
wavelength and the data of a material. It gives back the refractive index or the permittivity.
GnuCOBOL 3 or later calls the C library by name.

Source folder: https://github.com/ricemath/ricemath-materials-optical/tree/main/cobol

## Install

1. Install GnuCOBOL 3 or later (`cobc --version`).
2. Get the C library for your system from the release page of the project, or build it with
   `cargo build --release -p ricemath-materials-optical-capi`.
3. Copy `cobol/copybooks/ricematherr.cpy` and `ricemathrec.cpy` next to your program.
4. Build with the folder of the copybooks and the C library:

```text
cobc -x -free -fstatic-call -I cobol/copybooks my.cob -L<library folder> -lricemath_materials_optical_capi
```

## Example

This program converts a wavelength to a photon energy, then shows a rejected input:

```cobol
identification division.
program-id. quickstart.
data division.
working-storage section.
copy "ricematherr.cpy".
copy "ricemathrec.cpy".
01 wavelength comp-2.
01 energy comp-2.
01 shown pic -9.9999999.
01 rc binary-long.
01 kind binary-long.
01 nullp usage pointer.
procedure division.
main.
    set nullp to null
    move 0.5 to wavelength
    call "rm_materialsoptical_photon_energy_ev" using by value wavelength
        by reference energy by value nullp returning rc
    move energy to shown
    display "photon energy at 0.5 um: " shown " eV, status " rc
    move -0.5 to wavelength
    call "rm_materialsoptical_photon_energy_ev" using by value wavelength
        by reference energy by value nullp returning rc
    compute kind = function mod(rc, 256)
    display "wavelength -0.5 um: status " rc ", kind " kind
    stop run.
```

<!-- expected output of cobol/example/quickstart.cob -->
```text
photon energy at 0.5 um:  2.4796839 eV, status +0000000000
wavelength -0.5 um: status +0000000257, kind +0000000001
```

## How to read an error

Each call gives a status as its `returning` value. 0 is `RM-OK`. Any other status is
`kind + 256 * (position + 1)`, or the kind alone. Get the kind with `function mod(status, 256)`:
1 is `RM-INVALID-INPUT` (an input is not finite or not in range; the position is the input), 2 is
`RM-NO-VALUE` (the answer does not exist), 3 is a null pointer, 4 is a panic, 5 is unknown. In the
example, the status 257 is kind 1 at the first input. Pass `RM-DETAIL` as the last argument, instead of
`nullp`, to read the field name in `RM-DETAIL-FIELD` and the reason in `RM-DETAIL-REASON`.
A callback error never crosses the C call.

## Plain calls

A plain call passes numbers by value (`comp-2`) and the result by reference, then reads the status:

```text
call "rm_materialsoptical_photon_energy_ev" using by value wavelength
    by reference energy by value nullp returning rc
```

`cobol/test/replay.cob` and `cobol/test/calls.cob` call every function below with the reference rows
and with rejected inputs. Arrays are `comp-2` tables passed by reference with their length by value.
Link with `-fstatic-call`: the C names are longer than a dynamic CALL accepts.

## Functions

### brendel_bormann

```cobol
call "rm_materialsoptical_brendel_bormann" using
    by value omega
    by value omega_p
    by value f0
    by value gamma0
    by reference oscillators
    by value oscillators_len
    by reference out
    by value nullp
    returning rc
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

### cauchy

```cobol
call "rm_materialsoptical_cauchy" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

### conrady

```cobol
call "rm_materialsoptical_conrady" using
    by value lambda
    by value a
    by value b
    by value c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

### herzberger

```cobol
call "rm_materialsoptical_herzberger" using
    by value lambda
    by reference c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

### abbe_number

```cobol
call "rm_materialsoptical_abbe_number" using
    by value n_d
    by value n_f
    by value n_c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

### dispersion_parameter

```cobol
call "rm_materialsoptical_dispersion_parameter" using
    by value lambda
    by value d2n_dlambda2
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

### group_index

```cobol
call "rm_materialsoptical_group_index" using
    by value lambda
    by value n
    by value dn_dlambda
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### group_velocity_dispersion

```cobol
call "rm_materialsoptical_group_velocity_dispersion" using
    by value lambda
    by value d2n_dlambda2
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

### exotic

```cobol
call "rm_materialsoptical_exotic" using
    by value lambda
    by reference c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

### gas

```cobol
call "rm_materialsoptical_gas" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

### retro

```cobol
call "rm_materialsoptical_retro" using
    by value lambda
    by reference c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

### evaluate

```cobol
call "rm_materialsoptical_evaluate" using
    by value formula
    by reference coefficients
    by value coefficients_len
    by value lambda
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

### parse_formula

```cobol
call "rm_materialsoptical_parse_formula" using
    by reference text
    by value text_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

### parse_tabulated

```cobol
call "rm_materialsoptical_parse_tabulated" using
    by reference text
    by value text_len
    by reference out
    by value out_len
    by reference written
    by value nullp
    returning rc
```

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

### find

```cobol
call "rm_materialsoptical_find" using
    by reference name
    by value name_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

### material

```cobol
call "rm_materialsoptical_material" using
    by value index
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

### refractive_index

```cobol
call "rm_materialsoptical_refractive_index" using
    by reference material
    by value lambda_um
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

### absorption_coefficient

```cobol
call "rm_materialsoptical_absorption_coefficient" using
    by value k
    by value lambda
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### nk_from_permittivity

```cobol
call "rm_materialsoptical_nk_from_permittivity" using
    by value eps
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

### permittivity_from_nk

```cobol
call "rm_materialsoptical_permittivity_from_nk" using
    by value n
    by value k
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### photon_energy_ev

```cobol
call "rm_materialsoptical_photon_energy_ev" using
    by value lambda_um
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

### wavelength_um

```cobol
call "rm_materialsoptical_wavelength_um" using
    by value energy_ev
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

### drude

```cobol
call "rm_materialsoptical_drude" using
    by value omega
    by value eps_inf
    by value omega_p
    by value gamma
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

### drude_lorentz

```cobol
call "rm_materialsoptical_drude_lorentz" using
    by value omega
    by value omega_p
    by value f0
    by value gamma0
    by reference oscillators
    by value oscillators_len
    by reference out
    by value nullp
    returning rc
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

### lorentz

```cobol
call "rm_materialsoptical_lorentz" using
    by value omega
    by value eps_inf
    by reference oscillators
    by value oscillators_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### formula4

```cobol
call "rm_materialsoptical_formula4" using
    by value lambda
    by reference c
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

### polynomial

```cobol
call "rm_materialsoptical_polynomial" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

### sellmeier

```cobol
call "rm_materialsoptical_sellmeier" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

### sellmeier_derivatives

```cobol
call "rm_materialsoptical_sellmeier_derivatives" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

### sellmeier2

```cobol
call "rm_materialsoptical_sellmeier2" using
    by value lambda
    by value a
    by reference terms
    by value terms_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

### interpolate_nk

```cobol
call "rm_materialsoptical_interpolate_nk" using
    by value lambda
    by reference table
    by value table_len
    by reference out
    by value nullp
    returning rc
```

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

### extinction_coefficient

```cobol
call "rm_materialsoptical_extinction_coefficient" using
    by value alpha lambda
    by reference out by value nullp returning rc
```

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

**Inputs:** `alpha` in 1/um, `lambda` in um.

**Result:** k, no unit.

**Example:** 0.25 and 0.1 give 0.0019894367886486917.

**It fails when:** a number is not finite, or the answer overflows.

### wavenumber_per_cm

```cobol
call "rm_materialsoptical_wavenumber_per_cm" using
    by value lambda
    by reference out by value nullp returning rc
```

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

**Inputs:** `lambda_um` in um.

**Result:** 1/cm.

**Example:** 0.1 gives 100000.

**It fails when:** the wavelength is not finite or is too small.

### wavelength_from_wavenumber_um

```cobol
call "rm_materialsoptical_wavelength_from_wavenumber_um" using
    by value lambda
    by reference out by value nullp returning rc
```

**In plain words:** Gives the wavelength in um from a wavenumber.

**Inputs:** `wavenumber_per_cm` in 1/cm.

**Result:** um.

**Example:** 100000 gives 0.1.

**It fails when:** the wavenumber is not finite or is too small.

### frequency_thz

```cobol
call "rm_materialsoptical_frequency_thz" using
    by value lambda
    by reference out by value nullp returning rc
```

**In plain words:** Gives the frequency in THz from a wavelength.

**Inputs:** `lambda_um` in um.

**Result:** THz.

**Example:** 0.1 gives 2997.92458.

**It fails when:** the wavelength is not finite or is too small.

### wavelength_from_frequency_um

```cobol
call "rm_materialsoptical_wavelength_from_frequency_um" using
    by value lambda
    by reference out by value nullp returning rc
```

**In plain words:** Gives the wavelength in um from a frequency.

**Inputs:** `frequency_thz` in THz.

**Result:** um.

**Example:** 2997.92458 gives 0.1.

**It fails when:** the frequency is not finite or is too small.

### cauchy_derivatives

```cobol
call "rm_materialsoptical_cauchy_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs (coefficient, exponent) as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### conrady_derivatives

```cobol
call "rm_materialsoptical_conrady_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, `b`, `c`. The C signature is `double lambda, double a, double b, double c, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### herzberger_derivatives

```cobol
call "rm_materialsoptical_herzberger_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### gas_derivatives

```cobol
call "rm_materialsoptical_gas_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### retro_derivatives

```cobol
call "rm_materialsoptical_retro_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 4 coefficients as an array. The C signature is `double lambda, const double (*c)[4], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### exotic_derivatives

```cobol
call "rm_materialsoptical_exotic_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### polynomial_derivatives

```cobol
call "rm_materialsoptical_polynomial_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### formula4_derivatives

```cobol
call "rm_materialsoptical_formula4_derivatives" using
    ...
    by reference out by value nullp returning rc
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 17 coefficients as an array. The C signature is `double lambda, const double (*c)[17], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 `comp-2` items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

### tauc_lorentz

```cobol
call "rm_materialsoptical_tauc_lorentz" using
    by value energy eps-inf a e0 c eg
    by reference rm-complex by value nullp returning rc
```

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

**Inputs:** `energy`, `e0`, `c` and `eg` in eV; `eps_inf` and `a` have no unit.

**Result:** `RM-RE` and `RM-IM`, the real and imaginary parts of the permittivity.

**It fails when:** an input is not finite, or the answer is not a number.

### kk_eps1

```cobol
call "rm_materialsoptical_kk_eps1" using
    by value energy eps-inf
    by reference table by value table-len
    by reference out by value nullp returning rc
```

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.

**Inputs:** `energy` in eV, `eps_inf`, and a table of pairs (energy in eV, imaginary part) as an array of `comp-2` and its pair count.

**Result:** the real part, no unit.

**It fails when:** an input is not finite, the table has fewer than 2 pairs, or the energy is not positive.


Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch.

## Uncertain inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

Add `copy "ricemathunc.cpy"` to working storage and `copy "ricemathuncp.cpy"` at the end of the
procedure division. Build with `cobc -x -free -fstatic-call`: the C names are longer than a dynamic
CALL accepts. Each `-U` entry names a C `_propagate` function, for example
`RM-ABSORPTION-COEFFICIENT-U`, with its input count `-N` and output count `-K`.

Give one value and one standard deviation per input, in the order of the plain call:

```cobol
move RM-ABSORPTION-COEFFICIENT-U to RM-U-SYM
move 0.01 to RM-U-VALUE(1)
move 0.001 to RM-U-STD-DEV(1)
move 0.8 to RM-U-VALUE(2)
move 0.02 to RM-U-STD-DEV(2)
perform RM-CALL-U
```

The result is in `RM-U-OUT-VALUE`, `RM-U-OUT-STD-DEV`, `RM-U-OUT-NOTE` and `RM-U-OUT-GRAD`
(row-major, one row of `-N` entries per output). `RM-U-STATUS` is the C status; on a failure the
outputs are unchanged and `RM-DETAIL-FIELD` names the input, or `std_dev`.
For correlated inputs move `"Y"` to `RM-U-USE-CORR` and fill `RM-U-CORR` (row-major, unit
diagonal); the default is independent inputs. A deviation of zero marks an exact input.

Note access: check `RM-U-OUT-NOTE` of every output before you use its std_dev. A note is
`kind + 256 * (input position)`: kind `RM-NOTE-NEAR-LIMIT` (1) qualifies the result,
`RM-NOTE-UNAVAILABLE` (2) withdraws it. Move the note to `RM-U-NOTE-IN`, `perform RM-NOTE-TEXT`
and read `RM-U-NOTE-TEXT`, for example `near_limit: ... (input 1)`.
`cobol/example/uncertain.cob` shows both calls and the note text.

Plain calls do not change: their names, arguments, results and errors are as in the section above.

## Release notes

### Unreleased

Add the functions of the units, derivatives, Tauc-Lorentz, Kramers-Kronig and text readers. Add the example and the tests of the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Release notes

### Unreleased

Add the functions of the units, derivatives, Tauc-Lorentz, Kramers-Kronig and text readers. Add the example and the tests of the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
