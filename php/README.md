# PHP optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates the refractive index and the permittivity of glass, crystal, gas and metal.
It calls the C library of this project with the FFI extension of PHP. It needs PHP 8.2 or later
and no other PHP package. Use a 64-bit operating system.

## Install

The package is not on Packagist. Install it from the sources in 3 steps.

1. Copy the `php/` folder of the repository into your project.
2. Build the C library with cargo, from a copy of the repository:

   ```sh
   cargo build --release -p ricemath-materials-optical-capi
   ```

   This makes `target/release/libricemath_materials_optical_capi.so`. On macOS the file ends in
   `.dylib`. On Windows it is `ricemath_materials_optical_capi.dll`.
3. Add the folder as a Composer path repository, then require the package:

   ```json
   {
       "repositories": [{"type": "path", "url": "php"}],
       "require": {"ricemath/materials-optical": "*"}
   }
   ```

   Then run `composer update`. The package name is `ricemath/materials-optical`.

The package finds the C library in this order:

1. The environment variable `RICEMATH_MATERIALS_OPTICAL_LIB`. Set it to the full path of the file.
2. The folder `php/lib/` of the package.
3. The system search for the library file name.

When no place works, the exception lists each place that the loader tried.

### The FFI setting and a web server

The PHP extension `ffi` must be on. For the command line, `ffi.enable` can be `1` or
`true`. The default value `preload` allows FFI on the command line only. A web server (FPM or
Apache) must not run user code with FFI when `ffi.enable` is `preload`. Use one of these ways:

- Set `ffi.enable=1` in `php.ini`. Do this only when no user can upload PHP code to the server.
- Keep `ffi.enable=preload` and add a preload script with `opcache.preload`. The script
  loads the package one time with `FFI::load` or `FFI::scope`. It runs when the server starts.
  Call `MaterialsOptical` methods from the pages of the server after that.

The code needs no other change. It runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and prints
no message.

## Example

Save this as `example.php` in your project:

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\MaterialsOptical\MaterialsOptical;
use RiceMath\MaterialsOptical\Measured;
use RiceMath\MaterialsOptical\OpticalException;

$silica = MaterialsOptical::find('fused_silica');
printf("n(0.5876 um) = %.6f\n", MaterialsOptical::refractiveIndex($silica, 0.5876));

$energy = MaterialsOptical::photonEnergyEvMeasured(new Measured(0.8, 0.0001));
printf("E = %.6f eV +- %.6f eV, note %d\n", $energy->value, $energy->stdDev, $energy->note);

