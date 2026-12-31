# Ada package ricemath_materials_optical

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

## What it does

This library gives you the refractive index and the permittivity of optical materials.
It has 13 built-in materials, the common dispersion formulas, the Brendel-Bormann model,
table interpolation, and unit conversions (photon energy, wavenumber, frequency).
It is a native Ada 2022 library. It has no dependency. It is not a binding to the Rust crate.

Every function checks its inputs and returns a result record. It never raises an exception for bad input.

## Drude permittivity

`Oscillator.Drude (Omega, Eps_Inf, Omega_P, Gamma)` returns `Complex_Result`
for real inputs. Frequencies share one unit; omega is positive, omega_p and gamma
are nonnegative, and eps_inf is finite.

With four `Measured` inputs, the same name returns `Pair_4_Result`: real and
imaginary components with nominal values, standard deviations, four gradients
in argument order, and boundary notes. The optional `Corr : Correlation_4`
argument gives correlated propagation; its default is `Identity_4`.
This overload provides the C functions `drude_u` and `drude_propagate`.

## Install

With Alire, in your own crate, use a copy of this repository. The crate is not in the Alire index
yet:

```sh
git clone https://github.com/ricemath/ricemath-materials-optical
alr with ricemath_materials_optical --use=<path of the copy>/ada
```

From a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-materials-optical
cd ricemath-materials-optical
gprbuild -P ada/ricemath_materials_optical.gpr
```

The library needs a compiler for Ada 2022 (GNAT). Add `with "ricemath_materials_optical";`
to your project file (with Alire) or the path of the `.gpr` file (from a clone).

## Use

Every package is generic over the float type. Make one instance of the root package,
then one instance of each child package that you need:

```ada
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;

package Lib is new Ricemath_Materials_Optical (Long_Float);
package Cauchy is new Lib.Cauchy;
```

`Float` and `Long_Float` both work. The examples below use `Long_Float`.
The other child packages are `Derived`, `Forms`, `Polynomial`, `Brendel_Bormann`, `Catalog`,
`Loader`, `Tabulated` and `Optical`. `Catalog` takes a formula evaluator as a generic argument.

Each function returns `Lib.Real_Result` or `Lib.Complex_Result` (or a triple, a count or a
formula record). Test `R.Is_Ok` first. Then read `R.Value`.
On failure, read `R.Kind` (`Lib.Invalid_Input` or `Lib.No_Value`),
`R.Failure.Reason` and `Lib.Display (R.Failure)`.

## Errors

- `Invalid_Input`: an input is out of range. `R.Failure.Name` is the name of the first bad input,
  in the order of the signature.
- `No_Value`: the inputs are valid, but the answer is not a finite number (a pole, a nonpositive n^2 or an overflow).

`Lib.Display` gives the text `invalid input {name}: {reason}` or `no value: {reason}`.

## Example

The program `ada/examples/show_example.adb` prints the output below. The package
`ada/examples/example_output.adb` holds the code. An AUnit test (`Doc_Tests`) checks that this
code and this output are equal to the files. The Conrady index, a photon energy and one error case:

```ada
with Ada.Long_Float_Text_IO;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Optical;

