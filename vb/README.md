# Visual Basic optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This page is for VB.NET with .NET 10 or newer. Visual Basic calls the C# assembly
`RiceMath.MaterialsOptical`, which calls the C library `ricemath_materials_optical_capi`.
VBA in Office is not covered: see the page [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md).
This page tells you how to use the library from Visual Basic. The C# page,
[C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md), has the same functions.

## Install

Build it from the source. These steps work today. From a copy of the repository:

```sh
cargo build --release -p ricemath-materials-optical-capi
```

Add a project reference to `csharp/src/RiceMath.MaterialsOptical.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="<path of the copy>/csharp/src/RiceMath.MaterialsOptical.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_MATERIALS_OPTICAL_LIB` to the path of the built C library, for example
`<path of the copy>/target/release/libricemath_materials_optical_capi.so`. If the library is not found,
the program stops with a message that names the variable and the file.

## Example

The file `vb/example/Program.vb` is this example:

```vb
Imports System.Globalization
Imports RiceMath.MaterialsOptical

Module Program
    Sub Main()
        Dim silica = Optical.Find("fused_silica")
        Dim n As Double = Optical.RefractiveIndex(silica, 0.5876)
        Console.WriteLine(silica.Name & " at 0.5876 um: n = " & n.ToString("F6", CultureInfo.InvariantCulture))
        Dim energy As Double = Optical.PhotonEnergyEv(0.5876)
        Console.WriteLine("photon energy: " & energy.ToString("F4", CultureInfo.InvariantCulture) & " eV")
        Try
            Optical.PhotonEnergyEv(-1.0)
        Catch e As MaterialsOpticalException
            Console.WriteLine("error kind " & e.Kind.ToString() & ", field " & e.Field & ": " & e.Reason)
        End Try
        Dim measured = Optical.AbsorptionCoefficient(New Measured(0.1, 0.002), New Measured(1.0, 0.01))
        Console.WriteLine("uncertain: " & measured.ToString())
        Console.WriteLine("near a limit: " & Optical.AbsorptionCoefficient(New Measured(0.003, 0.002), New Measured(1.0, 0.01)).ToString())
    End Sub
End Module
```

Output:

```text
fused_silica at 0.5876 um: n = 1.458462
photon energy: 2.1100 eV
error kind InvalidInput, field lambda_um: must be finite and greater than 0
uncertain: 1.2566370614359172 +/- 0.028099258924162908
near a limit: 0.03769911184307752 +/- 0.02513556850308134 (warning: near_limit: k)
```

## Errors

Each function throws one exception class, `MaterialsOpticalException`. Read these properties:

- `Kind`: the error kind, as the enumeration `OpticalErrorKind`.
- `Field`: the name of the faulty argument, for example `lambda_um`.
- `Reason`: the reason in plain words.
- `ParameterPosition`: the zero-based position of the argument in the C signature, or `Nothing`.
- `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`: more detail when the library gives it, otherwise `Nothing`.

Catch it with `Catch e As MaterialsOpticalException`. The program goes on after an error.

## Numbers with an uncertainty

The plain calls do not change. Use this form for inputs that you measured with an error bar. The
[guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md)
explains warnings, correlated inputs and the limits of the method.

Wrap each input in `New Measured(value, stdDev)`, in the order of the plain function, and call the function of
the same name. The result is an `UncertainResult`. Read `Value`, `StdDev` and `Gradient` (the partial
derivatives, one for each input). `Warnings` lists the `near_limit` warnings: a warning says that an input is
close to a limit of the function, so the standard deviation may be too small. `ToString()` shows the result
and its warning. A `stdDev` that is negative, infinite or not a number throws `MaterialsOpticalException`
with the kind `StdDev` and the field `std_dev`.

| Plain call | Call with measured inputs |
| --- | --- |
| `Optical.AbsorptionCoefficient(0.1, 1.0)` | `Optical.AbsorptionCoefficient(New Measured(0.1, 0.002), New Measured(1.0, 0.01))` |

## Table of functions

