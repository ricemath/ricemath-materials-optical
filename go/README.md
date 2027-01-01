# materialsoptical, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/materials-optical.svg)](https://pkg.go.dev/ricemath.com/materials-optical)

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

This page is for the Go package `materialsoptical` (module `ricemath.com/materials-optical`). It is a pure Go port of the Rust crate `ricemath-materials-optical`. It has 46 functions.

## Install

Install the module with `go get ricemath.com/materials-optical@v0.1.2`. Or build the package from a checkout of the repository.

- **Go version:** Go 1.24 or newer (the `go` line of `go.mod`).
- **Platforms:** any platform that Go supports. The package is pure Go. It needs no cgo, no C compiler and no other module. The tests build it for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.

1. Clone the repository. The Go module is in its folder `go/`.
2. In your own module, tell Go where the checkout is. This makes a `go.work` file:

```sh
go work init .
go work use /path/to/ricemath-materials-optical/go
```

3. Import the package:

```go
import materialsoptical "ricemath.com/materials-optical"
```

To check the checkout, run `go build ./...` and `go test ./...` in its folder `go/`.

## Quick start

This program calls one function and prints the result. It gives the relative permittivity of a metal (how the metal answers an electric field) at one frequency:

```go
package main

import (
	"fmt"

	materialsoptical "ricemath.com/materials-optical"
)

func main() {
	eps, err := materialsoptical.BrendelBormann(0.3, 9.0, 0.8, 0.05, [][4]float64{{0.03, 0.9, 0.2, 0.3}, {0.1, 2.5, 0.8, 0.6}})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("eps = %.10g %.10g\n", eps.Re, eps.Im)
}
```

Output:

```text
eps = -693.5912291 119.1607215
```

This program shows an error. A negative wavelength is not valid, so the function returns an `*InvalidInputError`:

```go
package main

import (
	"errors"
	"fmt"

	materialsoptical "ricemath.com/materials-optical"
)

func main() {
	// A wavelength of 0 or less is not valid.
	_, err := materialsoptical.Conrady(-0.55, 1.5, 0.004, 0.0001)
	var invalid *materialsoptical.InvalidInputError
	switch {
	case errors.As(err, &invalid):
		fmt.Printf("bad input %s: %s\n", invalid.Name, invalid.Reason)
	case errors.Is(err, materialsoptical.ErrNoValue):
		fmt.Println("no finite value")
	case err != nil:
		fmt.Println("other error:", err)
	}
	fmt.Println(errors.Is(err, materialsoptical.ErrInvalidInput))
}
```

Output:

```text
bad input lambda: must be finite and greater than 0
true
```

## Functions

