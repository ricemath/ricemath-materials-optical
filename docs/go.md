# Pure Go package materialsoptical

## Status

The pure Go port covers every public Rust function. It is not published.
The embedded material data has the same release checks as the Rust crate; see
[the release checklist](release-checklist-0.1.md).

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

The module path is `github.com/ricemath/ricemath-materials-optical-rust/go`
and the package name is `materialsoptical`. Go 1.24 or newer is required.
The module uses the standard library only, with no third-party dependencies.
Use it from a local clone. In your application's `go.mod`, use a `replace`
line pointing to the clone's `go` directory (adjust the relative path):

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

Calculations support `float32` and `float64` through the generic type set
`Float` (`~float32 | ~float64`), including named types with those underlying
types. Use one precision for all numeric arguments in a call; for example,
`Cauchy[float32](...)` selects single precision. Fallible functions return
`(value, error)`; check the error before using the value.

The following table follows the 46-function Rust-to-Go test map. U means the
wavelength unit of the fitted coefficients, normally micrometres (um) for
refractiveindex.info. Index n, extinction k and relative permittivity are
dimensionless. Derivative triples are `[n, dn/dlambda, d2n/dlambda2]`, with
units 1, U⁻¹ and U⁻². Coefficients carry the units required by their formula.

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

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use
`errors.Is(err, materialsoptical.ErrInvalidInput)` or
`errors.Is(err, materialsoptical.ErrNoValue)` to classify an error, including
one wrapped with `%w`. Use `errors.As` with a `*InvalidInputError` or
`*NoValueError` variable to read its details; the error example below shows this.

`InvalidInputError` identifies the first invalid argument in signature order,
with a bad row naming its slice. `NoValueError` reports valid inputs for which
the model has no finite value, such as a pole, a nonpositive squared real
index, or a result that overflows the chosen precision.

The concrete error texts match the Rust `Display` templates exactly:

- `invalid input {name}: {reason}`
- `no value: {reason}`

The sentinels themselves have the texts `invalid input` and `no value`.
The detail fields supply the argument name and reason in concrete errors.

## Results and bits

Go functions follow the calculation steps of the Rust code. Go's `math`
transcendental functions use different algorithms from Rust's `libm`.
The Go wrappers also evaluate float32 math operations in float64 before
narrowing to float32, which can introduce double rounding. A Go result can
therefore differ from the Rust result in the last bits: results are not
bit-identical to Rust.

The Go tests hold every replayed result within each fixture row's tolerance,
using the same bounds as the Rust tests:
`abs(y - o) <= k * (eps * scale + tiny)`.
These bounds apply to the tested inputs; they do not establish the experimental
accuracy of a material fit or a bound for every possible input.

Products that feed a sum are written `T(x*y) + z` so no architecture fuses
them into an FMA implicitly. Explicit fused operations use `math.FMA` through
the type wrapper, matching the places where Rust requests an FMA.

## Tests

The Go tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and
`exact.tsv` from the repository root's fixture directory. The first two cover
float64 and float32 oracle values, errors and independent route X checks;
exact rows cover text parsing and material lookup. Property tests cover
identities, limits, validation order and interpolation nodes.

Run the complete project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate uses local, offline Go tooling (`GOTOOLCHAIN=local`, `GOPROXY=off`,
`GOWORK=off`). Its Go steps run these commands (from `go/` except the
formatting commands, which run from the root):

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

`golangci-lint` uses `go/.golangci.yml`. Formatters must print no paths.
Optional tools print SKIPPED when absent; without a C compiler the gate runs
Go tests and benchmarks with `CGO_ENABLED=0` instead of the race detector.
It also builds each of these targets with cgo disabled:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The last target checks a big-endian architecture. Cross builds compile the
library; the race test executes on the host. To run just examples and document
checks from `go/`, use `go test -race -run 'Example|Docs' -v ./...`.

## Example

These bodies run inside `ExampleBrendelBormann` and `Example_errors` in
[`go/example_test.go`](../go/example_test.go). They use the import above,
plus `fmt` and (for errors) `errors`. Inputs are the first good Brendel-Bormann
row and the first Sellmeier `NoValue` row of the generated `values.tsv`.
Values print to 10 significant digits. `ExampleCauchy`, `ExampleGas` and
`ExampleNkFromPermittivity` in that file provide further checked examples.
The tests keep both code blocks and their combined output below equal to the
marked examples.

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