try {
    MaterialsOptical::photonEnergyEv(-1.0);
} catch (OpticalException $error) {
    echo $error->kind->name, ': ', $error->field, ': ', $error->reason, "\n";
}
```

Run it with the library path:

```sh
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" php -d ffi.enable=1 example.php
```

Output:

```text
n(0.5876 um) = 1.458462
E = 1.549802 eV +- 0.000194 eV, note 0
InvalidInput: lambda_um: must be finite and greater than 0
```

## Errors

A failed call throws `OpticalException`. Its property `kind` is a value of the enum `ErrorKind`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. The property `field` names
the input that broke a rule. The property `reason` says why. The other properties are the fields of
the C error detail: `detailCode`, `set`, `expected`, `found`, `index`, `expectedValue` and
`foundValue`. The bits of `set` tell which of them hold a value: 1 for `expected`, 2 for `found`,
4 for `index`, 8 for `expectedValue` and 16 for `foundValue`. An unused number is 0.
A list with a wrong shape (a row of the wrong width) throws the same exception, with the kind
`InvalidInput`, before the C call. A call that fails gives no result.

## Results with a standard deviation

A method with the ending `Measured` takes `Measured` inputs. A `Measured` has a `value` and a
`stdDev`, a standard deviation that is finite and not negative. It gives a `MeasuredOut` with
`value`, `stdDev` and `note`. A function with more than one result gives
`MeasuredComplexOut` (`re` and `im`) or `MeasuredDerivativesOut` (`n`, `dn` and `d2n`),
and each part is a `MeasuredOut`.

Read `note` before you use `stdDev`. The value 0 means no warning. Any other value qualifies
the standard deviation. The kind is `note & 255`: 1 means near limit (the interval of two standard
deviations crosses a limit), and 2 means unavailable (`stdDev` is not a usable number). The next
bits hold the position of the input, counted from 1. `noteText()` gives the text of the note, and
`isClean()` tells if the note is 0.

A method with the ending `Propagate` takes lists of values and of standard deviations, an optional
correlation matrix (a list of rows) and the flag `gradient`. It gives a `Propagation` with the lists
`values`, `stdDevs` and `notes` and, when you ask for it, the `gradient` (one row for each result).
The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md)
explains the limits of the method.

## Names and types

Call static methods on `RiceMath\MaterialsOptical\MaterialsOptical`. A PHP method has the name of the
C function in lowerCamelCase. The ending `F32` is the `float` form: it calls the C function with
the ending `_f32`. The ending `Measured` is the form with a standard deviation. The ending
`Propagate` is the form with a correlation matrix. A list of rows is a list of lists, for example
`[[0.5, 0.01]]`. `Complex` has `re` and `im`. `find` and `material` give `null` when the record is
not there. The classes of the results are `readonly`.

## Functions

The table has one line for each function. The plain form, the `F32` form, the `Measured` form and the
`Propagate` form share the line. Units: wavelengths in um, energies in eV, wavenumbers in 1/cm,
frequencies in THz.

<!-- BEGIN generated: functions -->
| Function | Methods | Inputs and units | Result and unit |
| --- | --- | --- | --- |
| `brendelBormann` | `brendelBormann` `brendelBormannF32` | `omega`: the frequency; `omega_p`: the plasma frequency; `f0`: the strength of the free-electron term; `gamma0`: the damping of that term; `oscillators`: rows of `[strength, resonance frequency, damping, width]` | The complex relative permittivity. |
| `cauchy` | `cauchy` `cauchyF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: the constant term; `terms`: a list of `[coefficient, power]` pairs | The refractive index, a number without a unit. |
| `conrady` | `conrady` `conradyF32` `conradyPropagate` `conradyMeasured` `conradyF32Measured` | `lambda`: the wavelength of the light, in micrometres (um); `a`, `b`, `c`: the three Conrady numbers | The refractive index, a number without a unit. |
| `herzberger` | `herzberger` `herzbergerF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 6 coefficients | The refractive index, a number without a unit. |
| `cauchyDerivatives` | `cauchyDerivatives` `cauchyDerivativesF32` | `lambda` in um, `a`, then the pairs (coefficient, exponent) as an array and its length | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `conradyDerivatives` | `conradyDerivatives` `conradyDerivativesF32` `conradyDerivativesPropagate` `conradyDerivativesMeasured` `conradyDerivativesF32Measured` | `lambda` in um, `a`, `b`, `c` | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `herzbergerDerivatives` | `herzbergerDerivatives` `herzbergerDerivativesF32` | `lambda` in um and the 6 coefficients as an array | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `groupIndex` | `groupIndex` `groupIndexF32` `groupIndexPropagate` `groupIndexMeasured` `groupIndexF32Measured` | `lambda`: the wavelength; `n`: the refractive index; `dn_dlambda`: the rate of change of `n` with the wavelength | The group index, no unit. |
| `groupVelocityDispersion` | `groupVelocityDispersion` `groupVelocityDispersionF32` `groupVelocityDispersionPropagate` `groupVelocityDispersionMeasured` `groupVelocityDispersionF32Measured` | `lambda`: the wavelength; `d2n_dlambda2`: the second rate of change of `n` with the wavelength | The group velocity dispersion. |
| `dispersionParameter` | `dispersionParameter` `dispersionParameterF32` `dispersionParameterPropagate` `dispersionParameterMeasured` `dispersionParameterF32Measured` | `lambda`: the wavelength; `d2n_dlambda2`: the second rate of change of `n` with the wavelength | The dispersion parameter. |
| `abbeNumber` | `abbeNumber` `abbeNumberF32` `abbeNumberPropagate` `abbeNumberMeasured` `abbeNumberF32Measured` | `n_d`: the index at the yellow d line; `n_f`: the index at the blue F line; `n_c`: the index at the red C line | The Abbe number, no unit. |
| `gas` | `gas` `gasF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset; `terms`: a list of `[strength, resonance]` pairs | The refractive index, a number without a unit. |
| `retro` | `retro` `retroF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 4 coefficients | The refractive index, a number without a unit. |
| `exotic` | `exotic` `exoticF32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 6 coefficients | The refractive index, a number without a unit. |
| `gasDerivatives` | `gasDerivatives` `gasDerivativesF32` | `lambda` in um, `a`, then the pairs as an array and its length | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `retroDerivatives` | `retroDerivatives` `retroDerivativesF32` | `lambda` in um and the 4 coefficients as an array | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `exoticDerivatives` | `exoticDerivatives` `exoticDerivativesF32` | `lambda` in um and the 6 coefficients as an array | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `parseFormula` | `parseFormula` `parseFormulaF32` | `text`: the file text | An entry with the formula number, the range, 17 coefficients, the count and the reference. |
| `parseTabulated` | `parseTabulated` `parseTabulatedF32` | `text`: the file text with rows of three numbers; `out`: a space for the rows that you give | The number of rows that it wrote into `out`. |
| `nkFromPermittivity` | `nkFromPermittivity` `nkFromPermittivityF32` `nkFromPermittivityPropagate` `nkFromPermittivityMeasured` `nkFromPermittivityF32Measured` | `eps`: the complex relative permittivity | A complex number: `n` (real part) and `k` (imaginary part). |
| `permittivityFromNk` | `permittivityFromNk` `permittivityFromNkF32` `permittivityFromNkPropagate` `permittivityFromNkMeasured` `permittivityFromNkF32Measured` | `n`: the refractive index; `k`: the extinction coefficient, no unit | The complex relative permittivity. |
| `absorptionCoefficient` | `absorptionCoefficient` `absorptionCoefficientF32` `absorptionCoefficientPropagate` `absorptionCoefficientMeasured` `absorptionCoefficientF32Measured` | `k`: the extinction coefficient, no unit; `lambda`: the wavelength, in any unit of length | The absorption per unit of length of the wavelength unit. |
| `photonEnergyEv` | `photonEnergyEv` `photonEnergyEvF32` `photonEnergyEvPropagate` `photonEnergyEvMeasured` `photonEnergyEvF32Measured` | `lambda_um`: the vacuum wavelength, in micrometres (um) | The energy in eV. |
| `wavelengthUm` | `wavelengthUm` `wavelengthUmF32` `wavelengthUmPropagate` `wavelengthUmMeasured` `wavelengthUmF32Measured` | `energy_ev`: the photon energy, in eV | The vacuum wavelength in um. |
| `extinctionCoefficient` | `extinctionCoefficient` `extinctionCoefficientF32` `extinctionCoefficientPropagate` `extinctionCoefficientMeasured` `extinctionCoefficientF32Measured` | `alpha` in 1/um, `lambda` in um | k, no unit. |
| `wavenumberPerCm` | `wavenumberPerCm` `wavenumberPerCmF32` `wavenumberPerCmPropagate` `wavenumberPerCmMeasured` `wavenumberPerCmF32Measured` | `lambda_um` in um | 1/cm. |
| `wavelengthFromWavenumberUm` | `wavelengthFromWavenumberUm` `wavelengthFromWavenumberUmF32` `wavelengthFromWavenumberUmPropagate` `wavelengthFromWavenumberUmMeasured` `wavelengthFromWavenumberUmF32Measured` | `wavenumber_per_cm` in 1/cm | um. |
| `frequencyThz` | `frequencyThz` `frequencyThzF32` `frequencyThzPropagate` `frequencyThzMeasured` `frequencyThzF32Measured` | `lambda_um` in um | THz. |
| `wavelengthFromFrequencyUm` | `wavelengthFromFrequencyUm` `wavelengthFromFrequencyUmF32` `wavelengthFromFrequencyUmPropagate` `wavelengthFromFrequencyUmMeasured` `wavelengthFromFrequencyUmF32Measured` | `frequency_thz` in THz | um. |
| `drude` | `drude` `drudeF32` `drudePropagate` `drudeMeasured` `drudeF32Measured` | `omega`: the frequency; `eps_inf`: the permittivity at very high frequency; `omega_p`: the plasma frequency; `gamma`: the damping | The complex relative permittivity. |
| `taucLorentz` | `taucLorentz` `taucLorentzF32` `taucLorentzPropagate` `taucLorentzMeasured` `taucLorentzF32Measured` | `energy`, `e0`, `c` and `eg` in eV; `eps_inf` and `a` have no unit | the real and imaginary parts, the real and imaginary parts of the permittivity. |
| `lorentz` | `lorentz` `lorentzF32` | `omega`: the frequency; `eps_inf`: the permittivity at very high frequency; `oscillators`: rows of `[strength, resonance frequency, damping]` | The complex relative permittivity. |
| `drudeLorentz` | `drudeLorentz` `drudeLorentzF32` | `omega`: the frequency; `omega_p`: the plasma frequency; `f0`: the strength of the free-electron term; `gamma0`: the damping of that term; `oscillators`: rows of `[strength, resonance frequency, damping]` | The complex relative permittivity. |
| `polynomial` | `polynomial` `polynomialF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset; `terms`: a list of `[coefficient, power]` pairs | The refractive index, a number without a unit. |
| `polynomialDerivatives` | `polynomialDerivatives` `polynomialDerivativesF32` | `lambda` in um, `a`, then the pairs as an array and its length | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `sellmeier` | `sellmeier` `sellmeierF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | The refractive index, a number without a unit. |
| `sellmeier2` | `sellmeier2` `sellmeier2F32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | The refractive index, a number without a unit. |
| `sellmeierDerivatives` | `sellmeierDerivatives` `sellmeierDerivativesF32` | `lambda`: the wavelength of the light, in micrometres (um); `a`: a constant offset, no unit; `terms`: a list of `[b, c]` pairs | Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. |
| `formula4` | `formula4` `formula4F32` | `lambda`: the wavelength of the light, in micrometres (um); `c`: 17 coefficients | The refractive index, a number without a unit. |
| `formula4Derivatives` | `formula4Derivatives` `formula4DerivativesF32` | `lambda` in um and the 17 coefficients as an array | an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `evaluate` | `evaluate` `evaluateF32` | `formula`: the formula number, from 1 to 9; `coefficients`: the list `C1`, `C2` and so on; `lambda`: the wavelength of the light, in micrometres (um) | The refractive index, a number without a unit. |
| `material` | `material` `materialF32` | `index`: the place in the list, from 0 to 12 | The record, or nothing when the place does not exist. |
| `find` | `find` `findF32` | `name`: the exact name of the record | The record, or nothing when the name is not in the table. |
| `refractiveIndex` | `refractiveIndex` `refractiveIndexF32` `refractiveIndexPropagate` `refractiveIndexMeasured` `refractiveIndexF32Measured` | `material`: a record from `find` or `material`; `lambda_um`: the wavelength, in micrometres (um) | The refractive index, a number without a unit. |
| `interpolateNk` | `interpolateNk` `interpolateNkF32` | `lambda`: the wavelength of the light, in micrometres (um); `table`: rows of `[wavelength, n, k]` | A complex number: `n` (the real part) and `k` (the imaginary part). |
| `kkEps1` | `kkEps1` `kkEps1F32` | `energy` in eV, `eps_inf`, and a table of pairs (energy in eV, imaginary part) as an array of number and its pair count | the real part, no unit. |
| `errorKind` | `errorKind` | code: the number that a failed call returned | The kind, a number. |
| `errorKindName` | `errorKindName` | code: the number that a failed call returned | The name of the kind. |
| `version` | `version` | none | The version text of the C library. |
| `noteText` | `noteText` | note: the note of a measured result | The text of the note. |
| `absorption_coefficient_batch` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `batch_kernel` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `photon_energy_ev_batch` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `brendel_bormann_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `cauchy_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `conrady_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `herzberger_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `abbe_number_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `dispersion_parameter_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `group_velocity_dispersion_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `exotic_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `gas_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `retro_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `evaluate_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `refractive_index_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `absorption_coefficient_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `permittivity_from_nk_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `photon_energy_ev_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `wavelength_um_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `drude_lorentz_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `drude_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `lorentz_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `formula4_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `polynomial_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `sellmeier_derivatives_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `sellmeier_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `sellmeier2_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |
| `interpolate_nk_ratio` | not in this package | see functions.md | The C library has no export for this function. It is not in this package. |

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

Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch, brendel_bormann_ratio, cauchy_ratio, conrady_ratio, herzberger_ratio, abbe_number_ratio, dispersion_parameter_ratio, group_velocity_dispersion_ratio, exotic_ratio, gas_ratio, retro_ratio, evaluate_ratio, refractive_index_ratio, absorption_coefficient_ratio, permittivity_from_nk_ratio, photon_energy_ev_ratio, wavelength_um_ratio, drude_lorentz_ratio, drude_ratio, lorentz_ratio, formula4_ratio, polynomial_ratio, sellmeier_derivatives_ratio, sellmeier_ratio, sellmeier2_ratio, interpolate_nk_ratio.
<!-- END generated: functions -->

## Release notes

No release yet.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
