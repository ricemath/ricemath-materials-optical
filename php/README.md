# PHP optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

PLACEHOLDER

## Functions

<!-- BEGIN generated: functions -->
| Function | Methods | Inputs and units | Result and unit |
| --- | --- | --- | --- |
| `brendelBormann` | `brendelBormann` `brendelBormannF32` | `omega`: the frequency; `omega_p`: the plasma frequency; `f0`: the strength of the free-electron term; `gamma0`: the damping of that term; `oscillators`: rows of `[strength, resonance frequency, damping, width]` | The complex relative permittivity. |
| `cauchy` | `cauchy` `cauchyF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: the constant term; `terms`: a list of `[coefficient, power]` pairs | The refractive index, a number without a unit. |
| `conrady` | `conrady` `conradyF32` `conradyPropagate` `conradyMeasured` `conradyF32Measured` | `lambda`: the wavelength of the light, in micrometres (um) | The refractive index, a number without a unit. |
| `herzberger` | `herzberger` `herzbergerF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 6 coefficients | The refractive index, a number without a unit. |
| `cauchyDerivatives` | `cauchyDerivatives` `cauchyDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `conradyDerivatives` | `conradyDerivatives` `conradyDerivativesF32` `conradyDerivativesPropagate` `conradyDerivativesMeasured` `conradyDerivativesF32Measured` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `herzbergerDerivatives` | `herzbergerDerivatives` `herzbergerDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `groupIndex` | `groupIndex` `groupIndexF32` `groupIndexPropagate` `groupIndexMeasured` `groupIndexF32Measured` | `lambda`: the wavelength; `n`: the refractive index; `dn_dlambda`: the rate of change of `n` with the wavelength | The group index, no unit. |
| `groupVelocityDispersion` | `groupVelocityDispersion` `groupVelocityDispersionF32` `groupVelocityDispersionPropagate` `groupVelocityDispersionMeasured` `groupVelocityDispersionF32Measured` | `lambda`: the wavelength; `d2n_dlambda2`: the second rate of change of `n` with the wavelength | The group velocity dispersion. |
| `dispersionParameter` | `dispersionParameter` `dispersionParameterF32` `dispersionParameterPropagate` `dispersionParameterMeasured` `dispersionParameterF32Measured` | `lambda`: the wavelength; `d2n_dlambda2`: the second rate of change of `n` with the wavelength | The dispersion parameter. |
| `abbeNumber` | `abbeNumber` `abbeNumberF32` `abbeNumberPropagate` `abbeNumberMeasured` `abbeNumberF32Measured` | `n_d`: the index at the yellow d line; `n_f`: the index at the blue F line; `n_c`: the index at the red C line | The Abbe number, no unit. |
| `gas` | `gas` `gasF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset; `terms`: a list of `[strength, resonance]` pairs | The refractive index, a number without a unit. |
| `retro` | `retro` `retroF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 4 coefficients | The refractive index, a number without a unit. |
| `exotic` | `exotic` `exoticF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 6 coefficients | The refractive index, a number without a unit. |
| `gasDerivatives` | `gasDerivatives` `gasDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `retroDerivatives` | `retroDerivatives` `retroDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `exoticDerivatives` | `exoticDerivatives` `exoticDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `parseFormula` | `parseFormula` `parseFormulaF32` | `text`: the file text | An entry with the formula number, the range, 17 coefficients, the count and the reference. |
| `parseTabulated` | `parseTabulated` `parseTabulatedF32` | `text`: the file text with rows of three numbers; `out`: a space for the rows that you give | The number of rows that it wrote into `out`. |
| `nkFromPermittivity` | `nkFromPermittivity` `nkFromPermittivityF32` `nkFromPermittivityPropagate` `nkFromPermittivityMeasured` `nkFromPermittivityF32Measured` | `eps`: the complex relative permittivity | A complex number: `n` (real part) and `k` (imaginary part). |
| `permittivityFromNk` | `permittivityFromNk` `permittivityFromNkF32` `permittivityFromNkPropagate` `permittivityFromNkMeasured` `permittivityFromNkF32Measured` | `n`: the refractive index; `k`: the extinction coefficient, no unit | The complex relative permittivity. |
| `absorptionCoefficient` | `absorptionCoefficient` `absorptionCoefficientF32` `absorptionCoefficientPropagate` `absorptionCoefficientMeasured` `absorptionCoefficientF32Measured` | `k`: the extinction coefficient, no unit; `lambda`: the wavelength, in any unit of length | The absorption per unit of length of the wavelength unit. |
| `photonEnergyEv` | `photonEnergyEv` `photonEnergyEvF32` `photonEnergyEvPropagate` `photonEnergyEvMeasured` `photonEnergyEvF32Measured` | `lambda_um`: the vacuum wavelength, in micrometres (um) | The energy in eV. |
| `wavelengthUm` | `wavelengthUm` `wavelengthUmF32` `wavelengthUmPropagate` `wavelengthUmMeasured` `wavelengthUmF32Measured` | `energy_ev`: the photon energy, in eV | The vacuum wavelength in um. |
| `extinctionCoefficient` | `extinctionCoefficient` `extinctionCoefficientF32` `extinctionCoefficientPropagate` `extinctionCoefficientMeasured` `extinctionCoefficientF32Measured` | none | k, no unit. |
| `wavenumberPerCm` | `wavenumberPerCm` `wavenumberPerCmF32` `wavenumberPerCmPropagate` `wavenumberPerCmMeasured` `wavenumberPerCmF32Measured` | none | 1/cm. |
| `wavelengthFromWavenumberUm` | `wavelengthFromWavenumberUm` `wavelengthFromWavenumberUmF32` `wavelengthFromWavenumberUmPropagate` `wavelengthFromWavenumberUmMeasured` `wavelengthFromWavenumberUmF32Measured` | none | um. |
| `frequencyThz` | `frequencyThz` `frequencyThzF32` `frequencyThzPropagate` `frequencyThzMeasured` `frequencyThzF32Measured` | none | THz. |
| `wavelengthFromFrequencyUm` | `wavelengthFromFrequencyUm` `wavelengthFromFrequencyUmF32` `wavelengthFromFrequencyUmPropagate` `wavelengthFromFrequencyUmMeasured` `wavelengthFromFrequencyUmF32Measured` | none | um. |
| `drude` | `drude` `drudeF32` `drudePropagate` `drudeMeasured` `drudeF32Measured` | `omega`: the frequency; `eps_inf`: the permittivity at very high frequency; `omega_p`: the plasma frequency; `gamma`: the damping | The complex relative permittivity. |
| `taucLorentz` | `taucLorentz` `taucLorentzF32` `taucLorentzPropagate` `taucLorentzMeasured` `taucLorentzF32Measured` | none | the real and imaginary parts, the real and imaginary parts of the permittivity. |
| `lorentz` | `lorentz` `lorentzF32` | `omega`: the frequency; `eps_inf`: the permittivity at very high frequency; `oscillators`: rows of `[strength, resonance frequency, damping]` | The complex relative permittivity. |
| `drudeLorentz` | `drudeLorentz` `drudeLorentzF32` | `omega`: the frequency; `omega_p`: the plasma frequency; `f0`: the strength of the free-electron term; `gamma0`: the damping of that term; `oscillators`: rows of `[strength, resonance frequency, damping]` | The complex relative permittivity. |
| `polynomial` | `polynomial` `polynomialF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset; `terms`: a list of `[coefficient, power]` pairs | The refractive index, a number without a unit. |
| `polynomialDerivatives` | `polynomialDerivatives` `polynomialDerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `sellmeier` | `sellmeier` `sellmeierF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | The refractive index, a number without a unit. |
| `sellmeier2` | `sellmeier2` `sellmeier2F32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | The refractive index, a number without a unit. |
| `sellmeierDerivatives` | `sellmeierDerivatives` `sellmeierDerivativesF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. |
| `formula4` | `formula4` `formula4F32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 17 coefficients | The refractive index, a number without a unit. |
| `formula4Derivatives` | `formula4Derivatives` `formula4DerivativesF32` | none | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `evaluate` | `evaluate` `evaluateF32` | `formula`: the formula number, from 1 to 9; `coefficients`: the list `C1`, `C2` and so on; `lambda`: the wavelength of the light, in micrometres (um) | The refractive index, a number without a unit. |
| `material` | `material` `materialF32` | `index`: the place in the list, from 0 to 12 | The record, or nothing when the place does not exist. |
| `find` | `find` `findF32` | `name`: the exact name of the record | The record, or nothing when the name is not in the table. |
| `refractiveIndex` | `refractiveIndex` `refractiveIndexF32` `refractiveIndexPropagate` `refractiveIndexMeasured` `refractiveIndexF32Measured` | `material`: a record from `find` or `material`; `lambda_um`: the wavelength, in micrometres (um) | The refractive index, a number without a unit. |
| `interpolateNk` | `interpolateNk` `interpolateNkF32` | `lambda`: the wavelength of the light, in micrometres (um); `table`: rows of `[wavelength, n, k]` | A complex number: `n` (the real part) and `k` (the imaginary part). |
| `kkEps1` | `kkEps1` `kkEps1F32` | none | the real part, no unit. |
| `errorKind` | `errorKind` | code: the number that a failed call returned | The kind, a number. |
| `errorKindName` | `errorKindName` | code: the number that a failed call returned | The name of the kind. |
| `version` | `version` | none | The version text of the C library. |
| `noteText` | `noteText` | note: the note of a measured result | The text of the note. |
| `absorption_coefficient_batch` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `batch_kernel` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `photon_energy_ev_batch` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |

### brendel_bormann
**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

PHP: `MaterialsOptical::brendelBormann`; the `F32` form uses `float`.

### cauchy
**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

PHP: `MaterialsOptical::cauchy`; the `F32` form uses `float`.

### conrady
**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

PHP: `MaterialsOptical::conrady`; the `F32` form uses `float`.

### herzberger
**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

PHP: `MaterialsOptical::herzberger`; the `F32` form uses `float`.

### abbe_number
**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

PHP: `MaterialsOptical::abbeNumber`; the `F32` form uses `float`.

### dispersion_parameter
**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

PHP: `MaterialsOptical::dispersionParameter`; the `F32` form uses `float`.

### group_index
**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

PHP: `MaterialsOptical::groupIndex`; the `F32` form uses `float`.

### group_velocity_dispersion
**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

PHP: `MaterialsOptical::groupVelocityDispersion`; the `F32` form uses `float`.

### exotic
**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

PHP: `MaterialsOptical::exotic`; the `F32` form uses `float`.

### gas
**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

PHP: `MaterialsOptical::gas`; the `F32` form uses `float`.

### retro
**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

PHP: `MaterialsOptical::retro`; the `F32` form uses `float`.

### evaluate
**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

PHP: `MaterialsOptical::evaluate`; the `F32` form uses `float`.

