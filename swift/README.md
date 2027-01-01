# Swift optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This package calculates the refractive index and the permittivity of glass, crystal, gas and metal.
It calls the C library. Use it with Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo. Then add a path dependency on the `swift/` folder.

```sh
cargo build --release --offline --locked -p ricemath-materials-optical-capi
```

In the `Package.swift` file of your program, depend on that folder:

```swift
dependencies: [
    .package(path: "swift"),
],
targets: [
    .executableTarget(
        name: "YourProgram",
        dependencies: [
            .product(name: "RiceMathMaterialsOptical", package: "swift"),
        ]
    ),
]
```

Link the program with `-L` and `-rpath`. Point both at the folder that holds
`libricemath_materials_optical_capi.so`.

## Example

```swift
import Foundation
import RiceMathMaterialsOptical

@main
enum ExampleMain {
    static func main() {
        do {
            guard let silica = try RiceMathMaterialsOptical.find("fused_silica") else {
                print("fused_silica is absent")
                return
            }
            let index = try RiceMathMaterialsOptical.refractiveIndex(silica, 0.5876)
            let line = String(
                format: "n(0.5876 um) = %.6f",
                locale: Locale(identifier: "en_US_POSIX"),
                index)
            print(line)
        } catch {
            print("example failed")
            return
        }
        do {
            _ = try RiceMathMaterialsOptical.photonEnergyEv(-1.0)
            print("expected an error")
        } catch let error as OpticalError {
            let name = RiceMathMaterialsOptical.errorKindName(error.code)
            print("\(name): \(error.field): \(error.reason)")
        } catch {
            print("unexpected error")
        }
        do {
            let sample = Measured<Double>(value: 0.8, stdDev: 0.0001)
            let result = try RiceMathMaterialsOptical.photonEnergyEv(sample)
            let out = result.outputs[0]
            let head = String(
                format: "E(0.8 um) = %.6f eV, stdDev = %.6e, note = %d ",
                locale: Locale(identifier: "en_US_POSIX"),
                out.value, out.stdDev, out.note)
            print(head + out.noteText)
        } catch {
            print("measured call failed")
        }
    }
}
```

Output:

```text
n(0.5876 um) = 1.458462
invalid_input: lambda_um: must be finite and greater than 0
E(0.8 um) = 1.549802 eV, stdDev = 1.937253E-04, note = 0 no warning
```

## Errors

A failed call throws `OpticalError`. Read `kind`, `field` and `reason`.
`kind` is one of `invalidInput`, `noValue`, `nullPointer`, `panic` and `unknownError`.
`code` is the C status code. `field` names the bad input. `reason` explains the failure.
`set` holds presence bits: 1 for expected, 2 for found, 4 for index, 8 for the expected value and 16 for the found value.
Unused numeric fields are zero. The example catches an error and continues.

## A result with a standard deviation

Pass `Measured` values to the same function. The result is a `PropagationResult`.
Each output has `value`, `stdDev`, `gradient`, `note`, `noteText` and `available`.
Read `note` before you use `stdDev`.
A note of 0 means there is no warning. `noteText` is then `no warning`.
Note kind 1 means `near_limit`: the interval of two standard deviations crosses a limit.
Note kind 2 means the standard deviation is not usable, and `available` is false.
The kind is the low byte of `note`. The input position is `note / 256 - 1`.
`noteText` is the text of that note.

## Functions

`Float` inputs and measured inputs share the line of the `Double` function.
The call name in parentheses is the Swift name.

<!-- swift-functions: start -->