package body Example_Output is
   package Lib is new Ricemath_Materials_Optical (Long_Float);
   package Cauchy_Model is new Lib.Cauchy;
   package Conversions is new Lib.Optical;
   use type Lib.Error_Kind;

   function Fixed (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Fixed;

   function Text return String is
      Lf     : constant Character := ASCII.LF;
      Index  : constant Lib.Real_Result :=
        Cauchy_Model.Conrady (0.55, 1.5, 0.004, 0.0001);
      Energy : constant Lib.Real_Result :=
        Conversions.Photon_Energy_Ev (0.55);
      Bad    : constant Lib.Real_Result :=
        Cauchy_Model.Conrady (0.0, 1.5, 0.004, 0.0001);
   begin
      if not Index.Is_Ok or not Energy.Is_Ok or Bad.Is_Ok then
         return "unexpected result" & Lf;
      end if;
      return
        "n = " & Fixed (Index.Value) & Lf
        & "energy = " & Fixed (Energy.Value) & " eV" & Lf
        & "kind: "
        & (if Bad.Kind = Lib.Invalid_Input
           then "invalid input"
           else "no value")
        & Lf
        & "error: " & Lib.Display (Bad.Failure) & Lf;
   end Text;
end Example_Output;
```

Output:

```text
n = 1.508083
energy = 2.254258 eV
kind: invalid input
error: invalid input lambda: must be finite and greater than 0
```

## Functions

### Cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Ada call:** `Cauchy.Cauchy`, with `function Cauchy (Lambda, A : Real; Terms : Term_Array) return Real_Result`
- **Parameters:** `Lambda`, `A`: Real. `Terms`: array of pairs [c, p].
- **Units:** Wavelength in the coefficient unit U (normally um). n is dimensionless.
- **Limits:** Lambda > 0. All coefficients finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Cauchy.Cauchy (0.55, 1.5, [[0.004, -2.0]]);`

### Conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Ada call:** `Cauchy.Conrady`, with `function Conrady (Lambda, A, B, C : Real) return Real_Result`
- **Parameters:** `Lambda`, `A`, `B`, `C`: Real.
- **Units:** Wavelength in um. n is dimensionless.
- **Limits:** Lambda > 0. All inputs finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Cauchy.Conrady (0.55, 1.5, 0.004, 0.0001);`

### Herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Ada call:** `Cauchy.Herzberger`, with `function Herzberger (Lambda : Real; C : Six) return Real_Result`
- **Parameters:** `Lambda`: Real. `C`: array of six Real values.
- **Units:** Wavelength in um. n is dimensionless.
- **Limits:** Lambda > 0. Lambda^2 must not equal 0.028 (a pole).
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Cauchy.Herzberger (0.55, [1.5, 0.0, 0.0, 0.0, 0.0, 0.0]);`

### Cauchy_Derivatives

**In plain words:** Tells you n and its first two derivatives for the Cauchy formula, in one call.

- **Ada call:** `Cauchy.Cauchy_Derivatives`, with `function Cauchy_Derivatives (Lambda, A : Real; Terms : Term_Array) return Triple_Result`
- **Parameters:** Same as `Cauchy`.
- **Units:** Wavelength in the coefficient unit U (normally um).
- **Limits:** Same as `Cauchy`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Cauchy.Triple_Result := Cauchy.Cauchy_Derivatives (0.55, 1.5, [[0.004, -2.0]]);`

### Conrady_Derivatives

**In plain words:** Tells you n and its first two derivatives for the Conrady formula, in one call.

- **Ada call:** `Cauchy.Conrady_Derivatives`, with `function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result`
- **Parameters:** Same as `Conrady`.
- **Units:** Wavelength in um.
- **Limits:** Same as `Conrady`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Cauchy.Triple_Result := Cauchy.Conrady_Derivatives (0.55, 1.5, 0.004, 0.0001);`

### Herzberger_Derivatives

**In plain words:** Tells you n and its first two derivatives for the Herzberger formula, in one call.

- **Ada call:** `Cauchy.Herzberger_Derivatives`, with `function Herzberger_Derivatives (Lambda : Real; C : Six) return Triple_Result`
- **Parameters:** Same as `Herzberger`.
- **Units:** Wavelength in um.
- **Limits:** Same as `Herzberger`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Cauchy.Triple_Result := Cauchy.Herzberger_Derivatives (0.55, [1.5, 0.0, 0.0, 0.0, 0.0, 0.0]);`

### Group_Index

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Ada call:** `Derived.Group_Index`, with `function Group_Index (Lambda, N, Dn_Dlambda : Real) return Real_Result`
- **Parameters:** `Lambda`: wavelength. `N`: index. `Dn_Dlambda`: slope of the index.
- **Units:** Lambda in um. Dn_Dlambda in 1/um. Group index is dimensionless.
- **Limits:** Lambda > 0, N > 0. All inputs finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Derived.Group_Index (0.55, 1.5, -0.1);`

### Conrady with uncertainty

**In plain words:** The same Conrady index as `Conrady`, with a standard deviation for each input. Use it when the wavelength or the coefficients are measured.

- **Ada call:** `Derived.Conrady`, with `function Conrady (Lambda, A, B, C : Measured; Corr : Correlation_4 := Identity_4) return Output_4_Result`
- **Result:** `Value` has the same bits as the plain call. `Std_Dev` uses the full gradient and the correlation. `Gradient` has the four partial derivatives. `Note` is `near_limit: lambda` when the 2-sigma interval of lambda reaches 0.
- **Plain example:** `R : constant Lib.Real_Result := Cy.Conrady (0.8, 1.5, 0.01, 0.001);`
- **Uncertain example:** `U : constant Lib.Output_4_Result := D.Conrady (Measure (0.8, 1.0E-4), Measure (1.5, 1.0E-4), Measure (0.01, 1.0E-4), Measure (0.001, 1.0E-4));`

### Group_Velocity_Dispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Ada call:** `Derived.Group_Velocity_Dispersion`, with `function Group_Velocity_Dispersion (Lambda, D2n_Dlambda2 : Real) return Real_Result`
- **Parameters:** `Lambda`: wavelength. `D2n_Dlambda2`: second derivative of the index.
- **Units:** Lambda in um. D2n_Dlambda2 in 1/um^2. Result in ps^2/km.
- **Limits:** Lambda > 0. All inputs finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Derived.Group_Velocity_Dispersion (1.55, 0.002);`

### Dispersion_Parameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Ada call:** `Derived.Dispersion_Parameter`, with `function Dispersion_Parameter (Lambda, D2n_Dlambda2 : Real) return Real_Result`
- **Parameters:** `Lambda`: wavelength. `D2n_Dlambda2`: second derivative of the index.
- **Units:** Lambda in um. D2n_Dlambda2 in 1/um^2. Result in ps/(nm km).
- **Limits:** Lambda > 0. All inputs finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Derived.Dispersion_Parameter (1.55, 0.002);`

### Abbe_Number

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Ada call:** `Derived.Abbe_Number`, with `function Abbe_Number (N_D, N_F, N_C : Real) return Real_Result`
- **Parameters:** `N_D`, `N_F`, `N_C`: indices at the d, F and C lines.
- **Units:** All dimensionless.
- **Limits:** All inputs finite and positive. N_F must differ from N_C (else `No_Value`).
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Derived.Abbe_Number (1.5168, 1.5224, 1.5143);`

### Gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Ada call:** `Forms.Gas`, with `function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result`
- **Parameters:** `Lambda`, `A`: Real. `Terms`: array of pairs [b, c].
- **Units:** Wavelength in the coefficient unit U (normally um). n is dimensionless.
- **Limits:** Lambda > 0. A and the terms finite. A pole gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Forms.Gas (0.55, 0.0003, [[0.001, 0.02]]);`

### Retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Ada call:** `Forms.Retro`, with `function Retro (Lambda : Real; C : Four) return Real_Result`
- **Parameters:** `Lambda`: Real. `C`: array of four Real values.
- **Units:** Wavelength in um. n is dimensionless.
- **Limits:** Lambda > 0. C finite. A pole or a nonpositive square gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Forms.Retro (0.55, [1.0, 0.5, 0.01, 0.0]);`

### Exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Ada call:** `Forms.Exotic`, with `function Exotic (Lambda : Real; C : Six) return Real_Result`
- **Parameters:** `Lambda`: Real. `C`: array of six Real values.
- **Units:** Wavelength in um. n is dimensionless.
- **Limits:** Lambda > 0. C finite. A pole or a nonpositive square gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Forms.Exotic (0.55, [2.0, 0.1, 0.01, 0.2, 0.03, 0.5]);`

### Gas_Derivatives

**In plain words:** Tells you n and its first two derivatives for the gas formula, in one call.

- **Ada call:** `Forms.Gas_Derivatives`, with `function Gas_Derivatives (Lambda, A : Real; Terms : Term_Array) return Triple_Result`
- **Parameters:** Same as `Gas`.
- **Units:** Wavelength in the coefficient unit U (normally um).
- **Limits:** Same as `Gas`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Forms.Triple_Result := Forms.Gas_Derivatives (0.55, 0.0003, [[0.001, 0.02]]);`

### Retro_Derivatives

**In plain words:** Tells you n and its first two derivatives for the retro formula, in one call.

- **Ada call:** `Forms.Retro_Derivatives`, with `function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result`
- **Parameters:** Same as `Retro`.
- **Units:** Wavelength in um.
- **Limits:** Same as `Retro`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Forms.Triple_Result := Forms.Retro_Derivatives (0.55, [1.0, 0.5, 0.01, 0.0]);`

### Exotic_Derivatives

**In plain words:** Tells you n and its first two derivatives for the exotic formula, in one call.

- **Ada call:** `Forms.Exotic_Derivatives`, with `function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result`
- **Parameters:** Same as `Exotic`.
- **Units:** Wavelength in um.
- **Limits:** Same as `Exotic`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Forms.Triple_Result := Forms.Exotic_Derivatives (0.55, [2.0, 0.1, 0.01, 0.2, 0.03, 0.5]);`

### Polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Ada call:** `Polynomial.Polynomial`, with `function Polynomial (Lambda, A : Real; Terms : Term_Array) return Real_Result`
- **Parameters:** `Lambda`, `A`: Real. `Terms`: array of pairs [k, e].
- **Units:** Wavelength in the coefficient unit U (normally um). n is dimensionless.
- **Limits:** Lambda > 0. All coefficients finite. A nonpositive n^2 gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Polynomial.Polynomial (0.55, 2.25, [[0.01, -2.0]]);`

### Formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Ada call:** `Polynomial.Formula4`, with `function Formula4 (Lambda : Real; C : Coefficients) return Real_Result`
- **Parameters:** `Lambda`: Real. `C`: array of 17 Real values.
- **Units:** Wavelength in the coefficient unit U (normally um). n is dimensionless.
- **Limits:** Lambda > 0. C finite. C4 and C8 not negative. A pole or a nonpositive n^2 gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Polynomial.Formula4 (0.55, [2.25, others => 0.0]);`

### Polynomial_Derivatives

**In plain words:** Tells you n and its first two derivatives for the polynomial formula, in one call.

- **Ada call:** `Polynomial.Polynomial_Derivatives`, with `function Polynomial_Derivatives (Lambda, A : Real; Terms : Term_Array) return Triple_Result`
- **Parameters:** Same as `Polynomial`.
- **Units:** Wavelength in the coefficient unit U (normally um).
- **Limits:** Same as `Polynomial`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Polynomial.Triple_Result := Polynomial.Polynomial_Derivatives (0.55, 2.25, [[0.01, -2.0]]);`

### Formula4_Derivatives

**In plain words:** Tells you n and its first two derivatives for formula 4, in one call.

- **Ada call:** `Polynomial.Formula4_Derivatives`, with `function Formula4_Derivatives (Lambda : Real; C : Coefficients) return Triple_Result`
- **Parameters:** Same as `Formula4`.
- **Units:** Wavelength in the coefficient unit U (normally um).
- **Limits:** Same as `Formula4`.
- **Result:** A `Triple_Result`: n, dn/dlambda, d2n/dlambda2 (units 1, 1/U, 1/U^2).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `T : constant Polynomial.Triple_Result := Polynomial.Formula4_Derivatives (0.55, [2.25, others => 0.0]);`

### Brendel_Bormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Ada call:** `Brendel_Bormann.Evaluate`, with `function Evaluate (Omega, Omega_P, F0, Gamma0 : Real; Oscillators : Oscillator_Array) return Complex_Result`
- **Parameters:** `Omega`: frequency. `Omega_P`: plasma frequency. `F0`, `Gamma0`: free-electron strength and damping. `Oscillators`: array of [f, w, g, s].
- **Units:** All frequencies in one common unit. Permittivity is dimensionless.
- **Limits:** Omega > 0. Omega_P, F0, Gamma0 not negative. Each oscillator: f finite, w and g not negative, s > 0. A nonfinite result gives `No_Value`.
- **Result:** A `Complex_Result`: `Value.Re` and `Value.Im` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Complex_Result := Brendel_Bormann.Evaluate (0.3, 9.0, 0.8, 0.05, [[0.03, 0.9, 0.2, 0.3]]);`

### Sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Ada call:** `S.Sellmeier`, with `function Sellmeier (Lambda, A : Real; Terms : Term_Array) return Real_Result`
- **Parameters:** `Lambda`: wavelength. `A`: constant. `Terms`: array of [b, c].
- **Units:** Lambda and c in the same length unit (um for refractiveindex.info). Result is n, dimensionless.
- **Limits:** Lambda > 0, A finite, b finite, c not negative.
- **Result:** A `Real_Result`: n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c^2) gives `Value`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`; an error in a term or oscillator names `terms` or `oscillators`). `No_Value` means a term at its pole, an undamped resonance, or a result that is not finite.
- **Example:** `R : constant Lib.Real_Result := S.Sellmeier (0.55, 0.0, [[0.7, 0.07]]);`

### Sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Ada call:** `S.Sellmeier2`, with `function Sellmeier2 (Lambda, A : Real; Terms : Term_Array) return Real_Result`
- **Parameters:** `Lambda`: wavelength. `A`: constant. `Terms`: array of [b, c].
- **Units:** c is in the square of the unit of Lambda.
- **Limits:** Lambda > 0, A finite, b and c finite.
- **Result:** A `Real_Result`: n from n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`; an error in a term or oscillator names `terms` or `oscillators`). `No_Value` means a term at its pole, an undamped resonance, or a result that is not finite.
- **Example:** `R : constant Lib.Real_Result := S.Sellmeier2 (0.55, 0.0, [[0.7, 0.005]]);`

### Sellmeier_Derivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Ada call:** `S.Sellmeier_Derivatives`, with `function Sellmeier_Derivatives (Lambda, A : Real; Terms : Term_Array) return Triple_Result`
- **Parameters:** `Lambda`, `A`, `Terms` as for `Sellmeier`.
- **Units:** n dimensionless, n' in 1/wavelength, n'' in 1/wavelength^2.
- **Limits:** As for `Sellmeier`.
- **Result:** A `Triple_Result`: `Value` is [n, n', n''].
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`; an error in a term or oscillator names `terms` or `oscillators`). `No_Value` means a term at its pole, an undamped resonance, or a result that is not finite.
- **Example:** `R : constant S.Triple_Result := S.Sellmeier_Derivatives (0.55, 0.0, [[0.7, 0.07]]);`

