# Java optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates the refractive index and permittivity of glass, crystal, gas and metal.
Use Java 22 or later. It calls the C library through Java's Foreign Function and Memory API.
It needs no JNI or third-party Java package. Use a 64-bit operating system.

## Install from the sources

The package is not on Maven Central yet. Until then, build it from the source. See the section "Build from the sources" below. In short, from a
copy of the repository:

```sh
cargo build --release -p ricemath-materials-optical-capi
mkdir -p target/java
javac --release 22 -d target/java java/src/main/java/com/ricemath/materialsoptical/*.java
jar --create --file target/materials-optical.jar -C target/java com/ricemath/materialsoptical
```

Then start Java with `--enable-native-access=ALL-UNNAMED` and the system property
`-Dricemath.materials-optical.lib=<path of the C library>`.

## Install from Maven Central

When the package is on Maven Central, this command installs it. The jar then holds the C library
for each platform, so you install no C library.
Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-materials-optical</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```kotlin
implementation("com.ricemath:ricemath-materials-optical:0.1.2")
```

The jar holds `native/<os>-<arch>/<file>` for these platforms:

- `linux-x86_64`
- `linux-aarch64`
- `macos-x86_64`
- `macos-aarch64`
- `windows-x86_64`

Start Java with `--enable-native-access=ALL-UNNAMED`. The loader copies the file of your platform
to a private temporary folder, loads it, and removes it when the process ends. On another platform it
throws an `UnsatisfiedLinkError` that names the platform and the property
`ricemath.materials-optical.lib`; set that property to the path of a C library that you built.

## Build from the sources

