# C# and .NET optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates the refractive index and permittivity of glass, crystal, gas and metal.
Use .NET 10 or later. The assembly `RiceMath.MaterialsOptical` calls the C library
`ricemath_materials_optical_capi` through source-generated P/Invoke. It needs no third-party package.
Use a 64-bit operating system. F# and Visual Basic call the same assembly.

## Install

```sh
dotnet add package RiceMath.MaterialsOptical --version 0.1.2
```

If the registry does not have this version, build it from the source:

From a copy of the repository:

```sh
cargo build --release -p ricemath-materials-optical-capi
dotnet build csharp/src/RiceMath.MaterialsOptical.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.MaterialsOptical.csproj
```

Set the environment variable `RICEMATH_MATERIALS_OPTICAL_LIB` to the path of the C library that
`cargo build` made in `target/release/`. Use the manual steps below for the file names.

The package has the C library for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and
win-x64. It has no library for win-arm64, because the release workflows do not build that platform. On
win-arm64, build the C library yourself and use the manual steps below.

Manual install, without the package:

1. Build or download the C library file for your system:
   `libricemath_materials_optical_capi.so` (Linux), `libricemath_materials_optical_capi.dylib` (macOS)
   or `ricemath_materials_optical_capi.dll` (Windows).
2. Add the assembly to your project with a project reference or a reference to
   `RiceMath.MaterialsOptical.dll`.
3. Tell the assembly where the C library is. It looks in this order:
   the file named by the environment variable `RICEMATH_MATERIALS_OPTICAL_LIB`; then
   `runtimes/<system>-<cpu>/native/` next to your program (for example `runtimes/linux-x64/native/`);
   then the system library search path.

When no file is found, the error message names the variable and the file name that it expects.

## Example

This program finds fused silica, reads its index at 0.5876 um, gets a photon energy
and then shows an error.

```csharp
using System.Globalization;
using RiceMath.MaterialsOptical;

var silica = Optical.Find("fused_silica") ?? throw new InvalidOperationException("no fused_silica");
double n = Optical.RefractiveIndex(silica, 0.5876);
Console.WriteLine($"{silica.Name} at 0.5876 um: n = {n.ToString("F6", CultureInfo.InvariantCulture)}");
double energy = Optical.PhotonEnergyEv(0.5876);
Console.WriteLine($"photon energy: {energy.ToString("F4", CultureInfo.InvariantCulture)} eV");
try
{
    _ = Optical.PhotonEnergyEv(-1.0);
}
catch (MaterialsOpticalException e)
{
    Console.WriteLine($"error kind {e.Kind}, field {e.Field}: {e.Reason}");
}
```

Output:

```text
fused_silica at 0.5876 um: n = 1.458462
photon energy: 2.1100 eV
error kind InvalidInput, field lambda_um: must be finite and greater than 0
```

## F# example

```fsharp
open RiceMath.MaterialsOptical

let silica = Optical.Find("fused_silica")
printfn "%s" silica.Value.Name
printfn "%.6f" (Optical.RefractiveIndex(silica.Value, 0.5876))
```

Prints `fused_silica` and `1.458462`.

## Visual Basic example

```vb
Imports RiceMath.MaterialsOptical

Module Program
    Sub Main()
        Dim silica = Optical.Find("fused_silica")
        Console.WriteLine(silica.Name)
        Console.WriteLine(Optical.RefractiveIndex(silica, 0.5876).ToString("F6", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Prints `fused_silica` and `1.458462`.

## Errors

Each function throws one exception class, `MaterialsOpticalException`. Read these properties:

- `Kind`: the error kind, as the enum `OpticalErrorKind` (`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `Unknown`).
- `Field`: the name of the faulty argument, for example `lambda_um`.
- `Reason`: the reason in plain words.
- `ParameterPosition`: the zero-based position of the argument in the C signature, or null.
- `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`: more detail when the C library gives it, otherwise null.

The C status code never reaches your code as a number. A slice with a wrong length also throws
`InvalidInput` and names the slice. The process goes on after an error.

## How the functions map to the C library

- Each function of the C header has a static method of the class `Optical`, in PascalCase.
  The name `rm_materialsoptical_sellmeier` becomes `Optical.Sellmeier`.
- The `double` form and the `float` form (`_f32` in C) share one name and differ by their argument types.
  Write a `double` literal such as `0.5`, not `1`, so that C# picks the form that you mean.
  Where the arguments cannot tell the two forms apart, the single-precision method ends in `F32`:
  `ParseFormulaF32`, `ParseTabulatedF32`, `MaterialF32` and `FindF32`.