### Drude_Lorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Ada call:** `O.Drude_Lorentz`, with `function Drude_Lorentz (Omega, Omega_P, F0, Gamma0 : Real; Oscillators : Oscillator_Array) return Complex_Result`
- **Parameters:** `Omega`: frequency. `Omega_P`: plasma frequency. `F0`, `Gamma0`: free-electron strength and damping. `Oscillators`: array of [f, w, g].
- **Units:** All frequencies in one common unit. Permittivity is dimensionless.
- **Limits:** Omega > 0. Omega_P, F0, Gamma0 not negative. Each oscillator: f finite, w and g not negative.
- **Result:** A `Complex_Result`: eps1 + i eps2 (exp(-i omega t)).
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`; an error in a term or oscillator names `terms` or `oscillators`). `No_Value` means a term at its pole, an undamped resonance, or a result that is not finite.
- **Example:** `R : constant Lib.Complex_Result := O.Drude_Lorentz (0.3, 9.0, 0.8, 0.05, [[0.03, 0.9, 0.2]]);`

### Tauc_Lorentz

**In plain words:** Tells you the permittivity of an amorphous semiconductor (Jellison and Modine).

- **Ada call:** `O.Tauc_Lorentz`, with `function Tauc_Lorentz (Energy, Eps_Inf, A, E0, C, Eg : Real) return Complex_Result`
- **Parameters:** `Energy`: photon energy. `Eps_Inf`: high-frequency constant. `A`, `E0`, `C`, `Eg`: amplitude, resonance, broadening, band gap.
- **Units:** Energy, E0, C, Eg in one energy unit (eV). Permittivity is dimensionless.
- **Limits:** Energy, E0, C > 0. Eps_Inf finite. A, Eg not negative. C < 2 E0. Absorption is zero at and below Eg.
- **Result:** A `Complex_Result`: eps1 + i eps2.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`; an error in a term or oscillator names `terms` or `oscillators`). `No_Value` means a term at its pole, an undamped resonance, or a result that is not finite.
- **Example:** `R : constant Lib.Complex_Result := O.Tauc_Lorentz (2.0, 1.0, 100.0, 3.5, 1.0, 1.5);`

