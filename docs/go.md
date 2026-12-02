# Pure Go package materialsoptical

## Status

Every public Rust function has a pure Go port. It is not published.
Material data shares the Rust crate's [release checks](release-checklist-0.1.md).

| Go row | Status |
|---|---|
| Part 1 | done |
| Part 2 | done |
| Part 3 | done |
| Part 4 | done |
| Part 5 | done |
| Part 6 | done |
| Part 7 | done |
| Part 8: document, examples and README | done |

## Use

Module `github.com/ricemath/ricemath-materials-optical-rust/go`, package `materialsoptical`,
requires Go 1.24 or newer and uses the standard library only.
Use a clone with a `replace` line in your application's `go.mod` (adjust the path):

```go
module example.com/optics

go 1.24

require github.com/ricemath/ricemath-materials-optical-rust/go v0.0.0

replace github.com/ricemath/ricemath-materials-optical-rust/go => ../ricemath-materials-optical-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-materials-optical-rust/go"
```

## API

The type set `Float` (`~float32 | ~float64`) supports both precisions and named types.
Use one precision per call; `Cauchy[float32](...)` selects single precision.
Fallible functions return `(value, error)`; check the error before using the value.

The table follows the 46-function Rust-to-Go test map. U is the coefficient wavelength
unit, normally micrometres (um) for refractiveindex.info. Index n, extinction k and
relative permittivity are dimensionless. Derivative triples `[n, dn/dlambda, d2n/dlambda2]`
have units 1, U⁻¹ and U⁻². Coefficients carry the units required by their formula.

| Rust function | Go function | Units and result |
|---|---|---|
| `brendel_bormann` | `BrendelBormann` | Frequencies in any one common unit; complex permittivity. |
| `cauchy` | `Cauchy` | Wavelength U; n. |
| `conrady` | `Conrady` | Wavelength um; n. |
| `herzberger` | `Herzberger` | Wavelength um; n (formula constant uses um²). |
| `cauchy_derivatives` | `CauchyDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `conrady_derivatives` | `ConradyDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `herzberger_derivatives` | `HerzbergerDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `group_index` | `GroupIndex` | Wavelength U and derivative U⁻¹; dimensionless group index. |
| `group_velocity_dispersion` | `GroupVelocityDispersion` | Wavelength um, second derivative um⁻²; ps²/km. |
| `dispersion_parameter` | `DispersionParameter` | Wavelength um, second derivative um⁻²; ps/(nm km). |
| `abbe_number` | `AbbeNumber` | Dimensionless indices and Abbe number. |
| `gas` | `Gas` | Wavelength U; n. |
| `retro` | `Retro` | Wavelength um; n. |
| `exotic` | `Exotic` | Wavelength um; n. |
| `gas_derivatives` | `GasDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `retro_derivatives` | `RetroDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `exotic_derivatives` | `ExoticDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `evaluate` | `Evaluate` | Wavelength U; n. |
| `parse_formula` | `ParseFormula` | YAML text; FormulaEntry with um range. |
| `parse_tabulated` | `ParseTabulated` | YAML text and caller buffer; count of [um, n, k] rows. |
| `material` | `NewMaterial` | Integer index; independent *Material or nil. |
| `find` | `Find` | Exact name; independent *Material or nil. |
| `refractive_index` | `RefractiveIndex` | Material and wavelength um; n inside the inclusive range. |
| `nk_from_permittivity` | `NkFromPermittivity` | Complex permittivity; Complex with Re=n, Im=k. |
| `permittivity_from_nk` | `PermittivityFromNk` | n and k; complex permittivity. |
| `absorption_coefficient` | `AbsorptionCoefficient` | k and wavelength U; absorption U⁻¹. |
| `photon_energy_ev` | `PhotonEnergyEv` | Wavelength um; energy eV. |
| `wavelength_um` | `WavelengthUm` | Energy eV; wavelength um. |
| `extinction_coefficient` | `ExtinctionCoefficient` | Absorption U⁻¹ and wavelength U; k. |
| `wavenumber_per_cm` | `WavenumberPerCm` | Wavelength um; wavenumber cm⁻¹. |
| `wavelength_from_wavenumber_um` | `WavelengthFromWavenumberUm` | Wavenumber cm⁻¹; wavelength um. |
| `frequency_thz` | `FrequencyThz` | Wavelength um; frequency THz. |
| `wavelength_from_frequency_um` | `WavelengthFromFrequencyUm` | Frequency THz; wavelength um. |
| `drude` | `Drude` | Frequencies in any one common unit; complex permittivity. |
| `lorentz` | `Lorentz` | Frequencies in any one common unit; complex permittivity. |
| `drude_lorentz` | `DrudeLorentz` | Frequencies in any one common unit; complex permittivity. |
| `tauc_lorentz` | `TaucLorentz` | Energies in one common unit (usually eV); complex permittivity. |
| `polynomial` | `Polynomial` | Wavelength U; n. |
| `formula4` | `Formula4` | Wavelength U; n. |
| `polynomial_derivatives` | `PolynomialDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `formula4_derivatives` | `Formula4Derivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `sellmeier` | `Sellmeier` | Wavelength U; n. |
| `sellmeier2` | `Sellmeier2` | Wavelength U; n. |
| `sellmeier_derivatives` | `SellmeierDerivatives` | Wavelength U; derivative triple (1, U⁻¹, U⁻²). |
| `interpolate_nk` | `InterpolateNk` | Wavelength U and [U, n, k] rows; complex n+i k. |
| `kk_eps1` | `KkEps1` | Energies in one common unit; real permittivity. |