| Function | What it does |
| --- | --- |
| `Optical.BrendelBormann` | Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. |
| `Optical.Cauchy` | Tells you the refractive index from a Cauchy power series. |
| `Optical.Conrady` | Tells you the refractive index from the three Conrady numbers of a glass. |
| `Optical.Herzberger` | Tells you the refractive index from the six Herzberger numbers. |
| `Optical.CauchyDerivatives` | See the function of the same name in the C page. |
| `Optical.ConradyDerivatives` | See the function of the same name in the C page. |
| `Optical.HerzbergerDerivatives` | See the function of the same name in the C page. |
| `Optical.GroupIndex` | Tells you how fast a pulse of light travels in a material, as an index. |
| `Optical.GroupVelocityDispersion` | Tells you how much a pulse of light spreads out as it travels in a material. |
| `Optical.DispersionParameter` | Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number). |
| `Optical.AbbeNumber` | Tells you how strongly a glass spreads colours. |
| `Optical.Gas` | Tells you the refractive index of a gas at one wavelength. |
| `Optical.Retro` | Tells you the refractive index for formula 8 of the database. |
| `Optical.Exotic` | Tells you the refractive index for formula 9 of the database. |
| `Optical.GasDerivatives` | See the function of the same name in the C page. |
| `Optical.RetroDerivatives` | See the function of the same name in the C page. |
| `Optical.ExoticDerivatives` | See the function of the same name in the C page. |
| `Optical.ParseFormula` | Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. |
| `Optical.ParseTabulated` | Reads the text of a data file that holds a table of wavelength, `n` and `k`. |
| `Optical.NkFromPermittivity` | Turns a relative permittivity into the refractive index `n` and the absorption number `k`. |
| `Optical.PermittivityFromNk` | Turns a refractive index `n` and an absorption number `k` into a relative permittivity. |
| `Optical.AbsorptionCoefficient` | Tells you how fast light fades inside a material, per unit of length. |
| `Optical.PhotonEnergyEv` | Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength. |
| `Optical.WavelengthUm` | Tells you the wavelength of light in micrometres (um), when you know the photon energy. |
| `Optical.ExtinctionCoefficient` | See the function of the same name in the C page. |
| `Optical.WavenumberPerCm` | See the function of the same name in the C page. |
| `Optical.WavelengthFromWavenumberUm` | See the function of the same name in the C page. |
| `Optical.FrequencyThz` | See the function of the same name in the C page. |
| `Optical.WavelengthFromFrequencyUm` | See the function of the same name in the C page. |
| `Optical.Drude` | Tells you how a metal answers light of one frequency, in the Drude model. |
| `Optical.TaucLorentz` | See the function of the same name in the C page. |
| `Optical.Lorentz` | Tells you how a material with bound electrons answers light of one frequency. |
| `Optical.DrudeLorentz` | Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. |
| `Optical.Polynomial` | Tells you the refractive index when the material is given as a power series. |
| `Optical.PolynomialDerivatives` | See the function of the same name in the C page. |
| `Optical.Sellmeier` | Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. |
| `Optical.Sellmeier2` | Tells you the refractive index at one wavelength for the second Sellmeier form. |
| `Optical.SellmeierDerivatives` | Tells you the refractive index and how fast it changes with the wavelength, in one call. |
| `Optical.Formula4` | Tells you the refractive index for formula 4 of the database. |
| `Optical.Formula4Derivatives` | See the function of the same name in the C page. |
| `Optical.Evaluate` | Tells you the refractive index for any of the nine database formulas, when you know the formula number. |
| `Optical.Material` | Gives you one of the 13 built-in material records by its place in the list. |
| `Optical.Find` | Gives you a built-in material record by its name. |
| `Optical.RefractiveIndex` | Tells you the refractive index of a built-in material at one wavelength. |
| `Optical.InterpolateNk` | Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. |
| `Optical.KkEps1` | See the function of the same name in the C page. |
| `Optical.ErrorKind` | Gives the error kind of an encoded status code of the C library. |
| `Optical.ErrorKindName` | Gives the C name of the error kind of an encoded status code. |
| `Optical.Version` | Gives the version of the C library as text. |

Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel

## Functions

Each function is a `Shared` method of the class `Optical`. The argument types and the result type are the types of the C# page: `Double` and `Single`, an array of numbers where the C# page has a span, and a structure with the fields `Re` and `Im` for a complex result.

### BrendelBormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping, width]`. The strength is finite. The resonance and the damping are not negative. The width is above 0.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### Cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

### Conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

### Herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

### CauchyDerivatives

**In plain words:** See the function of the same name in the C page.

### ConradyDerivatives

**In plain words:** See the function of the same name in the C page.

### HerzbergerDerivatives

**In plain words:** See the function of the same name in the C page.

### GroupIndex

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### GroupVelocityDispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

### DispersionParameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

### AbbeNumber

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

### Gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

### Retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

### Exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

### GasDerivatives

**In plain words:** See the function of the same name in the C page.

### RetroDerivatives

**In plain words:** See the function of the same name in the C page.

### ExoticDerivatives

**In plain words:** See the function of the same name in the C page.

### ParseFormula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

### ParseTabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

### NkFromPermittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

### PermittivityFromNk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### AbsorptionCoefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### PhotonEnergyEv

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

### WavelengthUm

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

### ExtinctionCoefficient

**In plain words:** See the function of the same name in the C page.

### WavenumberPerCm

**In plain words:** See the function of the same name in the C page.

### WavelengthFromWavenumberUm

**In plain words:** See the function of the same name in the C page.

### FrequencyThz

**In plain words:** See the function of the same name in the C page.

### WavelengthFromFrequencyUm

**In plain words:** See the function of the same name in the C page.

### Drude

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

### TaucLorentz

**In plain words:** See the function of the same name in the C page.

### Lorentz

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### DrudeLorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### Polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

### PolynomialDerivatives

**In plain words:** See the function of the same name in the C page.

### Sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

### Sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

### SellmeierDerivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

### Formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

### Formula4Derivatives

**In plain words:** See the function of the same name in the C page.

### Evaluate

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

### Material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

### Find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

### RefractiveIndex

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

### InterpolateNk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

### KkEps1

**In plain words:** See the function of the same name in the C page.

### ErrorKind

C# method:

```csharp
Optical.OpticalErrorKind ErrorKind(int code)
```

**In plain words:** Gives the error kind of an encoded status code of the C library.

### ErrorKindName

C# method:

```csharp
Optical.string ErrorKindName(int code)
```

**In plain words:** Gives the C name of the error kind of an encoded status code.

### Version

C# method:

```csharp
Optical.string Version()
```

**In plain words:** Gives the version of the C library as text.

## Release notes

No release yet.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