### Faddeeva

**In plain words:** Gives you the Faddeeva function w(z), the helper of the Brendel-Bormann model.

- **Ada call:** `Brendel_Bormann.Faddeeva`, with `function Faddeeva (Z : Complex) return Complex`
- **Parameters:** `Z`: complex number with Im Z >= 0.
- **Units:** Dimensionless.
- **Limits:** Im Z >= 0.
- **Result:** A `Complex` value. It has no error case.
- **Errors:** None.
- **Example:** `W : constant Lib.Complex := Brendel_Bormann.Faddeeva ((Re => 0.5, Im => 0.5));`

### Material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Ada call:** `Catalog.Material_At`, with `function Material_At (Index : Natural) return Material_Access`
- **Parameters:** `Index`: place in the list, 0 to 12.
- **Units:** None.
- **Limits:** Index 13 or more gives `null`.
- **Result:** A `Material_Access`, or `null` past the end. It has no error case.
- **Errors:** None.
- **Example:** `M : constant Lib.Material_Access := Catalog.Material_At (0);`

### Find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Ada call:** `Catalog.Find`, with `function Find (Name : String) return Material_Access`
- **Parameters:** `Name`: the exact name of the record.
- **Units:** None.
- **Limits:** Case and spaces count.
- **Result:** A `Material_Access`, or `null` when no record has this name. It has no error case.
- **Errors:** None.
- **Example:** `M : constant Lib.Material_Access := Catalog.Find ("fused_silica");`