Every function that can fail returns `(value, error)`. Check the error before you use the value. The functions are generic: the type `T` is `float64` or `float32`. See [Number types](#number-types). The example numbers are test numbers. They are not data of a real material, unless the example says so.

| Go function | Use |
|---|---|
| [`Sellmeier`](#sellmeier) | Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. |
| [`Sellmeier2`](#sellmeier2) | Tells you the refractive index at one wavelength for the second Sellmeier form. |
| [`Polynomial`](#polynomial) | Tells you the refractive index when the material is given as a power series. |
| [`Formula4`](#formula4) | Tells you the refractive index for formula 4 of the database. |
| [`Cauchy`](#cauchy) | Tells you the refractive index from a Cauchy power series. |
| [`Conrady`](#conrady) | Tells you the refractive index from the three Conrady numbers of a glass. |
| [`Herzberger`](#herzberger) | Tells you the refractive index from the six Herzberger numbers. |
| [`Gas`](#gas) | Tells you the refractive index of a gas at one wavelength. |
| [`Retro`](#retro) | Tells you the refractive index for formula 8 of the database. |
| [`Exotic`](#exotic) | Tells you the refractive index for formula 9 of the database. |
| [`Evaluate`](#evaluate) | Tells you the refractive index for any of the nine database formulas, when you know the formula number. |
| [`SellmeierDerivatives`](#sellmeierderivatives) | Tells you the refractive index and how fast it changes with the wavelength, in one call. |
| [`CauchyDerivatives`](#cauchyderivatives) | Tells you the refractive index of the `cauchy` formula and how fast it changes with the wavelength, in one call. |
| [`ConradyDerivatives`](#conradyderivatives) | Tells you the refractive index of the `conrady` formula and how fast it changes with the wavelength, in one call. |
| [`HerzbergerDerivatives`](#herzbergerderivatives) | Tells you the refractive index of the `herzberger` formula and how fast it changes with the wavelength, in one call. |
| [`GasDerivatives`](#gasderivatives) | Tells you the refractive index of the `gas` formula and how fast it changes with the wavelength, in one call. |
| [`RetroDerivatives`](#retroderivatives) | Tells you the refractive index of the `retro` formula and how fast it changes with the wavelength, in one call. |
| [`ExoticDerivatives`](#exoticderivatives) | Tells you the refractive index of the `exotic` formula and how fast it changes with the wavelength, in one call. |
| [`PolynomialDerivatives`](#polynomialderivatives) | Tells you the refractive index of the `polynomial` formula and how fast it changes with the wavelength, in one call. |
| [`Formula4Derivatives`](#formula4derivatives) | Tells you the refractive index of the `formula4` formula and how fast it changes with the wavelength, in one call. |
| [`GroupIndex`](#groupindex) | Tells you how fast a pulse of light travels in a material, as an index. |
| [`GroupVelocityDispersion`](#groupvelocitydispersion) | Tells you how much a pulse of light spreads out as it travels in a material. |
| [`DispersionParameter`](#dispersionparameter) | Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number). |
| [`AbbeNumber`](#abbenumber) | Tells you how strongly a glass spreads colours. |
| [`Drude`](#drude) | Tells you how a metal answers light of one frequency, in the Drude model. |
| [`Lorentz`](#lorentz) | Tells you how a material with bound electrons answers light of one frequency. |
| [`DrudeLorentz`](#drudelorentz) | Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. |
| [`TaucLorentz`](#tauclorentz) | Tells you how an amorphous semiconductor or insulator answers light of one photon energy, in the Tauc-Lorentz model. |
| [`BrendelBormann`](#brendelbormann) | Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. |
| [`NkFromPermittivity`](#nkfrompermittivity) | Turns a relative permittivity into the refractive index `n` and the absorption number `k`. |
| [`PermittivityFromNk`](#permittivityfromnk) | Turns a refractive index `n` and an absorption number `k` into a relative permittivity. |
| [`AbsorptionCoefficient`](#absorptioncoefficient) | Tells you how fast light fades inside a material, per unit of length. |
| [`ExtinctionCoefficient`](#extinctioncoefficient) | Tells you the extinction coefficient `k` from the absorption coefficient and the wavelength. |
| [`PhotonEnergyEv`](#photonenergyev) | Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength. |
| [`WavelengthUm`](#wavelengthum) | Tells you the wavelength of light in micrometres (um), when you know the photon energy. |
| [`WavenumberPerCm`](#wavenumberpercm) | Tells you the wavenumber, in waves per centimetre (1/cm), when you know the wavelength in micrometres. |
| [`WavelengthFromWavenumberUm`](#wavelengthfromwavenumberum) | Tells you the wavelength in micrometres (um), when you know the wavenumber in waves per centimetre (1/cm). |
| [`FrequencyThz`](#frequencythz) | Tells you the frequency of light in terahertz (THz), when you know the wavelength in micrometres. |
| [`WavelengthFromFrequencyUm`](#wavelengthfromfrequencyum) | Tells you the wavelength in micrometres (um), when you know the frequency of the light in terahertz (THz). |
| [`NewMaterial`](#newmaterial) | Gives you one of the 13 built-in material records by its place in the list. |
| [`Find`](#find) | Gives you a built-in material record by its name. |
| [`RefractiveIndex`](#refractiveindex) | Tells you the refractive index of a built-in material at one wavelength. |
| [`InterpolateNk`](#interpolatenk) | Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. |
| [`KkEps1`](#kkeps1) | Tells you the real part of the relative permittivity at one photon energy, when you have a table of how the material absorbs light. |
| [`ParseFormula`](#parseformula) | Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. |
| [`ParseTabulated`](#parsetabulated) | Reads the text of a data file that holds a table of wavelength, `n` and `k`. |

## Refractive index from a dispersion formula

### `Sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `func Sellmeier[T Float](lambda T, a T, terms [][2]T) (T, error)`
  - Single precision: `materialsoptical.Sellmeier[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset, no unit. | Any finite number. |
  | `terms` | `[][2]T` | same unit as the other inputs | a list of `[b, c]` pairs. | `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative). |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Sellmeier(0.55, 1.0, [][2]float64{{0.6961663, 0.00467915}, {0.4079426, 0.01351206}, {0.8974794, 97.934003}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.7619243
```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### `Sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `func Sellmeier2[T Float](lambda T, a T, terms [][2]T) (T, error)`
  - Single precision: `materialsoptical.Sellmeier2[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset, no unit. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[b, c]` pairs. | Both numbers are finite. A negative `c` is allowed. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Sellmeier2(0.55, 1.0, [][2]float64{{0.6961663, 0.00467915}, {0.4079426, 0.01351206}, {0.8974794, 97.934003}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.7695592
```

- **Method:** It adds one term for each pair and takes the square root.

### `Polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `func Polynomial[T Float](lambda T, a T, terms [][2]T) (T, error)`
  - Single precision: `materialsoptical.Polynomial[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Polynomial(0.55, 2.0, [][2]float64{{0.5, 2}, {-0.01, -2}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.455401
```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### `Formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `func Formula4[T Float](lambda T, c [17]T) (T, error)`
  - Single precision: `materialsoptical.Formula4[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[17]T` | none | 17 coefficients. | Each is finite. The 4th and the 8th are also not negative. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Formula4(0.55, [17]float64{1.5, 0.5, 2, 0.01, 1, 0.3, 2, 0.04, 1, 0.01, 1})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.5389309
```

- **Method:** It adds two rational terms and a power series, and takes the square root.

### `Cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `func Cauchy[T Float](lambda T, a T, terms [][2]T) (T, error)`
  - Single precision: `materialsoptical.Cauchy[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | the constant term. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Cauchy(0.55, 1.5, [][2]float64{{0.004, -2}, {0.0001, -4}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.514316
```

- **Method:** It adds each coefficient times the wavelength to its power.

### `Conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `func Conrady[T Float](lambda T, a T, b T, c T) (T, error)`
  - Single precision: `materialsoptical.Conrady[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | the three Conrady numbers. | Each is finite. |
  | `b` | `T` | none | the three Conrady numbers. | Each is finite. |
  | `c` | `T` | none | the three Conrady numbers. | Each is finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Conrady(0.55, 1.5, 0.004, 0.0001)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.5080832
```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### `Herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `func Herzberger[T Float](lambda T, c [6]T) (T, error)`
  - Single precision: `materialsoptical.Herzberger[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[6]T` | none | 6 coefficients. | Each is finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Herzberger(0.55, [6]float64{1.5, 0.004, 0.02, 0.0001, 0.00001, 0.000001})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.7800303
```

- **Method:** It adds two rational terms and three power terms.

### `Gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `func Gas[T Float](lambda T, a T, terms [][2]T) (T, error)`
  - Single precision: `materialsoptical.Gas[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[strength, resonance]` pairs. | Both are finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Gas(0.55, 0.0, [][2]float64{{0.05792105, 238.0185}, {0.00167917, 57.362}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.0002778
```

- **Method:** It adds one resonance term for each pair to the constant.

### `Retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `func Retro[T Float](lambda T, c [4]T) (T, error)`
  - Single precision: `materialsoptical.Retro[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[4]T` | none | 4 coefficients. | Each is finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Retro(0.55, [4]float64{0.1, 0.5, 0.02, 0.3})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
2.9924625
```

- **Method:** It solves the Lorentz-Lorenz form for the index.

### `Exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `func Exotic[T Float](lambda T, c [6]T) (T, error)`
  - Single precision: `materialsoptical.Exotic[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[6]T` | none | 6 coefficients. | Each is finite. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Exotic(0.55, [6]float64{2.0, 0.5, 0.1, 0.01, 0.2, 0.05})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
2.1188265
```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### `Evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `func Evaluate[T Float](formula uint8, coefficients []T, lambda T) (T, error)`
  - Single precision: `materialsoptical.Evaluate[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | `uint8` | none | the formula number, from 1 to 9. | none |
  | `coefficients` | `[]T` | none | the list `C1`, `C2` and so on. | At most 17 numbers. Missing numbers count as 0. |
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Evaluate(1, []float64{0.0, 0.6961663, 0.0684043, 0.4079426, 0.1162414, 0.8974794, 9.896161}, 0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.4599109
```

- **Method:** It sends the numbers to the function for that formula.

## Derivatives of the refractive index

### `SellmeierDerivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func SellmeierDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error)`
  - Single precision: `materialsoptical.SellmeierDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset, no unit. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[b, c]` pairs. | `b` is finite. `c` is finite and not negative. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.SellmeierDerivatives(0.55, 1.0, [][2]float64{{0.6961663, 0.00467915}, {0.4079426, 0.01351206}, {0.8974794, 97.934003}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.7619243
dn/dlambda = -0.00033560053
d2n/dlambda2 = 0.0016191719
```

- **Method:** It differentiates the Sellmeier sum term by term.

### `CauchyDerivatives`

- **In plain words:** Tells you the refractive index of the `cauchy` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func CauchyDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error)`
  - Single precision: `materialsoptical.CauchyDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | the constant term. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.CauchyDerivatives(0.55, 1.5, [][2]float64{{0.004, -2}, {0.0001, -4}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.514316
dn/dlambda = -0.05603194
d2n/dlambda2 = 0.33452983
```

- **Method:** It differentiates the series of `cauchy` with respect to the wavelength, term by term.

### `ConradyDerivatives`

- **In plain words:** Tells you the refractive index of the `conrady` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func ConradyDerivatives[T Float](lambda T, a T, b T, c T) ([3]T, error)`
  - Single precision: `materialsoptical.ConradyDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | the three Conrady numbers. | Each is finite. |
  | `b` | `T` | none | the three Conrady numbers. | Each is finite. |
  | `c` | `T` | none | the three Conrady numbers. | Each is finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.ConradyDerivatives(0.55, 1.5, 0.004, 0.0001)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.5080832
dn/dlambda = -0.018380601
d2n/dlambda2 = 0.090281554
```

- **Method:** It differentiates the series of `conrady` with respect to the wavelength, term by term.

### `HerzbergerDerivatives`

- **In plain words:** Tells you the refractive index of the `herzberger` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func HerzbergerDerivatives[T Float](lambda T, c [6]T) ([3]T, error)`
  - Single precision: `materialsoptical.HerzbergerDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[6]T` | none | 6 coefficients. | Each is finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.HerzbergerDerivatives(0.55, [6]float64{1.5, 0.004, 0.02, 0.0001, 0.00001, 0.000001})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.7800303
dn/dlambda = -2.1855618
d2n/dlambda2 = 22.068196
```

- **Method:** It differentiates the series of `herzberger` with respect to the wavelength, term by term.

### `GasDerivatives`

- **In plain words:** Tells you the refractive index of the `gas` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func GasDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error)`
  - Single precision: `materialsoptical.GasDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[strength, resonance]` pairs. | Both are finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.GasDerivatives(0.55, 0.0, [][2]float64{{0.05792105, 238.0185}, {0.00167917, 57.362}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.0002778
dn/dlambda = -1.9546668e-05
d2n/dlambda2 = 0.00011098516
```

- **Method:** It differentiates the series of `gas` with respect to the wavelength, term by term.

### `RetroDerivatives`

- **In plain words:** Tells you the refractive index of the `retro` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func RetroDerivatives[T Float](lambda T, c [4]T) ([3]T, error)`
  - Single precision: `materialsoptical.RetroDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[4]T` | none | 4 coefficients. | Each is finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.RetroDerivatives(0.55, [4]float64{0.1, 0.5, 0.02, 0.3})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 2.9924625
dn/dlambda = 1.284424
d2n/dlambda2 = 10.761115
```

- **Method:** It differentiates the series of `retro` with respect to the wavelength, term by term.

### `ExoticDerivatives`

- **In plain words:** Tells you the refractive index of the `exotic` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func ExoticDerivatives[T Float](lambda T, c [6]T) ([3]T, error)`
  - Single precision: `materialsoptical.ExoticDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[6]T` | none | 6 coefficients. | Each is finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.ExoticDerivatives(0.55, [6]float64{2.0, 0.5, 0.1, 0.01, 0.2, 0.05})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 2.1188265
dn/dlambda = -3.1708482
d2n/dlambda2 = 23.877471
```

- **Method:** It differentiates the series of `exotic` with respect to the wavelength, term by term.

### `PolynomialDerivatives`

- **In plain words:** Tells you the refractive index of the `polynomial` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func PolynomialDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error)`
  - Single precision: `materialsoptical.PolynomialDerivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `T` | none | a constant offset. | Any finite number. |
  | `terms` | `[][2]T` | none | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.PolynomialDerivatives(0.55, 2.0, [][2]float64{{0.5, 2}, {-0.01, -2}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.455401
dn/dlambda = 0.23024938
d2n/dlambda2 = 0.08185975
```

- **Method:** It differentiates the series of `polynomial` with respect to the wavelength, term by term.

### `Formula4Derivatives`

- **In plain words:** Tells you the refractive index of the `formula4` formula and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `func Formula4Derivatives[T Float](lambda T, c [17]T) ([3]T, error)`
  - Single precision: `materialsoptical.Formula4Derivatives[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `[17]T` | none | 17 coefficients. | Each is finite. The 4th and the 8th are also not negative. |

- **Result:** `[3]T` and an `error`. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. The array holds `[n, dn/dlambda, d2n/dlambda2]`.
- **Errors:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0; or a derivative is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Formula4Derivatives(0.55, [17]float64{1.5, 0.5, 2, 0.01, 1, 0.3, 2, 0.04, 1, 0.01, 1})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("n = %.8g\ndn/dlambda = %.8g\nd2n/dlambda2 = %.8g\n", v[0], v[1], v[2])
```

Output:

```text
n = 1.5389309
dn/dlambda = -0.079876822
d2n/dlambda2 = 0.52343626
```

- **Method:** It differentiates the series of `formula4` with respect to the wavelength, term by term.

## Derived numbers

### `GroupIndex`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `func GroupIndex[T Float](lambda T, n T, dnDlambda T) (T, error)`
  - Single precision: `materialsoptical.GroupIndex[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | same unit as the other inputs | the wavelength. | Finite and greater than 0. |
  | `n` | `T` | none | the refractive index. | Finite and greater than 0. |
  | `dnDlambda` | `T` | 1 / wavelength unit | the rate of change of `n` with the wavelength. | Finite. It uses the inverse of the wavelength unit. |

- **Result:** `T` and an `error`. The group index, no unit.
- **Errors:** An input breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.GroupIndex(0.55, 1.46, -0.03)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.4765
```

- **Method:** It subtracts the wavelength times the rate of change from the index.

### `GroupVelocityDispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `func GroupVelocityDispersion[T Float](lambda T, d2nDlambda2 T) (T, error)`
  - Single precision: `materialsoptical.GroupVelocityDispersion[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | same unit as the other inputs | the wavelength. | Finite and greater than 0. |
  | `d2nDlambda2` | `T` | same unit as the other inputs | the second rate of change of `n` with the wavelength. | Finite. |

- **Result:** `T` and an `error`. The group velocity dispersion.
- **Errors:** An input breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.GroupVelocityDispersion(0.55, 0.1)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
29.46231
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### `DispersionParameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `func DispersionParameter[T Float](lambda T, d2nDlambda2 T) (T, error)`
  - Single precision: `materialsoptical.DispersionParameter[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | same unit as the other inputs | the wavelength. | Finite and greater than 0. |
  | `d2nDlambda2` | `T` | same unit as the other inputs | the second rate of change of `n` with the wavelength. | Finite. |

- **Result:** `T` and an `error`. The dispersion parameter.
- **Errors:** An input breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.DispersionParameter(1.55, 0.002)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
-10.340487
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### `AbbeNumber`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `func AbbeNumber[T Float](nd T, nf T, nc T) (T, error)`
  - Single precision: `materialsoptical.AbbeNumber[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nd` | `T` | none | the index at the yellow d line. | Finite and greater than 0. |
  | `nf` | `T` | none | the index at the blue F line. | Finite and greater than 0. |
  | `nc` | `T` | none | the index at the red C line. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The Abbe number, no unit.
- **Errors:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.AbbeNumber(1.5168, 1.5224, 1.5143)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
63.802469
```

- **Method:** It divides `n_d - 1` by `n_f - n_c`. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

## Models of light and electrons

### `Drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `func Drude[T Float](omega T, epsInf T, omegaP T, gamma T) (Complex[T], error)`
  - Single precision: `materialsoptical.Drude[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `T` | same unit as the other inputs | the frequency. | Finite and greater than 0. |
  | `epsInf` | `T` | same unit as the other inputs | the permittivity at very high frequency. | Any finite number. |
  | `omegaP` | `T` | same unit as the other inputs | the plasma frequency. | Finite, not negative. |
  | `gamma` | `T` | same unit as the other inputs | the damping. | Finite, not negative. All frequencies use the same unit. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; or a result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Drude(2.0, 1.0, 9.0, 0.05)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
-19.237352 0.50593379
```

- **Method:** It subtracts the free-electron term from the high-frequency value.

### `Lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `func Lorentz[T Float](omega T, epsInf T, oscillators [][3]T) (Complex[T], error)`
  - Single precision: `materialsoptical.Lorentz[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `T` | same unit as the other inputs | the frequency. | Finite and greater than 0. |
  | `epsInf` | `T` | same unit as the other inputs | the permittivity at very high frequency. | Any finite number. |
  | `oscillators` | `[][3]T` | same unit as the other inputs | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.Lorentz(2.0, 1.0, [][3]float64{{0.5, 3.0, 0.2}, {1.2, 6.0, 0.5}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
1.1368275 0.0091198573
```

- **Method:** It adds one resonance term for each row to the high-frequency value.

### `DrudeLorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `func DrudeLorentz[T Float](omega T, omegaP T, f0 T, gamma0 T, oscillators [][3]T) (Complex[T], error)`
  - Single precision: `materialsoptical.DrudeLorentz[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `T` | same unit as the other inputs | the frequency. | Finite and greater than 0. |
  | `omegaP` | `T` | same unit as the other inputs | the plasma frequency. | Finite, not negative. |
  | `f0` | `T` | none | the strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `T` | none | the damping of that term. | Finite, not negative. |
  | `oscillators` | `[][3]T` | same unit as the other inputs | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.DrudeLorentz(2.0, 9.0, 0.8, 0.05, [][3]float64{{0.5, 3.0, 0.2}, {1.2, 6.0, 0.5}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
-4.1068551 1.1434555
```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

### `TaucLorentz`

- **In plain words:** Tells you how an amorphous semiconductor or insulator answers light of one photon energy, in the Tauc-Lorentz model. Use it for thin films that have a band gap.

- **Call:** `func TaucLorentz[T Float](energy T, epsInf T, a T, e0 T, c T, eg T) (Complex[T], error)`
  - Single precision: `materialsoptical.TaucLorentz[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `T` | eV | the photon energy, in eV. | Finite and greater than 0. |
  | `epsInf` | `T` | none | the permittivity at very high energy, no unit. | Any finite number. |
  | `a` | `T` | eV | the strength of the absorption peak, in eV. | Finite, not negative. |
  | `e0` | `T` | eV | the energy of the peak, in eV. | Finite and greater than 0. |
  | `c` | `T` | eV | the width of the peak, in eV. | Finite and greater than 0. It must be less than twice `e0`. |
  | `eg` | `T` | eV | the band gap, in eV. | Finite, not negative. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; `c` is not less than twice `e0`; or a part of the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.TaucLorentz(2.0, 1.0, 100.0, 3.5, 1.5, 1.2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
16.595446 2.1800487
```

- **Method:** The imaginary part is a Tauc band edge times a Lorentz peak, and it is 0 at or below the gap. The real part follows from the Kramers-Kronig relation.

### `BrendelBormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `func BrendelBormann[T Float](omega, omegaP, f0, gamma0 T, oscillators [][4]T) (Complex[T], error)`
  - Single precision: `materialsoptical.BrendelBormann[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `T` | same unit as the other inputs | the frequency. | Finite and greater than 0. |
  | `omegaP` | `T` | same unit as the other inputs | the plasma frequency. | Finite, not negative. |
  | `f0` | `T` | none | the strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `T` | none | the damping of that term. | Finite, not negative. |
  | `oscillators` | `[][4]T` | same unit as the other inputs | rows of `[strength, resonance frequency, damping, width]`. | The strength is finite. The resonance and the damping are not negative. The width is above 0. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; or a part of the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.BrendelBormann(0.3, 9.0, 0.8, 0.05, [][4]float64{{0.03, 0.9, 0.2, 0.3}, {0.1, 2.5, 0.8, 0.6}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
-693.59123 119.16072
```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

## Conversions of optical numbers

### `NkFromPermittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `func NkFromPermittivity[T Float](eps Complex[T]) (Complex[T], error)`
  - Single precision: `materialsoptical.NkFromPermittivity[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `eps` | `Complex[T]` | none | the complex relative permittivity. | The real part is finite. The imaginary part is finite and not negative. |

- **Result:** `Complex[T]` and an `error`. A complex number: `n` (real part) and `k` (imaginary part). The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** A part of the input breaks its rule; or a part of the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.NkFromPermittivity(materialsoptical.NewComplex(2.25, 0.1))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
1.5003701 0.03332511
```

- **Method:** It takes the complex square root of the permittivity.

### `PermittivityFromNk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `func PermittivityFromNk[T Float](n T, k T) (Complex[T], error)`
  - Single precision: `materialsoptical.PermittivityFromNk[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `T` | none | the refractive index. | Finite, not negative. |
  | `k` | `T` | none | the extinction coefficient, no unit. | Finite, not negative. |

- **Result:** `Complex[T]` and an `error`. The complex relative permittivity. The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** An input breaks its rule; or a part of the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.PermittivityFromNk(1.5, 0.01)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
2.2499 0.03
```

- **Method:** It squares the complex index `n + i k`.

### `AbsorptionCoefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `func AbsorptionCoefficient[T Float](k T, lambda T) (T, error)`
  - Single precision: `materialsoptical.AbsorptionCoefficient[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `T` | none | the extinction coefficient, no unit. | Finite, not negative. |
  | `lambda` | `T` | same unit as the other inputs | the wavelength, in any unit of length. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The absorption per unit of length of the wavelength unit.
- **Errors:** An input breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.AbsorptionCoefficient(0.01, 0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
0.22847947
```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### `ExtinctionCoefficient`

- **In plain words:** Tells you the extinction coefficient `k` from the absorption coefficient and the wavelength. Use it to go from a measured absorption to `k`.

- **Call:** `func ExtinctionCoefficient[T Float](alpha T, lambda T) (T, error)`
  - Single precision: `materialsoptical.ExtinctionCoefficient[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | 1 / wavelength unit | the absorption coefficient, in the inverse of the wavelength unit. | Finite, not negative. |
  | `lambda` | `T` | same unit as the other inputs | the wavelength, in any unit of length. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The extinction coefficient `k`, a number without a unit.
- **Errors:** `alpha` is not finite or is negative; the wavelength is not finite or not above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.ExtinctionCoefficient(0.5, 0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
0.021883805
```

- **Method:** It multiplies `alpha` by the wavelength and divides by 4 times pi.

### `PhotonEnergyEv`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `func PhotonEnergyEv[T Float](lambdaUm T) (T, error)`
  - Single precision: `materialsoptical.PhotonEnergyEv[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambdaUm` | `T` | um | the vacuum wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** `T` and an `error`. The energy in eV.
- **Errors:** The wavelength breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.PhotonEnergyEv(0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
2.2542582
```

- **Method:** It divides a constant by the wavelength.

### `WavelengthUm`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `func WavelengthUm[T Float](energyEv T) (T, error)`
  - Single precision: `materialsoptical.WavelengthUm[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energyEv` | `T` | eV | the photon energy, in eV. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The vacuum wavelength in um.
- **Errors:** The energy breaks its rule; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.WavelengthUm(2.25)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
0.55104088
```

- **Method:** It divides a constant by the energy.

### `WavenumberPerCm`

- **In plain words:** Tells you the wavenumber, in waves per centimetre (1/cm), when you know the wavelength in micrometres. Infrared work often uses this unit.

- **Call:** `func WavenumberPerCm[T Float](lambdaUm T) (T, error)`
  - Single precision: `materialsoptical.WavenumberPerCm[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambdaUm` | `T` | um | the vacuum wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** `T` and an `error`. The wavenumber in 1/cm.
- **Errors:** The wavelength is not finite or not above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.WavenumberPerCm(0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
18181.818
```

- **Method:** It divides 10000 by the wavelength.

### `WavelengthFromWavenumberUm`

- **In plain words:** Tells you the wavelength in micrometres (um), when you know the wavenumber in waves per centimetre (1/cm).

- **Call:** `func WavelengthFromWavenumberUm[T Float](wavenumberPerCm T) (T, error)`
  - Single precision: `materialsoptical.WavelengthFromWavenumberUm[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavenumberPerCm` | `T` | 1/cm | the wavenumber, in 1/cm. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The vacuum wavelength in um.
- **Errors:** The wavenumber is not finite or not above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.WavelengthFromWavenumberUm(10000.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1
```

- **Method:** It divides 10000 by the wavenumber.

### `FrequencyThz`

- **In plain words:** Tells you the frequency of light in terahertz (THz), when you know the wavelength in micrometres.

- **Call:** `func FrequencyThz[T Float](lambdaUm T) (T, error)`
  - Single precision: `materialsoptical.FrequencyThz[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambdaUm` | `T` | um | the vacuum wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** `T` and an `error`. The frequency in THz.
- **Errors:** The wavelength is not finite or not above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.FrequencyThz(0.55)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
545.0772
```

- **Method:** It divides the speed of light, 299.792458 um THz, by the wavelength.

### `WavelengthFromFrequencyUm`

- **In plain words:** Tells you the wavelength in micrometres (um), when you know the frequency of the light in terahertz (THz).

- **Call:** `func WavelengthFromFrequencyUm[T Float](frequencyThz T) (T, error)`
  - Single precision: `materialsoptical.WavelengthFromFrequencyUm[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequencyThz` | `T` | THz | the frequency, in THz. | Finite and greater than 0. |

- **Result:** `T` and an `error`. The vacuum wavelength in um.
- **Errors:** The frequency is not finite or not above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.WavelengthFromFrequencyUm(500.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
0.59958492
```

- **Method:** It divides the speed of light, 299.792458 um THz, by the frequency.

## Built-in materials, data files and tables

### `NewMaterial`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `func NewMaterial(index int) *Material`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `int` | none | the place in the list, from 0 to 12. | none |

- **Result:** `*Material`. The record, or nothing when the place does not exist. The fields are `Name` (the exact name), `Formula` (the formula number, 1 to 9), `Coefficients` (`[]float64`, the numbers C1, C2 and so on), `RangeUm` (`[2]float64`, the first and the last wavelength in um) and `References` (the paper that gives the numbers).
- **Errors:** It gives no error value. It returns `nil` when the place or the name does not exist. Test it with `m == nil`.
- **Example:**

```go
m := materialsoptical.NewMaterial(0)
if m == nil {
	fmt.Println("no record")
	return
}
fmt.Println(m.Name, m.Formula, m.RangeUm)
fmt.Println(materialsoptical.NewMaterial(13) == nil)
```

Output:

```text
fused_silica 1 [0.21 6.7]
true
```

- **Method:** It reads one place in the table of records.

### `Find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `func Find(name string) *Material`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | `string` | none | the exact name of the record. | Capital letters and spaces count. |

- **Result:** `*Material`. The record, or nothing when the name is not in the table. The fields are `Name` (the exact name), `Formula` (the formula number, 1 to 9), `Coefficients` (`[]float64`, the numbers C1, C2 and so on), `RangeUm` (`[2]float64`, the first and the last wavelength in um) and `References` (the paper that gives the numbers).
- **Errors:** It gives no error value. It returns `nil` when the place or the name does not exist. Test it with `m == nil`.
- **Example:**

```go
m := materialsoptical.Find("silicon")
if m == nil {
	fmt.Println("not found")
	return
}
fmt.Println(m.Name, m.Formula, m.RangeUm)
fmt.Println(materialsoptical.Find("Silicon") == nil)
```

Output:

```text
silicon 1 [1.36 11]
true
```

- **Method:** It compares the name with the name of each record.

### `RefractiveIndex`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `func RefractiveIndex[T Float](material *Material, lambdaUm T) (T, error)`
  - Single precision: `materialsoptical.RefractiveIndex[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `material` | `*Material` | none | a record from `find` or `material`. | none |
  | `lambdaUm` | `T` | um | the wavelength, in micrometres (um). | Finite and inside the range of the record. |

- **Result:** `T` and an `error`. The refractive index, a number without a unit.
- **Errors:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails. A nil record or a wavelength outside the range of the record gives an `*InvalidInputError`. Any other broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
m := materialsoptical.Find("fused_silica")
v, err := materialsoptical.RefractiveIndex(m, 0.5876)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.4584623
```

- **Method:** It checks the range and then runs the formula of the record.

### `InterpolateNk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `func InterpolateNk[T Float](lambda T, table [][3]T) (Complex[T], error)`
  - Single precision: `materialsoptical.InterpolateNk[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `T` | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `table` | `[][3]T` | same unit as the other inputs | rows of `[wavelength, n, k]`. | The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table. |

- **Result:** `Complex[T]` and an `error`. A complex number: `n` (the real part) and `k` (the imaginary part). The field `Re` is the real part. The field `Im` is the imaginary part.
- **Errors:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.InterpolateNk(0.5, [][3]float64{{0.4, 1.50, 0.00}, {0.6, 1.60, 0.10}, {0.8, 1.70, 0.20}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g %.8g\n", v.Re, v.Im)
```

Output:

```text
1.55 0.05
```

- **Method:** It draws a straight line between the two rows that surround the wavelength.

### `KkEps1`

- **In plain words:** Tells you the real part of the relative permittivity at one photon energy, when you have a table of how the material absorbs light. Use it to get the bending of light from the absorption.

- **Call:** `func KkEps1[T Float](energy T, epsInf T, table [][2]T) (T, error)`
  - Single precision: `materialsoptical.KkEps1[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy` | `T` | none | the photon energy, in the unit of the table. | Finite and greater than 0. |
  | `epsInf` | `T` | none | the permittivity at very high energy, no unit. | Any finite number. |
  | `table` | `[][2]T` | none | rows of `[energy, loss]`. | The energies are above 0 and rise from row to row. The loss is the imaginary part of the permittivity, finite and not negative. There are at least 2 rows. |

- **Result:** `T` and an `error`. The real part of the relative permittivity, a number without a unit.
- **Errors:** An input or a table row breaks its rule; the energy is an end energy of the table where the loss is above 0; or the result is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
v, err := materialsoptical.KkEps1(2.5, 1.0, [][2]float64{{1, 0}, {2, 0.5}, {3, 0.5}, {4, 0}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.8g\n", v)
```

Output:

```text
1.0647636
```

- **Method:** It integrates the loss table row by row with the Kramers-Kronig relation, which links the real part to the imaginary part.

### `ParseFormula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `func ParseFormula[T Float](text string) (FormulaEntry[T], error)`
  - Single precision: `materialsoptical.ParseFormula[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `string` | same unit as the other inputs | the file text. | It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers. |

- **Result:** `FormulaEntry[T]` and an `error`. An entry with the formula number, the range, 17 coefficients, the count and the reference. The fields are `Formula` (`uint8`), `RangeUm` (`[2]T`, in um), `Coefficients` (`[17]T`, zero-padded), `Count` (`int`, how many numbers the text gave) and `References` (`string`).
- **Errors:** The text is not in the expected form; a field is missing; or a number is not finite. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
text := `DATA:
  - type: formula 1
    wavelength_range: 0.21 6.7
    coefficients: 0 0.6961663 0.0684043 0.4079426 0.1162414 0.8974794 9.896161
`
e, err := materialsoptical.ParseFormula[float64](text)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Println(e.Formula, e.RangeUm, e.Count, e.Coefficients[1])
```

Output:

```text
1 [0.21 6.7] 7 0.6961663
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### `ParseTabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `func ParseTabulated[T Float](text string, out [][3]T) (int, error)`
  - Single precision: `materialsoptical.ParseTabulated[float32](...)`. The arguments and the result then use `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `string` | none | the file text with rows of three numbers. | none |
  | `out` | `[][3]T` | none | a space for the rows that you give. | It must be large enough. |

- **Result:** `int` and an `error`. The number of rows that it wrote into `out`.
- **Errors:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small. A broken limit gives an `*InvalidInputError`; its field `Name` names the input to correct. A valid input that has no finite result gives a `*NoValueError`. Test with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- **Example:**

```go
text := `DATA:
  - type: tabulated nk
    data: |
      0.4 1.50 0.00
      0.6 1.60 0.10
      0.8 1.70 0.20
`
rows := make([][3]float64, 8)
n, err := materialsoptical.ParseTabulated(text, rows)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Println(n, rows[:n])
```

Output:

```text
3 [[0.4 1.5 0] [0.6 1.6 0.1] [0.8 1.7 0.2]]
```

- **Method:** It reads the rows in order and writes them into the space that you give.

## Errors

A function that can fail returns `(value, error)`.

- `ErrInvalidInput` is the error for an input that breaks a limit. The type `*InvalidInputError` has the fields `Name` (the input) and `Reason`.
- `ErrNoValue` is the error for valid inputs that give no finite value: a pole, a square that is not positive, or an overflow. The type `*NoValueError` has the field `Reason`.
- Test the kind with `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)`.
- Read the details with `errors.As(err, &invalid)`, where `invalid` has the type `*materialsoptical.InvalidInputError`. Do the same with `*materialsoptical.NoValueError`.
- The functions check the inputs in the order of the call. The first broken input gives the error.
- `Find` and `NewMaterial` give `nil` and no error when the name or the place does not exist.

## Number types

- `Float` is the set of types `float32` and `float64`, and named types that use them. Most functions take a type parameter `T Float`. Go infers `T` from the arguments. A plain number such as `0.55` is `float64`. Write `[float32]` after the name to use single precision.
- `Complex[T]` holds a complex value with the fields `Re` and `Im`. Make one with `NewComplex(re, im)`. `ComplexReal(re)` makes one with the imaginary part 0.
- `Material` and `FormulaEntry[T]` hold material records. A `Material` always uses `float64`.
- `Version` is the version of the library, as a string.
- A wavelength has the unit of the coefficients. For the built-in materials it is micrometres (um).

## Accuracy

The Go code follows the steps of the Rust crate. Go `math` functions differ from `libm`, and `float32` operations calculate in `float64`. A result can differ from Rust in the last bits. The tests compare every function with a set of reference values from the repository. They keep each result inside the tolerance of its row, in `float64` and in `float32`. The largest errors for each function are in the validation report of the repository.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `cauchy_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |
| `herzberger_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |
| `gas_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |
| `retro_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |
| `exotic_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |
| `formula4_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

- **Released:** Go module `ricemath.com/materials-optical` v0.1.2 is on proxy.golang.org. Install it with `go get ricemath.com/materials-optical@v0.1.2`, or build it from a checkout, as the Install section shows.
- **0.1.2 (planned tag `go/v0.1.2`):** the first Go release. It has all 46 functions of this page: dispersion formulas and their derivatives, permittivity models, optical conversions, interpolation, the Kramers-Kronig function, the loader and the 13 built-in materials. The Go version is the version of the Rust crate.
- Version v0 makes no promise of a stable interface.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

## Technical notes

- A release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. The file [go/CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/CHANGELOG.md) holds the history of the module.
- The package documentation is at https://pkg.go.dev/ricemath.com/materials-optical. The maintainer notes are in [docs/go.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/go.md).
- The Go tests replay the fixture rows of the repository in `float64` and `float32`. `go/readme_pages_test.go` builds and runs each example of this page and compares its output with the text block after it.
- For the document checks, run `go test -race -run 'Example|Docs|Readme' -v ./...` in the folder `go/`.
- The complete check is `tools/gate.sh` in the root of the repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
