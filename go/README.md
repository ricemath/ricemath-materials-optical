# materialsoptical

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/materials-optical.svg)](https://pkg.go.dev/ricemath.com/materials-optical)

This package calculates the optical dispersion of materials: refractive index, extinction coefficient, permittivity models, derivatives and unit conversions.
It is a port of the Rust crate of this repository, `ricemath-materials-optical`.

## Install

```sh
go get ricemath.com/materials-optical@latest
```

The module needs the Go version of the `go` line in `go.mod` (Go 1.24) or newer.
It needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Cauchy`, `Conrady`, `Herzberger`, `Gas`, `Retro`, `Exotic` | Refractive index from a dispersion formula. |
| `Sellmeier`, `Sellmeier2`, `Polynomial`, `Formula4` | Refractive index from a dispersion formula. |
| `CauchyDerivatives`, `ConradyDerivatives`, `HerzbergerDerivatives`, `GasDerivatives`, `RetroDerivatives`, `ExoticDerivatives`, `PolynomialDerivatives`, `Formula4Derivatives`, `SellmeierDerivatives` | Derivative triple `[n, dn/dlambda, d2n/dlambda2]`. |
| `GroupIndex`, `GroupVelocityDispersion`, `DispersionParameter`, `AbbeNumber` | Dispersion quantities. |
| `Drude`, `Lorentz`, `DrudeLorentz`, `TaucLorentz`, `BrendelBormann` | Complex permittivity models. |
| `NkFromPermittivity`, `PermittivityFromNk`, `AbsorptionCoefficient`, `ExtinctionCoefficient` | Conversions between permittivity, n, k and absorption. |
| `PhotonEnergyEv`, `WavelengthUm`, `WavenumberPerCm`, `WavelengthFromWavenumberUm`, `FrequencyThz`, `WavelengthFromFrequencyUm` | Unit conversions. |
| `Evaluate`, `RefractiveIndex`, `InterpolateNk`, `KkEps1` | Formula dispatch, material evaluation, interpolation and Kramers-Kronig. |
| `ParseFormula`, `ParseTabulated` | Read refractiveindex.info YAML text. |
| `NewMaterial`, `Find`, `Material`, `FormulaEntry` | The 13 built-in material records. |
| `Float`, `Complex`, `NewComplex`, `ComplexReal` | Types and constructors. |
| `Version` | Library version. |

## Errors

A function that can fail returns `(value, error)`.
Use `errors.Is(err, materialsoptical.ErrInvalidInput)` or `errors.Is(err, materialsoptical.ErrNoValue)` to classify the error.
Use `errors.As` with `*InvalidInputError` (`Name`, `Reason`) or `*NoValueError` (`Reason`) to read the details.
NoValue means that valid inputs give no finite value: a pole, a nonpositive n² or an overflow.

## Accuracy

The Go code follows the steps of the Rust crate.
Go `math` functions differ from `libm`, and float32 operations calculate in float64.
Results can differ in the last bits and are not bit-identical to Rust.
The tests replay the fixture rows of the repository and keep every result inside the tolerance of its row.

## Versions

A release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`.
The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/materials-optical
- https://github.com/ricemath/ricemath-materials-optical/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