### Refractive_Index

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Ada call:** `Catalog.Refractive_Index`, with `function Refractive_Index (Item : Material; Lambda_Um : Real) return Real_Result`
- **Parameters:** `Item`: a material record. `Lambda_Um`: wavelength.
- **Units:** Lambda_Um in um. n is dimensionless.
- **Limits:** Lambda_Um finite and inside the range of the record. No extrapolation.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Catalog.Refractive_Index (Catalog.Material_At (0).all, 0.55);`

### Parse_Formula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Ada call:** `Loader.Parse_Formula`, with `function Parse_Formula (Text : String) return Formula_Result`
- **Parameters:** `Text`: the YAML text of a data file.
- **Units:** Range in um.
- **Limits:** Formula 1 to 9. Positive, increasing range. At most 17 finite coefficients.
- **Result:** A `Formula_Result`: a `Formula_Entry` when `Is_Ok`. Its `References` field holds bounds into `Text`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `F : constant Loader.Formula_Result := Loader.Parse_Formula (Text);`

### Parse_Tabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Ada call:** `Loader.Parse_Tabulated`, with `function Parse_Tabulated (Text : String; Output : in out Table_Array) return Count_Result`
- **Parameters:** `Text`: the YAML text of a data file. `Output`: a table that you give.
- **Units:** Rows are [um, n, k].
- **Limits:** All values finite. Wavelengths increasing. `Output` must be long enough (else `Invalid_Input` for `out`).
- **Result:** A `Count_Result`: the number of rows written when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `N : constant Loader.Count_Result := Loader.Parse_Tabulated (Text, Table);`

### Interpolate_Nk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Ada call:** `Tabulated.Interpolate_Nk`, with `function Interpolate_Nk (Lambda : Real; Table : Table3) return Complex_Result`
- **Parameters:** `Lambda`: wavelength. `Table`: rows [lambda, n, k].
- **Units:** Lambda and the table share one unit. n and k are dimensionless.
- **Limits:** Lambda positive. At least 2 rows. Wavelengths strictly increasing. Lambda inside the table; no extrapolation.
- **Result:** A `Complex_Result`: `Value.Re` is n and `Value.Im` is k.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Complex_Result := Tabulated.Interpolate_Nk (0.55, [[0.5, 1.5, 0.0], [0.6, 1.6, 0.1]]);`