| Function | Inputs | Result |
| --- | --- | --- |
| `brendel_bormann` (`brendelBormann`) | - `omega`: the frequency. Finite and greater than 0. - `omega_p`: the plasma frequency. Finite, not negative. - `f0`: the strength of the free-electron term. Finite, not negative. - `gamma0`: the damping of that term. Finite, not negative. - `oscillators`: rows of `[strength, resonance frequency, damping, width]`. The strength is finite. The resonance and the damping are not negative. The width is above 0. | The complex relative permittivity. |
| `cauchy` (`cauchy`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: the constant term. Any finite number. - `terms`: a list of `[coefficient, power]` pairs. Both are finite. | The refractive index, a number without a unit. |
| `conrady` (`conrady`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`, `b`, `c`: the three Conrady numbers. Each is finite. | The refractive index, a number without a unit. |
| `herzberger` (`herzberger`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `c`: 6 coefficients. Each is finite. | The refractive index, a number without a unit. |
| `cauchy_derivatives` (`cauchyDerivatives`) | `lambda` in um, `a`, then the pairs (coefficient, exponent) as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `conrady_derivatives` (`conradyDerivatives`) | `lambda` in um, `a`, `b`, `c`. The C signature is `double lambda, double a, double b, double c, double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `herzberger_derivatives` (`herzbergerDerivatives`) | `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `group_index` (`groupIndex`) | - `lambda`: the wavelength. Finite and greater than 0. - `n`: the refractive index. Finite and greater than 0. - `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit. | The group index, no unit. |
| `group_velocity_dispersion` (`groupVelocityDispersion`) | - `lambda`: the wavelength. Finite and greater than 0. - `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite. | The group velocity dispersion. |
| `dispersion_parameter` (`dispersionParameter`) | - `lambda`: the wavelength. Finite and greater than 0. - `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite. | The dispersion parameter. |
| `abbe_number` (`abbeNumber`) | - `n_d`: the index at the yellow d line. Finite and greater than 0. - `n_f`: the index at the blue F line. Finite and greater than 0. - `n_c`: the index at the red C line. Finite and greater than 0. | The Abbe number, no unit. |
| `gas` (`gas`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: a constant offset. Any finite number. - `terms`: a list of `[strength, resonance]` pairs. Both are finite. | The refractive index, a number without a unit. |
| `retro` (`retro`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `c`: 4 coefficients. Each is finite. | The refractive index, a number without a unit. |
| `exotic` (`exotic`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `c`: 6 coefficients. Each is finite. | The refractive index, a number without a unit. |
| `gas_derivatives` (`gasDerivatives`) | `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `retro_derivatives` (`retroDerivatives`) | `lambda` in um and the 4 coefficients as an array. The C signature is `double lambda, const double (*c)[4], double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `exotic_derivatives` (`exoticDerivatives`) | `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `parse_formula` (`parseFormula`) | - `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers. | An entry with the formula number, the range, 17 coefficients, the count and the reference. |
| `parse_tabulated` (`parseTabulated`) | - `text`: the file text with rows of three numbers. - `out`: a space for the rows that you give. It must be large enough. | The number of rows that it wrote into `out`. |
| `nk_from_permittivity` (`nkFromPermittivity`) | - `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative. | A complex number: `n` (real part) and `k` (imaginary part). |
| `permittivity_from_nk` (`permittivityFromNk`) | - `n`: the refractive index. Finite, not negative. - `k`: the extinction coefficient, no unit. Finite, not negative. | The complex relative permittivity. |
| `absorption_coefficient` (`absorptionCoefficient`) | - `k`: the extinction coefficient, no unit. Finite, not negative. - `lambda`: the wavelength, in any unit of length. Finite and greater than 0. | The absorption per unit of length of the wavelength unit. |
| `photon_energy_ev` (`photonEnergyEv`) | - `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0. | The energy in eV. |
| `wavelength_um` (`wavelengthUm`) | - `energy_ev`: the photon energy, in eV. Finite and greater than 0. | The vacuum wavelength in um. |
| `extinction_coefficient` (`extinctionCoefficient`) | `alpha` in 1/um, `lambda` in um. | k, no unit. |
| `wavenumber_per_cm` (`wavenumberPerCm`) | `lambda_um` in um. | 1/cm. |
| `wavelength_from_wavenumber_um` (`wavelengthFromWavenumberUm`) | `wavenumber_per_cm` in 1/cm. | um. |
| `frequency_thz` (`frequencyThz`) | `lambda_um` in um. | THz. |
| `wavelength_from_frequency_um` (`wavelengthFromFrequencyUm`) | `frequency_thz` in THz. | um. |
| `drude` (`drude`) | - `omega`: the frequency. Finite and greater than 0. - `eps_inf`: the permittivity at very high frequency. Any finite number. - `omega_p`: the plasma frequency. Finite, not negative. - `gamma`: the damping. Finite, not negative. All frequencies use the same unit. | The complex relative permittivity. |
| `tauc_lorentz` (`taucLorentz`) | `energy`, `e0`, `c` and `eg` in eV; `eps_inf` and `a` have no unit. | the real and imaginary parts, the real and imaginary parts of the permittivity. |
| `lorentz` (`lorentz`) | - `omega`: the frequency. Finite and greater than 0. - `eps_inf`: the permittivity at very high frequency. Any finite number. - `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative. | The complex relative permittivity. |
| `drude_lorentz` (`drudeLorentz`) | - `omega`: the frequency. Finite and greater than 0. - `omega_p`: the plasma frequency. Finite, not negative. - `f0`: the strength of the free-electron term. Finite, not negative. - `gamma0`: the damping of that term. Finite, not negative. - `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative. | The complex relative permittivity. |
| `polynomial` (`polynomial`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: a constant offset. Any finite number. - `terms`: a list of `[coefficient, power]` pairs. Both are finite. | The refractive index, a number without a unit. |
| `polynomial_derivatives` (`polynomialDerivatives`) | `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `sellmeier` (`sellmeier`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: a constant offset, no unit. Any finite number. - `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative). | The refractive index, a number without a unit. |
| `sellmeier2` (`sellmeier2`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: a constant offset, no unit. Any finite number. - `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed. | The refractive index, a number without a unit. |
| `sellmeier_derivatives` (`sellmeierDerivatives`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `a`: a constant offset, no unit. Any finite number. - `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative. | Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. |
| `formula4` (`formula4`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative. | The refractive index, a number without a unit. |
| `formula4_derivatives` (`formula4Derivatives`) | `lambda` in um and the 17 coefficients as an array. The C signature is `double lambda, const double (*c)[17], double (*out)[3], RmMaterialsopticalErrorDetail *detail`. | `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2. |
| `evaluate` (`evaluate`) | - `formula`: the formula number, from 1 to 9. - `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0. - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. | The refractive index, a number without a unit. |
| `material` (`material`) | - `index`: the place in the list, from 0 to 12. | The record, or nothing when the place does not exist. |
| `find` (`find`) | - `name`: the exact name of the record. Capital letters and spaces count. | The record, or nothing when the name is not in the table. |
| `refractive_index` (`refractiveIndex`) | - `material`: a record from `find` or `material`. - `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record. | The refractive index, a number without a unit. |
| `interpolate_nk` (`interpolateNk`) | - `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0. - `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table. | A complex number: `n` (the real part) and `k` (the imaginary part). |
| `kk_eps1` (`kkEps1`) | `energy` in eV, `eps_inf`, and a table of pairs (energy in eV, imaginary part) as an array of number and its pair count. | the real part, no unit. |
| `error_kind` (`errorKind`) | `code`, the C status number | the kind in the low byte |
| `error_kind_name` (`errorKindName`) | `code`, the C status number | the name of the kind |
| `version` (`version`) | none | the library version text |
| `note_text` (`noteText`) | `note`, the uncertainty note | the note text |
| `absorption_coefficient_batch` (`absorptionCoefficientBatch`) | `k` and `lambda`, two lists of the same length. `k` is the extinction coefficient. `lambda` is the wavelength. | the absorption per unit of length, one value for each pair |
| `batch_kernel` (`batchKernel`) | none | which code runs the batch functions: scalar, avx2 or neon |
| `photon_energy_ev_batch` (`photonEnergyEvBatch`) | a list of vacuum wavelengths in micrometres (um) | the photon energy in eV, one value for each wavelength |

### absorption_coefficient_batch

**In plain words:** Computes the absorption for each pair of extinction coefficient and wavelength.

### batch_kernel

**In plain words:** Tells you which implementation runs the batch functions.

### photon_energy_ev_batch

**In plain words:** Converts each vacuum wavelength in micrometres to photon energy in eV.

### brendel_bormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

### cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

### conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

### herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

### abbe_number

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

### dispersion_parameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

### group_index

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

### group_velocity_dispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

### exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

### gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

### retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

### evaluate

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

### parse_formula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

### parse_tabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

### find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

### material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

### refractive_index

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

### absorption_coefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

### nk_from_permittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

### permittivity_from_nk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

### photon_energy_ev

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

### wavelength_um

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

### drude

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

### drude_lorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

### lorentz

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

### formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

### polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

### sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

### sellmeier_derivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

### sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

### interpolate_nk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

### cauchy_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### conrady_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### herzberger_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### gas_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### retro_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### exotic_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### extinction_coefficient

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

### wavenumber_per_cm

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

### wavelength_from_wavenumber_um

**In plain words:** Gives the wavelength in um from a wavenumber.

### frequency_thz

**In plain words:** Gives the frequency in THz from a wavelength.

### wavelength_from_frequency_um

**In plain words:** Gives the wavelength in um from a frequency.

### tauc_lorentz

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

### polynomial_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### formula4_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

### kk_eps1

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.
<!-- swift-functions: end -->

## Release notes

This release calls the C library from Swift 6 on Linux. The parts for iPhone and Mac are not in this release.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Deferred C number forms

The C exports ending in `_ratio` or `_i64` are named in
[not-in-this-package.tsv](not-in-this-package.tsv): the forms of this language come with its own task.
The existing `Double` and `Float` overloads remain available.