- A list of pairs, triples or coefficients is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`,
  with the rows one after another.
- A result with more than one number is a `readonly record struct`: `ComplexNumber`, `Derivatives`,
  `NkRow` and `FormulaEntry`, each with an `F32` twin.
- Functions that cannot be called this way: none. The C header has no function that takes a callback,
  so the library has no delegate. Every function of the header has a method.

Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel

## Numbers with an uncertainty

The plain calls above do not change. They take `double` or `float` values and return the same type, with
the same bits and the same errors as before. This section is for inputs that you measured with an error
bar. The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md)
explains warnings, correlated inputs and the limits of the method.

Wrap each input in `Measured(value, stdDev)`, in the order of the plain function, and call the method of
the same name. Use `Measured.Exact(x)` for an input without an error bar. The result is an
`UncertainResult`. Each output has `Value` (the bits of the plain result), `StdDev` and `Gradient`.
`Warnings` lists the `near_limit` warnings; `ToString()` shows them. An output that is unavailable has
`IsAvailable` false, and reading it throws `MaterialsOpticalException` (kind `Unavailable`) with the reason.
A `stdDev` that is negative, infinite or NaN throws the same exception class with kind `StdDev`.

| Plain call | Call with measured inputs |
| --- | --- |
| `Optical.AbsorptionCoefficient(0.1, 1.0)` | `Optical.AbsorptionCoefficient(new Measured(0.1, 0.002), new Measured(1.0, 0.01))` |

```csharp
double plain = Optical.AbsorptionCoefficient(0.1, 1.0);
var measured = Optical.AbsorptionCoefficient(new Measured(0.1, 0.002), new Measured(1.0, 0.01));
Console.WriteLine($"plain: {plain.ToString("R", CultureInfo.InvariantCulture)}");
Console.WriteLine($"uncertain: {measured}");
Console.WriteLine($"gradient: {string.Join(", ", measured.Gradient.Select(g => g.ToString("R", CultureInfo.InvariantCulture)))}");
Console.WriteLine($"near a limit: {Optical.AbsorptionCoefficient(new Measured(0.003, 0.002), new Measured(1.0, 0.01))}");
try
{
    _ = new Measured(1.0, -0.5);
}
catch (MaterialsOpticalException e)
{
    Console.WriteLine($"error kind {e.Kind}, field {e.Field}: {e.Reason}");
}
```

Output (a warning is part of the text):

```text
plain: 1.2566370614359172
uncertain: 1.2566370614359172 +/- 0.028099258924162908
gradient: 12.566370614359172, -1.2566370614359172
near a limit: 0.03769911184307752 +/- 0.02513556850308134 (warning: near_limit: k)
error kind StdDev, field std_dev: must be finite and not negative
```

The method `AbsorptionCoefficientPropagate(value, stdDev, corr)` (the name of each function, then
`Propagate`) is the lower-level form. It takes `ReadOnlySpan<double>` for the values, the standard
deviations and an optional row-major correlation matrix. It calls the C function that ends in `_propagate`.
The same methods exist for each function of the in-scope list, and `RefractiveIndex` takes the material
first.

## Functions

### BrendelBormann

C# methods:

```csharp
Optical.ComplexNumber BrendelBormann(double omega, double omegaP, double f0, double gamma0, ReadOnlySpan<double> oscillators)
Optical.ComplexNumberF32 BrendelBormann(float omega, float omegaP, float f0, float gamma0, ReadOnlySpan<float> oscillators)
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

### Cauchy

C# methods:

```csharp
Optical.double Cauchy(double lambda, double a, ReadOnlySpan<double> terms)
Optical.float Cauchy(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

### Conrady

C# methods:

```csharp
Optical.double Conrady(double lambda, double a, double b, double c)
Optical.float Conrady(float lambda, float a, float b, float c)
```

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

### Herzberger

C# methods:

```csharp
Optical.double Herzberger(double lambda, ReadOnlySpan<double> c)
Optical.float Herzberger(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

### CauchyDerivatives

C# methods:

```csharp
Optical.Derivatives CauchyDerivatives(double lambda, double a, ReadOnlySpan<double> terms)
Optical.DerivativesF32 CauchyDerivatives(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** See the function of the same name in the C page.

### ConradyDerivatives

C# methods:

```csharp
Optical.Derivatives ConradyDerivatives(double lambda, double a, double b, double c)
Optical.DerivativesF32 ConradyDerivatives(float lambda, float a, float b, float c)
```

**In plain words:** See the function of the same name in the C page.

### HerzbergerDerivatives

C# methods:

```csharp
Optical.Derivatives HerzbergerDerivatives(double lambda, ReadOnlySpan<double> c)
Optical.DerivativesF32 HerzbergerDerivatives(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** See the function of the same name in the C page.

### GroupIndex

C# methods:

```csharp
Optical.double GroupIndex(double lambda, double n, double dnDlambda)
Optical.float GroupIndex(float lambda, float n, float dnDlambda)
```

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### GroupVelocityDispersion

C# methods:

```csharp
Optical.double GroupVelocityDispersion(double lambda, double d2nDlambda2)
Optical.float GroupVelocityDispersion(float lambda, float d2nDlambda2)
```

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

### DispersionParameter

C# methods:

```csharp
Optical.double DispersionParameter(double lambda, double d2nDlambda2)
Optical.float DispersionParameter(float lambda, float d2nDlambda2)
```

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

### AbbeNumber

C# methods:

```csharp
Optical.double AbbeNumber(double nD, double nF, double nC)
Optical.float AbbeNumber(float nD, float nF, float nC)
```

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

### Gas

C# methods:

```csharp
Optical.double Gas(double lambda, double a, ReadOnlySpan<double> terms)
Optical.float Gas(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

### Retro

C# methods:

```csharp
Optical.double Retro(double lambda, ReadOnlySpan<double> c)
Optical.float Retro(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

### Exotic

C# methods:

```csharp
Optical.double Exotic(double lambda, ReadOnlySpan<double> c)
Optical.float Exotic(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

### GasDerivatives

C# methods:

```csharp
Optical.Derivatives GasDerivatives(double lambda, double a, ReadOnlySpan<double> terms)
Optical.DerivativesF32 GasDerivatives(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** See the function of the same name in the C page.

### RetroDerivatives

C# methods:

```csharp
Optical.Derivatives RetroDerivatives(double lambda, ReadOnlySpan<double> c)
Optical.DerivativesF32 RetroDerivatives(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** See the function of the same name in the C page.

### ExoticDerivatives

C# methods:

```csharp
Optical.Derivatives ExoticDerivatives(double lambda, ReadOnlySpan<double> c)
Optical.DerivativesF32 ExoticDerivatives(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** See the function of the same name in the C page.

### ParseFormula

C# methods:

```csharp
Optical.FormulaEntry ParseFormula(string text)
Optical.FormulaEntryF32 ParseFormulaF32(string text)
```

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

### ParseTabulated

C# methods:

```csharp
Optical.NkRow[] ParseTabulated(string text, int capacity)
Optical.NkRowF32[] ParseTabulatedF32(string text, int capacity)
```

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

### NkFromPermittivity

C# methods:

```csharp
Optical.ComplexNumber NkFromPermittivity(ComplexNumber eps)
Optical.ComplexNumberF32 NkFromPermittivity(ComplexNumberF32 eps)
```

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

### PermittivityFromNk

C# methods:

```csharp
Optical.ComplexNumber PermittivityFromNk(double n, double k)
Optical.ComplexNumberF32 PermittivityFromNk(float n, float k)
```

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### AbsorptionCoefficient

C# methods:

```csharp
Optical.double AbsorptionCoefficient(double k, double lambda)
Optical.float AbsorptionCoefficient(float k, float lambda)
```

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### PhotonEnergyEv

C# methods:

```csharp
Optical.double PhotonEnergyEv(double lambdaUm)
Optical.float PhotonEnergyEv(float lambdaUm)
```

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

### WavelengthUm

C# methods:

```csharp
Optical.double WavelengthUm(double energyEv)
Optical.float WavelengthUm(float energyEv)
```

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

### ExtinctionCoefficient

C# methods:

```csharp
Optical.double ExtinctionCoefficient(double alpha, double lambda)
Optical.float ExtinctionCoefficient(float alpha, float lambda)
```

**In plain words:** See the function of the same name in the C page.

### WavenumberPerCm

C# methods:

```csharp
Optical.double WavenumberPerCm(double lambdaUm)
Optical.float WavenumberPerCm(float lambdaUm)
```

**In plain words:** See the function of the same name in the C page.

### WavelengthFromWavenumberUm

C# methods:

```csharp
Optical.double WavelengthFromWavenumberUm(double wavenumberPerCm)
Optical.float WavelengthFromWavenumberUm(float wavenumberPerCm)
```

**In plain words:** See the function of the same name in the C page.

### FrequencyThz

C# methods:

```csharp
Optical.double FrequencyThz(double lambdaUm)
Optical.float FrequencyThz(float lambdaUm)
```

**In plain words:** See the function of the same name in the C page.

### WavelengthFromFrequencyUm

C# methods:

```csharp
Optical.double WavelengthFromFrequencyUm(double frequencyThz)
Optical.float WavelengthFromFrequencyUm(float frequencyThz)
```

**In plain words:** See the function of the same name in the C page.

### Drude

C# methods:

```csharp
Optical.ComplexNumber Drude(double omega, double epsInf, double omegaP, double gamma)
Optical.ComplexNumberF32 Drude(float omega, float epsInf, float omegaP, float gamma)
```

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

### TaucLorentz

C# methods:

```csharp
Optical.ComplexNumber TaucLorentz(double energy, double epsInf, double a, double e0, double c, double eg)
Optical.ComplexNumberF32 TaucLorentz(float energy, float epsInf, float a, float e0, float c, float eg)
```

**In plain words:** See the function of the same name in the C page.

### Lorentz

C# methods:

```csharp
Optical.ComplexNumber Lorentz(double omega, double epsInf, ReadOnlySpan<double> oscillators)
Optical.ComplexNumberF32 Lorentz(float omega, float epsInf, ReadOnlySpan<float> oscillators)
```

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### DrudeLorentz

C# methods:

```csharp
Optical.ComplexNumber DrudeLorentz(double omega, double omegaP, double f0, double gamma0, ReadOnlySpan<double> oscillators)
Optical.ComplexNumberF32 DrudeLorentz(float omega, float omegaP, float f0, float gamma0, ReadOnlySpan<float> oscillators)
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

### Polynomial

C# methods:

```csharp
Optical.double Polynomial(double lambda, double a, ReadOnlySpan<double> terms)
Optical.float Polynomial(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

### PolynomialDerivatives

C# methods:

```csharp
Optical.Derivatives PolynomialDerivatives(double lambda, double a, ReadOnlySpan<double> terms)
Optical.DerivativesF32 PolynomialDerivatives(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** See the function of the same name in the C page.

### Sellmeier

C# methods:

```csharp
Optical.double Sellmeier(double lambda, double a, ReadOnlySpan<double> terms)
Optical.float Sellmeier(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

### Sellmeier2

C# methods:

```csharp
Optical.double Sellmeier2(double lambda, double a, ReadOnlySpan<double> terms)
Optical.float Sellmeier2(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

### SellmeierDerivatives

C# methods:

```csharp
Optical.Derivatives SellmeierDerivatives(double lambda, double a, ReadOnlySpan<double> terms)
Optical.DerivativesF32 SellmeierDerivatives(float lambda, float a, ReadOnlySpan<float> terms)
```

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

### Formula4

C# methods:

```csharp
Optical.double Formula4(double lambda, ReadOnlySpan<double> c)
Optical.float Formula4(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

### Formula4Derivatives

C# methods:

```csharp
Optical.Derivatives Formula4Derivatives(double lambda, ReadOnlySpan<double> c)
Optical.DerivativesF32 Formula4Derivatives(float lambda, ReadOnlySpan<float> c)
```

**In plain words:** See the function of the same name in the C page.

### Evaluate

C# methods:

```csharp
Optical.double Evaluate(byte formula, ReadOnlySpan<double> coefficients, double lambda)
Optical.float Evaluate(byte formula, ReadOnlySpan<float> coefficients, float lambda)
```

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

### Material

C# methods:

```csharp
Optical.MaterialRecord? Material(ulong index)
Optical.MaterialRecord? MaterialF32(ulong index)
```

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

### Find

C# methods:

```csharp
Optical.MaterialRecord? Find(string name)
Optical.MaterialRecord? FindF32(string name)
```

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

### RefractiveIndex

C# methods:

```csharp
Optical.double RefractiveIndex(MaterialRecord material, double lambdaUm)
Optical.float RefractiveIndex(MaterialRecord material, float lambdaUm)
```

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

### InterpolateNk

C# methods:

```csharp
Optical.ComplexNumber InterpolateNk(double lambda, ReadOnlySpan<double> table)
Optical.ComplexNumberF32 InterpolateNk(float lambda, ReadOnlySpan<float> table)
```

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

### KkEps1

C# methods:

```csharp
Optical.double KkEps1(double energy, double epsInf, ReadOnlySpan<double> table)
Optical.float KkEps1(float energy, float epsInf, ReadOnlySpan<float> table)
```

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

- **0.1.2:** C# binding for all C exports with both floating point precisions, one exception class and a loader with three places to look.

## Source

The C# code is at https://github.com/ricemath/ricemath-materials-optical/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Deferred C number forms

The C exports ending in `_ratio` or `_i64` are listed in
[language coverage](../docs/language-coverage.md): the forms of this language come with its own task.
This exception applies only when the plain C function exists. The existing `double` and `float`
overloads remain covered by the header check.