### Kk_Eps1

**In plain words:** Tells you the real part of the permittivity from a table of the imaginary part (Kramers-Kronig sum).

- **Ada call:** `Tabulated.Kk_Eps1`, with `function Kk_Eps1 (Energy, Eps_Inf : Real; Table : Table2) return Real_Result`
- **Parameters:** `Energy`: photon energy. `Eps_Inf`: high-energy limit. `Table`: rows [energy, eps2].
- **Units:** Energies in one common unit. Permittivity is dimensionless.
- **Limits:** Energy positive. Eps_Inf finite. At least 2 rows, energies strictly increasing. A table end with positive loss gives `No_Value`.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Tabulated.Kk_Eps1 (1.0, 1.0, [[0.5, 0.0], [1.5, 0.0]]);`

### Nk_From_Permittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Ada call:** `Optical.Nk_From_Permittivity`, with `function Nk_From_Permittivity (Eps : Complex) return Complex_Result`
- **Parameters:** `Eps`: complex permittivity.
- **Units:** Dimensionless.
- **Limits:** Eps finite, Eps.Im >= 0.
- **Result:** A `Complex_Result`: `Value.Re` is n, `Value.Im` is k.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Complex_Result := Optical.Nk_From_Permittivity ((Re => 2.25, Im => 0.0));`

### Permittivity_From_Nk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Ada call:** `Optical.Permittivity_From_Nk`, with `function Permittivity_From_Nk (N, K : Real) return Complex_Result`
- **Parameters:** `N`, `K`: Real.
- **Units:** Dimensionless.
- **Limits:** N and K finite and not negative.
- **Result:** A `Complex_Result`: the permittivity.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Complex_Result := Optical.Permittivity_From_Nk (1.5, 0.0);`

### Absorption_Coefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Ada call:** `Optical.Absorption_Coefficient`, with `function Absorption_Coefficient (K, Lambda : Real) return Real_Result`
- **Parameters:** `K`: absorption number. `Lambda`: wavelength.
- **Units:** Result in 1/length of the unit of Lambda.
- **Limits:** K >= 0, Lambda > 0, both finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Absorption_Coefficient (0.1, 0.55);`

### Extinction_Coefficient

**In plain words:** Tells you the absorption number `k` when you know the absorption coefficient and the wavelength.