| Rust type, constant or method | Go name | Shape or behavior |
|---|---|---|
| `Float` | `Float` | Generic type set for float32 and float64. |
| `Complex<T>` | `Complex[T]` | Exported fields `Re`, `Im`. |
| `Complex::new` | `NewComplex` | Construct from real and imaginary parts. |
| `Complex::real` | `ComplexReal` | Construct with zero imaginary part. |
| `Complex::conj` | `Complex.Conj` | Complex conjugate. |
| `Complex::norm_sqr` | `Complex.NormSqr` | Squared modulus. |
| `Complex::abs` | `Complex.Abs` | Modulus. |
| `Complex::scale` | `Complex.Scale` | Multiply by a real scalar. |
| `Complex::is_finite` | `Complex.IsFinite` | Both components finite. |
| `FormulaEntry` | `FormulaEntry[T]` | `Formula`, `RangeUm`, `Coefficients`, `Count`, `References`. |
| `Material` | `Material` | `Name`, `Formula`, `Coefficients`, `RangeUm`, `References`. |
| `MATERIALS` | `NewMaterial`, `Find` | Access the same 13 records through copies, including their coefficient slices. |
| `Error` | `error` | Interface holding either concrete error type below. |
| `Error::InvalidInput` | `ErrInvalidInput`, `*InvalidInputError` | Sentinel and detail (`Name`, `Reason`). |
| `Error::NoValue` | `ErrNoValue`, `*NoValueError` | Sentinel and detail (`Reason`). |
| `VERSION` | `Version` | Library version. |

## Errors

Use `errors.Is(err, materialsoptical.ErrInvalidInput)` or
`errors.Is(err, materialsoptical.ErrNoValue)` to classify errors, including those wrapped
with `%w`. Use `errors.As` with a `*InvalidInputError` or `*NoValueError` variable for details.

`InvalidInputError` names the first invalid argument in signature order; a bad row names
its slice. `NoValueError` reports a pole, nonpositive squared real index, overflow, or
another valid input for which the model has no finite value.

The concrete error texts match the Rust `Display` templates exactly:

- `invalid input {name}: {reason}`
- `no value: {reason}`

The sentinels' texts are `invalid input` and `no value`.

## Results and bits

Go follows Rust's calculation steps, but Go's `math` transcendental algorithms differ
from `libm`. The wrappers compute float32 transcendental operations in float64 before
narrowing, which can double round. Results can differ in the last bits; they are not
bit-identical to Rust.

Go tests hold every replayed result within each fixture row's tolerance, using the same
bounds as Rust: `abs(y - o) <= k * (eps * scale + tiny)`. These bounds cover tested inputs,
not experimental accuracy or every possible input.

Products feeding a sum use `T(x*y) + z` to prevent implicit FMA on any architecture.
Explicit fused operations use `math.FMA` through the type wrapper where Rust requests FMA.

## Tests

Tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and `exact.tsv`: float64/float32
oracle values, errors, independent route X checks, text parsing and material lookup.
Property tests cover identities, limits, validation order and interpolation nodes.

Run the complete project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline tooling (`GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off`).
Run these commands from `go/`, except formatters, which run from the root:

```sh
go build ./...
go vet ./...
gofumpt -l go
goimports -l go
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` uses `go/.golangci.yml`; formatters must print no paths.
Missing optional tools print SKIPPED. Without a C compiler, tests and benchmarks use
`CGO_ENABLED=0`. Cross builds also disable cgo:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

linux/s390x checks big-endian compilation; race tests execute on the host.
For examples and document checks, run `go test -race -run 'Example|Docs' -v ./...` from `go/`.

## Example

[`go/example_test.go`](../go/example_test.go) checks these bodies and their combined output.
They use the import above, `fmt` and `errors`, with the first good Brendel-Bormann row and
first Sellmeier `NoValue` row of generated `values.tsv`. Values print to 10 significant digits.
That file also checks `ExampleCauchy`, `ExampleGas` and `ExampleNkFromPermittivity`.

Brendel-Bormann permittivity, with all frequency parameters in one common unit:

```go
eps, err := materialsoptical.BrendelBormann(0.3, 9.0, 0.8, 0.05, [][4]float64{{0.03, 0.9, 0.2, 0.3}, {0.1, 2.5, 0.8, 0.6}})
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("eps = %.10g %.10g\n", eps.Re, eps.Im)
```

Classify the error and read its reason:

```go
_, err := materialsoptical.Sellmeier(0.11624139989174176, 0.0, [][2]float64{{1.0, 0.1162414}})
fmt.Printf("no value: %t\n", errors.Is(err, materialsoptical.ErrNoValue))
var detail *materialsoptical.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
	fmt.Printf("error: %v\n", err)
}
```

<!-- expected output of go/example_test.go -->
```text
eps = -693.5912291 119.1607215
no value: true
reason: n^2 is not greater than 0: no real refractive index
error: no value: n^2 is not greater than 0: no real refractive index
```