Get the [Java sources](https://github.com/ricemath/ricemath-materials-optical/tree/main/java)
and a matching C shared library. From the repository directory, build them with:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-materials-optical-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/materialsoptical/*.java
jar --create --file target/materials-optical.jar -C target/java com/ricemath/materialsoptical
```

The native file is `libricemath_materials_optical_capi.so` on Linux,
`libricemath_materials_optical_capi.dylib` on macOS, or
`ricemath_materials_optical_capi.dll` on Windows.

The loader tries the system property `ricemath.materials-optical.lib`, then the environment
variable `RICEMATH_MATERIALS_OPTICAL_LIB`, then a jar resource at
`/native/<os.name in lowercase, spaces replaced by hyphens>/<os.arch>/<native filename>`,
then `java.library.path`. Both the property and the variable name a file.
A jar made with the command above contains Java classes only; supply the native file separately.

## Example

Save this as `Example.java`:

```java
import com.ricemath.materialsoptical.MaterialsOptical;
import com.ricemath.materialsoptical.OpticalException;
import java.util.Locale;

/** The complete example on the Java user page. */
public final class Example {
    /** Prints an index and an error.
     * @param args unused
     */
    public static void main(String[] args) {
        var silica = MaterialsOptical.find("fused_silica");
        System.out.printf(Locale.ROOT, "n(0.5876 um) = %.6f%n",
                MaterialsOptical.refractiveIndex(silica, 0.5876));
        try {
            MaterialsOptical.photonEnergyEv(-1.0);
        } catch (OpticalException error) {
            System.out.println(error.kind + ": " + error.field + ": " + error.reason);
        }
    }
}
```

On Linux, compile and run it with:

```sh
javac --release 22 -cp target/materials-optical.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" -cp target/materials-optical.jar:. Example
```

Output:

```text
n(0.5876 um) = 1.458462
INVALID_INPUT: lambda_um: must be finite and greater than 0
```

## Errors and memory

A failed C call throws `OpticalException`, an unchecked exception. Its `kind` enum identifies
`INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. Read `field` and
`reason` for the core argument name and explanation. `code` holds the encoded C detail code.
`set` holds the numeric presence bits: 1 for `expected`, 2 for `found`, 4 for `index`,
8 for `expectedValue` and 16 for `foundValue`. Unused numeric fields are zero.
The example catches an error and continues in the same process.

Each call uses a confined arena. All returned text and arrays are copied into Java memory.
Material and formula records copy their coefficient arrays on construction and access.
Calls may run from several threads. No native result pointer escapes a method.

## Uncertainty of inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

The plain calls above do not change. They take `double` values and return `double` values, with
the same bits and the same errors as before. This section is for inputs you measured with an
error bar. Wrap each input in `Measured(value, stdDev)` and call the method of the same name. The
result is a `PropagationResult`. Each output gives `value()`, `stdDev()` and `gradient()`.

| Plain call | Call with measured inputs |
| --- | --- |
| `MaterialsOptical.photonEnergyEv(0.8)` | `MaterialsOptical.photonEnergyEv(new Measured(0.8, 0.0001)).output(0)` |
| `MaterialsOptical.groupIndex(0.8, 1.5, -0.1)` | `MaterialsOptical.groupIndex(new Measured(0.8, 0.0001), new Measured(1.5, 0.0001), new Measured(-0.1, 0.0001)).output(0)` |

Use `Measured.exact(x)` for an input with no error: the value then has the same bits as the plain
call and `stdDev()` is 0. Near an input limit or a corner the result carries a `near_limit`
warning in `warning()`. A point where the C function gives an error throws `UncertaintyException`;
its `reason` and `input()` name the cause.

## Functions

Call static methods on `com.ricemath.materialsoptical.MaterialsOptical`.
Java uses lowerCamelCase. The `float` overload calls the C `_f32` function.
`parseFormulaF32`, `parseTabulatedF32`, `materialF32` and `findF32` have suffixes because
Java cannot overload methods by return type. Material records always hold double coefficients,
as they do in the C header. `material` and `find` return `null` when no record exists.
Slices are flat `double[]` or `float[]` arrays; keep each row in the order shown below.
Fixed arrays must have exactly the stated length. Other row arrays must have a multiple of
the row width. Bad array shapes throw `IllegalArgumentException` before the C call.
Complex inputs and results are `Complex` or `Complex32` records, with `re()` and `im()`.
Derivative results are `Derivatives` or `Derivatives32`, with `n()`, `dn()` and `d2n()`.
`parseTabulated(text, capacity)` returns the flat rows actually written.
`parseFormula(text)` returns a `FormulaEntry` with the formula number, range, 17 padded
coefficients, coefficient count and reference text. A `Material` has a name, formula,
coefficients, minimum and maximum wavelength in um, and references.

### C function exceptions

None. Every exported C function has a Java method. The header declares no callback function.

### sellmeier
**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

**Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### sellmeier2
**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

**Method:** It adds one term for each pair and takes the square root.

### sellmeierDerivatives
**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

**Method:** It differentiates the Sellmeier sum term by term.

### polynomial
**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

**Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### formula4
**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

**Method:** It adds two rational terms and a power series, and takes the square root.

### cauchy
**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

**Method:** It adds each coefficient times the wavelength to its power.

### conrady
**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

**Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### herzberger
**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

**Method:** It adds two rational terms and three power terms.

### gas
**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

**Method:** It adds one resonance term for each pair to the constant.

### retro
**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

**Method:** It solves the Lorentz-Lorenz form for the index.

### exotic
**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

**Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### evaluate
**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

**Method:** It sends the numbers to the function for that formula.

### material
**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

**Method:** It reads one place in the table of records.

### find
**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

**Method:** It compares the name with the name of each record.

### refractiveIndex
**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

**Method:** It checks the range and then runs the formula of the record.

### interpolateNk
**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

**Method:** It draws a straight line between the two rows that surround the wavelength.

### parseFormula
**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

**Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### parseTabulated
**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

**Method:** It reads the rows in order and writes them into the space that you give.

### drude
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
**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

**Method:** It adds one resonance term for each row to the high-frequency value.

### drudeLorentz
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

### brendelBormann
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

### nkFromPermittivity
**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

**Method:** It takes the complex square root of the permittivity.

### permittivityFromNk
**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

**Method:** It squares the complex index `n + i k`.

### absorptionCoefficient
**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### photonEnergyEv
**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

**Method:** It divides a constant by the wavelength.

### wavelengthUm
**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

**Method:** It divides a constant by the energy.

### groupIndex
**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It subtracts the wavelength times the rate of change from the index.

### groupVelocityDispersion
**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### dispersionParameter
**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### abbeNumber
**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

**Method:** It divides `n_d - 1` by `n_f - n_c`.

### absorptionCoefficientBatch
**In plain words:** Computes the absorption for each pair of extinction coefficient and wavelength.

### photonEnergyEvBatch
**In plain words:** Converts each vacuum wavelength in micrometres to photon energy in eV.

### batchKernel
**In plain words:** Tells you which implementation runs the batch functions.

## Complete C to Java reference

Inputs below use Java types. Results are returned directly. No status number is returned.
Wavelengths use um for built-in data; other fitted models use their coefficient unit.
Frequencies of one oscillator call use one common unit. Permittivity and index have no unit.

| C function | Java method and result |
|---|---|
| `rm_materialsoptical_brendel_bormann` | `Complex brendelBormann(double omega, double omegaP, double f0, double gamma0, double[] oscillators)` |
| `rm_materialsoptical_brendel_bormann_f32` | `Complex32 brendelBormann(float omega, float omegaP, float f0, float gamma0, float[] oscillators)` |
| `rm_materialsoptical_cauchy` | `double cauchy(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_cauchy_f32` | `float cauchy(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_conrady` | `double conrady(double lambda, double a, double b, double c)` |
| `rm_materialsoptical_conrady_f32` | `float conrady(float lambda, float a, float b, float c)` |
| `rm_materialsoptical_herzberger` | `double herzberger(double lambda, double[] c)` |
| `rm_materialsoptical_herzberger_f32` | `float herzberger(float lambda, float[] c)` |
| `rm_materialsoptical_cauchy_derivatives` | `Derivatives cauchyDerivatives(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_cauchy_derivatives_f32` | `Derivatives32 cauchyDerivatives(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_conrady_derivatives` | `Derivatives conradyDerivatives(double lambda, double a, double b, double c)` |
| `rm_materialsoptical_conrady_derivatives_f32` | `Derivatives32 conradyDerivatives(float lambda, float a, float b, float c)` |
| `rm_materialsoptical_herzberger_derivatives` | `Derivatives herzbergerDerivatives(double lambda, double[] c)` |
| `rm_materialsoptical_herzberger_derivatives_f32` | `Derivatives32 herzbergerDerivatives(float lambda, float[] c)` |
| `rm_materialsoptical_group_index` | `double groupIndex(double lambda, double n, double dnDlambda)` |
| `rm_materialsoptical_group_index_f32` | `float groupIndex(float lambda, float n, float dnDlambda)` |
| `rm_materialsoptical_group_velocity_dispersion` | `double groupVelocityDispersion(double lambda, double d2nDlambda2)` |
| `rm_materialsoptical_group_velocity_dispersion_f32` | `float groupVelocityDispersion(float lambda, float d2nDlambda2)` |
| `rm_materialsoptical_dispersion_parameter` | `double dispersionParameter(double lambda, double d2nDlambda2)` |
| `rm_materialsoptical_dispersion_parameter_f32` | `float dispersionParameter(float lambda, float d2nDlambda2)` |
| `rm_materialsoptical_abbe_number` | `double abbeNumber(double nD, double nF, double nC)` |
| `rm_materialsoptical_abbe_number_f32` | `float abbeNumber(float nD, float nF, float nC)` |
| `rm_materialsoptical_gas` | `double gas(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_gas_f32` | `float gas(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_retro` | `double retro(double lambda, double[] c)` |
| `rm_materialsoptical_retro_f32` | `float retro(float lambda, float[] c)` |
| `rm_materialsoptical_exotic` | `double exotic(double lambda, double[] c)` |
| `rm_materialsoptical_exotic_f32` | `float exotic(float lambda, float[] c)` |
| `rm_materialsoptical_gas_derivatives` | `Derivatives gasDerivatives(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_gas_derivatives_f32` | `Derivatives32 gasDerivatives(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_retro_derivatives` | `Derivatives retroDerivatives(double lambda, double[] c)` |
| `rm_materialsoptical_retro_derivatives_f32` | `Derivatives32 retroDerivatives(float lambda, float[] c)` |
| `rm_materialsoptical_exotic_derivatives` | `Derivatives exoticDerivatives(double lambda, double[] c)` |
| `rm_materialsoptical_exotic_derivatives_f32` | `Derivatives32 exoticDerivatives(float lambda, float[] c)` |
| `rm_materialsoptical_parse_formula` | `FormulaEntry parseFormula(String text)` |
| `rm_materialsoptical_parse_formula_f32` | `FormulaEntry32 parseFormulaF32(String text)` |
| `rm_materialsoptical_parse_tabulated` | `double[] parseTabulated(String text, int capacity)` |
| `rm_materialsoptical_parse_tabulated_f32` | `float[] parseTabulatedF32(String text, int capacity)` |
| `rm_materialsoptical_nk_from_permittivity` | `Complex nkFromPermittivity(Complex eps)` |
| `rm_materialsoptical_nk_from_permittivity_f32` | `Complex32 nkFromPermittivity(Complex32 eps)` |
| `rm_materialsoptical_permittivity_from_nk` | `Complex permittivityFromNk(double n, double k)` |
| `rm_materialsoptical_permittivity_from_nk_f32` | `Complex32 permittivityFromNk(float n, float k)` |
| `rm_materialsoptical_absorption_coefficient` | `double absorptionCoefficient(double k, double lambda)` |
| `rm_materialsoptical_absorption_coefficient_f32` | `float absorptionCoefficient(float k, float lambda)` |
| `rm_materialsoptical_photon_energy_ev` | `double photonEnergyEv(double lambdaUm)` |
| `rm_materialsoptical_photon_energy_ev_f32` | `float photonEnergyEv(float lambdaUm)` |
| `rm_materialsoptical_wavelength_um` | `double wavelengthUm(double energyEv)` |
| `rm_materialsoptical_wavelength_um_f32` | `float wavelengthUm(float energyEv)` |
| `rm_materialsoptical_extinction_coefficient` | `double extinctionCoefficient(double alpha, double lambda)` |
| `rm_materialsoptical_extinction_coefficient_f32` | `float extinctionCoefficient(float alpha, float lambda)` |
| `rm_materialsoptical_wavenumber_per_cm` | `double wavenumberPerCm(double lambdaUm)` |
| `rm_materialsoptical_wavenumber_per_cm_f32` | `float wavenumberPerCm(float lambdaUm)` |
| `rm_materialsoptical_wavelength_from_wavenumber_um` | `double wavelengthFromWavenumberUm(double wavenumberPerCm)` |
| `rm_materialsoptical_wavelength_from_wavenumber_um_f32` | `float wavelengthFromWavenumberUm(float wavenumberPerCm)` |
| `rm_materialsoptical_frequency_thz` | `double frequencyThz(double lambdaUm)` |
| `rm_materialsoptical_frequency_thz_f32` | `float frequencyThz(float lambdaUm)` |
| `rm_materialsoptical_wavelength_from_frequency_um` | `double wavelengthFromFrequencyUm(double frequencyThz)` |
| `rm_materialsoptical_wavelength_from_frequency_um_f32` | `float wavelengthFromFrequencyUm(float frequencyThz)` |
| `rm_materialsoptical_drude` | `Complex drude(double omega, double epsInf, double omegaP, double gamma)` |
| `rm_materialsoptical_drude_f32` | `Complex32 drude(float omega, float epsInf, float omegaP, float gamma)` |
| `rm_materialsoptical_tauc_lorentz` | `Complex taucLorentz(double energy, double epsInf, double a, double e0, double c, double eg)` |
| `rm_materialsoptical_tauc_lorentz_f32` | `Complex32 taucLorentz(float energy, float epsInf, float a, float e0, float c, float eg)` |
| `rm_materialsoptical_lorentz` | `Complex lorentz(double omega, double epsInf, double[] oscillators)` |
| `rm_materialsoptical_lorentz_f32` | `Complex32 lorentz(float omega, float epsInf, float[] oscillators)` |
| `rm_materialsoptical_drude_lorentz` | `Complex drudeLorentz(double omega, double omegaP, double f0, double gamma0, double[] oscillators)` |
| `rm_materialsoptical_drude_lorentz_f32` | `Complex32 drudeLorentz(float omega, float omegaP, float f0, float gamma0, float[] oscillators)` |
| `rm_materialsoptical_polynomial` | `double polynomial(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_polynomial_f32` | `float polynomial(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_polynomial_derivatives` | `Derivatives polynomialDerivatives(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_polynomial_derivatives_f32` | `Derivatives32 polynomialDerivatives(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_sellmeier` | `double sellmeier(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_sellmeier_f32` | `float sellmeier(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_sellmeier2` | `double sellmeier2(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_sellmeier2_f32` | `float sellmeier2(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_sellmeier_derivatives` | `Derivatives sellmeierDerivatives(double lambda, double a, double[] terms)` |
| `rm_materialsoptical_sellmeier_derivatives_f32` | `Derivatives32 sellmeierDerivatives(float lambda, float a, float[] terms)` |
| `rm_materialsoptical_formula4` | `double formula4(double lambda, double[] c)` |
| `rm_materialsoptical_formula4_f32` | `float formula4(float lambda, float[] c)` |
| `rm_materialsoptical_formula4_derivatives` | `Derivatives formula4Derivatives(double lambda, double[] c)` |
| `rm_materialsoptical_formula4_derivatives_f32` | `Derivatives32 formula4Derivatives(float lambda, float[] c)` |
| `rm_materialsoptical_evaluate` | `double evaluate(int formula, double[] coefficients, double lambda)` |
| `rm_materialsoptical_evaluate_f32` | `float evaluate(int formula, float[] coefficients, float lambda)` |
| `rm_materialsoptical_material` | `Material material(long index)` |
| `rm_materialsoptical_material_f32` | `Material materialF32(long index)` |
| `rm_materialsoptical_find` | `Material find(String name)` |
| `rm_materialsoptical_find_f32` | `Material findF32(String name)` |
| `rm_materialsoptical_refractive_index` | `double refractiveIndex(Material material, double lambdaUm)` |
| `rm_materialsoptical_refractive_index_f32` | `float refractiveIndex(Material material, float lambdaUm)` |
| `rm_materialsoptical_interpolate_nk` | `Complex interpolateNk(double lambda, double[] table)` |
| `rm_materialsoptical_interpolate_nk_f32` | `Complex32 interpolateNk(float lambda, float[] table)` |
| `rm_materialsoptical_kk_eps1` | `double kkEps1(double energy, double epsInf, double[] table)` |
| `rm_materialsoptical_kk_eps1_f32` | `float kkEps1(float energy, float epsInf, float[] table)` |
| `rm_materialsoptical_error_kind` | `OpticalException.Kind errorKind(int code)` |
| `rm_materialsoptical_error_kind_name` | `String errorKindName(int code)` |
| `rm_materialsoptical_version` | `String version()` |

`errorKind(code)` returns the error enum from an encoded C code. `errorKindName(code)`
returns its C name as text. `version()` returns the native library version as text.
`materialF32` and `findF32` return the same double-valued records as their C counterparts.

## Release notes

- **0.1.2:** Java 22 binding for all C exports, with both floating point precisions and copied records.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