- **Ada call:** `Optical.Extinction_Coefficient`, with `function Extinction_Coefficient (Alpha, Lambda : Real) return Real_Result`
- **Parameters:** `Alpha`: absorption coefficient. `Lambda`: wavelength.
- **Units:** Alpha in 1/length of the unit of Lambda. Result dimensionless.
- **Limits:** Alpha >= 0, Lambda > 0, both finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Extinction_Coefficient (2.0, 0.55);`

### Photon_Energy_Ev

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Ada call:** `Optical.Photon_Energy_Ev`, with `function Photon_Energy_Ev (Lambda_Um : Real) return Real_Result`
- **Parameters:** `Lambda_Um`: wavelength.
- **Units:** Lambda_Um in um. Result in eV.
- **Limits:** Lambda_Um > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Photon_Energy_Ev (0.55);`

### Wavelength_Um

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Ada call:** `Optical.Wavelength_Um`, with `function Wavelength_Um (Energy_Ev : Real) return Real_Result`
- **Parameters:** `Energy_Ev`: photon energy.
- **Units:** Energy_Ev in eV. Result in um.
- **Limits:** Energy_Ev > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Wavelength_Um (2.25);`

### Wavenumber_Per_Cm

**In plain words:** Tells you the wavenumber in 1/cm when you know the wavelength in micrometres.

- **Ada call:** `Optical.Wavenumber_Per_Cm`, with `function Wavenumber_Per_Cm (Lambda_Um : Real) return Real_Result`
- **Parameters:** `Lambda_Um`: wavelength.
- **Units:** Lambda_Um in um. Result in 1/cm.
- **Limits:** Lambda_Um > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Wavenumber_Per_Cm (0.55);`

### Wavelength_From_Wavenumber_Um

**In plain words:** Tells you the wavelength in micrometres when you know the wavenumber in 1/cm.

- **Ada call:** `Optical.Wavelength_From_Wavenumber_Um`, with `function Wavelength_From_Wavenumber_Um (Wavenumber_Per_Cm : Real) return Real_Result`
- **Parameters:** `Wavenumber_Per_Cm`: wavenumber.
- **Units:** Input in 1/cm. Result in um.
- **Limits:** Wavenumber > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Wavelength_From_Wavenumber_Um (18000.0);`

### Frequency_Thz

**In plain words:** Tells you the frequency in THz when you know the wavelength in micrometres.

- **Ada call:** `Optical.Frequency_Thz`, with `function Frequency_Thz (Lambda_Um : Real) return Real_Result`
- **Parameters:** `Lambda_Um`: wavelength.
- **Units:** Lambda_Um in um. Result in THz.
- **Limits:** Lambda_Um > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Frequency_Thz (0.55);`

### Wavelength_From_Frequency_Um

**In plain words:** Tells you the wavelength in micrometres when you know the frequency in THz.

- **Ada call:** `Optical.Wavelength_From_Frequency_Um`, with `function Wavelength_From_Frequency_Um (Frequency_Thz : Real) return Real_Result`
- **Parameters:** `Frequency_Thz`: frequency.
- **Units:** Input in THz. Result in um.
- **Limits:** Frequency_Thz > 0 and finite.
- **Result:** A `Real_Result`: `Value` when `Is_Ok`.
- **Errors:** `Invalid_Input` names the first bad input (`R.Failure.Name`). `No_Value` means that valid inputs give no finite value.
- **Example:** `R : constant Lib.Real_Result := Optical.Wavelength_From_Frequency_Um (545.0);`

Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch, evaluate, drude, lorentz

The Ada library has no Drude, Lorentz, batch or `evaluate` function. Sellmeier, Sellmeier2, Sellmeier_Derivatives, Drude_Lorentz and Tauc_Lorentz are generic packages `Sellmeier` and `Oscillator` of the library.
A formula evaluator is a generic argument of `Catalog`.

## Release notes

- 0.1.1: The Ada library has the Cauchy, Conrady, Herzberger, gas, retro, exotic, polynomial and
  formula 4 models, the Brendel-Bormann model, the derived values, the 13 materials, the data
  loaders, table interpolation and the unit conversions. It is not published yet.

## Licence

Copyright (c) 2026 Kevin J. Rice. MIT licence or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
