# Kotlin optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

<!-- functions:begin -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `brendelBormann` | `Double`, `Float` | `omega`: the frequency.; `omega_p`: the plasma frequency.; `f0`: the strength of the free-electron term.; `gamma0`: the damping of that term.; `oscillators`: rows of `[strength, resonance frequency, damping, width]`. | The complex relative permittivity. |
| `cauchy` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: the constant term.; `terms`: a list of `[coefficient, power]` pairs. | The refractive index, a number without a unit. |
| `conrady` | `Double`, `Float`, `Measured` | `lambda`: the wavelength of the light, in micrometres (um).; `a`, `b`, `c`: the three Conrady numbers. | The refractive index, a number without a unit. |
| `herzberger` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `c`: 6 coefficients. | The refractive index, a number without a unit. |
| `cauchyDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `conradyDerivatives` | `Double`, `Float`, `Measured` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `herzbergerDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `groupIndex` | `Double`, `Float`, `Measured` | `lambda`: the wavelength.; `n`: the refractive index.; `dn_dlambda`: the rate of change of `n` with the wavelength. | The group index, no unit. |
| `groupVelocityDispersion` | `Double`, `Float`, `Measured` | `lambda`: the wavelength.; `d2n_dlambda2`: the second rate of change of `n` with the wavelength. | The group velocity dispersion. |
| `dispersionParameter` | `Double`, `Float`, `Measured` | `lambda`: the wavelength.; `d2n_dlambda2`: the second rate of change of `n` with the wavelength. | The dispersion parameter. |
| `abbeNumber` | `Double`, `Float`, `Measured` | `n_d`: the index at the yellow d line.; `n_f`: the index at the blue F line.; `n_c`: the index at the red C line. | The Abbe number, no unit. |
| `gas` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: a constant offset.; `terms`: a list of `[strength, resonance]` pairs. | The refractive index, a number without a unit. |
| `retro` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `c`: 4 coefficients. | The refractive index, a number without a unit. |
| `exotic` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `c`: 6 coefficients. | The refractive index, a number without a unit. |
| `gasDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `retroDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `exoticDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `parseFormula` | `Double` | `text`: the file text. | An entry with the formula number, the range, 17 coefficients, the count and the reference. |
| `parseFormulaF32` | `Float` | `text` | See the KDoc. |
| `parseTabulated` | `Double` | `text`: the file text with rows of three numbers.; `out`: a space for the rows that you give. | The number of rows that it wrote into `out`. |
| `parseTabulatedF32` | `Float` | `text`, `capacity` | See the KDoc. |
| `nkFromPermittivity` | `Double`, `Float`, `Measured` | `eps`: the complex relative permittivity. | A complex number: `n` (real part) and `k` (imaginary part). |
| `permittivityFromNk` | `Double`, `Float`, `Measured` | `n`: the refractive index.; `k`: the extinction coefficient, no unit. | The complex relative permittivity. |
| `absorptionCoefficient` | `Double`, `Float`, `Measured` | `k`: the extinction coefficient, no unit.; `lambda`: the wavelength, in any unit of length. | The absorption per unit of length of the wavelength unit. |
| `photonEnergyEv` | `Double`, `Float`, `Measured` | `lambda_um`: the vacuum wavelength, in micrometres (um). | The energy in eV. |
| `wavelengthUm` | `Double`, `Float`, `Measured` | `energy_ev`: the photon energy, in eV. | The vacuum wavelength in um. |
| `extinctionCoefficient` | `Double`, `Float`, `Measured` | None. | k, no unit. |
| `wavenumberPerCm` | `Double`, `Float`, `Measured` | None. | 1/cm. |
| `wavelengthFromWavenumberUm` | `Double`, `Float`, `Measured` | None. | um. |
| `frequencyThz` | `Double`, `Float`, `Measured` | None. | THz. |
| `wavelengthFromFrequencyUm` | `Double`, `Float`, `Measured` | None. | um. |
| `drude` | `Double`, `Float`, `Measured` | `omega`: the frequency.; `eps_inf`: the permittivity at very high frequency.; `omega_p`: the plasma frequency.; `gamma`: the damping. | The complex relative permittivity. |
| `taucLorentz` | `Double`, `Float`, `Measured` | None. | the real and imaginary parts, the real and imaginary parts of the permittivity. |
| `lorentz` | `Double`, `Float` | `omega`: the frequency.; `eps_inf`: the permittivity at very high frequency.; `oscillators`: rows of `[strength, resonance frequency, damping]`. | The complex relative permittivity. |
| `drudeLorentz` | `Double`, `Float` | `omega`: the frequency.; `omega_p`: the plasma frequency.; `f0`: the strength of the free-electron term.; `gamma0`: the damping of that term.; `oscillators`: rows of `[strength, resonance frequency, damping]`. | The complex relative permittivity. |
| `polynomial` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: a constant offset.; `terms`: a list of `[coefficient, power]` pairs. | The refractive index, a number without a unit. |
| `polynomialDerivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `sellmeier` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: a constant offset, no unit.; `terms`: a list of `[b, c]` pairs. | The refractive index, a number without a unit. |
| `sellmeier2` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: a constant offset, no unit.; `terms`: a list of `[b, c]` pairs. | The refractive index, a number without a unit. |
| `sellmeierDerivatives` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `a`: a constant offset, no unit.; `terms`: a list of `[b, c]` pairs. | Three numbers: the index, its first derivative and its second derivative. |
| `formula4` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `c`: 17 coefficients. | The refractive index, a number without a unit. |
| `formula4Derivatives` | `Double`, `Float` | None. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `evaluate` | `Double`, `Float` | `formula`: the formula number, from 1 to 9.; `coefficients`: the list `C1`, `C2` and so on.; `lambda`: the wavelength of the light, in micrometres (um). | The refractive index, a number without a unit. |
| `material` | `Double` | `index`: the place in the list, from 0 to 12. | The record, or nothing when the place does not exist. |
| `materialF32` | `Float` | `index` | See the KDoc. |
| `find` | `Double` | `name`: the exact name of the record. | The record, or nothing when the name is not in the table. |
| `findF32` | `Float` | `name` | See the KDoc. |
| `refractiveIndex` | `Double`, `Float`, `Measured` | `material`: a record from `find` or `material`.; `lambda_um`: the wavelength, in micrometres (um). | The refractive index, a number without a unit. |
| `interpolateNk` | `Double`, `Float` | `lambda`: the wavelength of the light, in micrometres (um).; `table`: rows of `[wavelength, n, k]`. | A complex number: `n` (the real part) and `k` (the imaginary part). |
| `kkEps1` | `Double`, `Float` | None. | the real part, no unit. |
| `errorKind` | `Double` | `code` | See the KDoc. |
| `errorKindName` | `Double` | `code` | See the KDoc. |
| `version` | `Double` | None. | See the KDoc. |

### brendelBormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

### cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

### conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

### herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

### cauchyDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### conradyDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### herzbergerDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### groupIndex

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

### groupVelocityDispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

### dispersionParameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

### abbeNumber

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

### gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

### retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

### exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

### gasDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### retroDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### exoticDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### parseFormula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

### parseTabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

### nkFromPermittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

### permittivityFromNk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

### absorptionCoefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

### photonEnergyEv

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

### wavelengthUm

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

### extinctionCoefficient

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

### wavenumberPerCm

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

### wavelengthFromWavenumberUm

**In plain words:** Gives the wavelength in um from a wavenumber.

### frequencyThz

**In plain words:** Gives the frequency in THz from a wavelength.

### wavelengthFromFrequencyUm

**In plain words:** Gives the wavelength in um from a frequency.

### drude

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

### taucLorentz

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

### lorentz

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

### drudeLorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

### polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

### polynomialDerivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

### sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

### sellmeierDerivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

### formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

### formula4Derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### evaluate

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

### material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

### find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

### refractiveIndex

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

### interpolateNk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

### kkEps1

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.

Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch

<!-- functions:end -->

## Release notes

No release yet.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