### parse_formula
**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

PHP: `MaterialsOptical::parseFormula`; the `F32` form uses `float`.

### parse_tabulated
**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

PHP: `MaterialsOptical::parseTabulated`; the `F32` form uses `float`.

### find
**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

PHP: `MaterialsOptical::find`; the `F32` form uses `float`.

### material
**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

PHP: `MaterialsOptical::material`; the `F32` form uses `float`.

### refractive_index
**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

PHP: `MaterialsOptical::refractiveIndex`; the `F32` form uses `float`.

### absorption_coefficient
**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

PHP: `MaterialsOptical::absorptionCoefficient`; the `F32` form uses `float`.

### nk_from_permittivity
**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

PHP: `MaterialsOptical::nkFromPermittivity`; the `F32` form uses `float`.

### permittivity_from_nk
**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

PHP: `MaterialsOptical::permittivityFromNk`; the `F32` form uses `float`.

### photon_energy_ev
**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

PHP: `MaterialsOptical::photonEnergyEv`; the `F32` form uses `float`.

### wavelength_um
**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

PHP: `MaterialsOptical::wavelengthUm`; the `F32` form uses `float`.

### drude
**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

PHP: `MaterialsOptical::drude`; the `F32` form uses `float`.

### drude_lorentz
**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

PHP: `MaterialsOptical::drudeLorentz`; the `F32` form uses `float`.

### lorentz
**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

PHP: `MaterialsOptical::lorentz`; the `F32` form uses `float`.

### formula4
**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

PHP: `MaterialsOptical::formula4`; the `F32` form uses `float`.

### polynomial
**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

PHP: `MaterialsOptical::polynomial`; the `F32` form uses `float`.

### sellmeier
**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

PHP: `MaterialsOptical::sellmeier`; the `F32` form uses `float`.

### sellmeier_derivatives
**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

PHP: `MaterialsOptical::sellmeierDerivatives`; the `F32` form uses `float`.

### sellmeier2
**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

PHP: `MaterialsOptical::sellmeier2`; the `F32` form uses `float`.

### interpolate_nk
**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

PHP: `MaterialsOptical::interpolateNk`; the `F32` form uses `float`.

Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch.
<!-- END generated: functions -->

## Release notes

No release yet.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
