# ricemath-materials-optical

Compute refractive index and complex relative permittivity in Rust for optical engineering and materials science with Sellmeier, Cauchy, Conrady, Herzberger, Drude, Lorentz and Brendel-Bormann models.

A pure Go port of every function is in `go/` (package `materialsoptical`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding in `perl/` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions in `ricemath.materialsoptical` use the C library through one MEX gateway; see [docs/matlab.md](docs/matlab.md).

## What you can compute

- [Compute refractive index and wavelength derivatives with Sellmeier formulas 1 and 2](docs/guide/refractive-index-from-sellmeier.md).
- [Compute refractive index with Cauchy, Conrady and Herzberger models](docs/guide/refractive-index-from-cauchy-conrady-herzberger.md).
- [Compute refractive index with polynomial formula 3 and general formula 4](docs/guide/refractive-index-from-polynomial-and-formula-4.md).
- [Compute gas refractive index and the Lorentz-Lorenz and exotic forms (formulas 6, 8 and 9)](docs/guide/refractive-index-from-gas-retro-exotic.md).
- [Compute complex relative permittivity with Drude, Lorentz and Rakic Drude-Lorentz models](docs/guide/permittivity-from-drude-lorentz.md).
- [Compute complex relative permittivity with Gaussian resonance broadening using Brendel-Bormann](docs/guide/permittivity-from-brendel-bormann.md).

Each guide includes a runnable example, input units and ranges, error handling and validation limits.
All 31 public functions are implemented and re-exported at the crate root, including conversions,
derived dispersion quantities, tabulated interpolation, the YAML loader, formula dispatch and
lookup of the 13 built-in records. The [owner release checklist](docs/release-checklist-0.1.md)
blocks publishing until the material data and source formulas have been checked.

## Install and compute a refractive index

This package is not published (`publish = false`, version `0.1.0`). Use a local checkout.
Add this dependency to your application's `Cargo.toml`, adjusting the path to that checkout:

```toml
[dependencies]
ricemath-materials-optical = { path = "../ricemath-materials-optical-rust" }
```

Compute a dimensionless index `n` and its wavelength derivatives with test coefficients.
The wavelength and resonance wavelengths below are in micrometres (um), so `dn` is in
um⁻¹ and `d2n` is in um⁻². This example body can run in a function returning `Result<(), Error>`.

```rust
use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives};
let lambda_um = 2.0_f64;
// Test coefficients: [dimensionless strength, resonance wavelength in um].
let terms = [[1.25, 1.0]];
let n = sellmeier(lambda_um, 0.0, &terms)?;
let [same_n, dn, d2n] = sellmeier_derivatives(lambda_um, 0.0, &terms)?;
assert_eq!(n.to_bits(), same_n.to_bits());
assert!(n > 1.0 && dn < 0.0);
assert!(d2n.is_finite());
Ok::<(), Error>(())
```

The same body runs in [`tests/doc_examples.rs`](tests/doc_examples.rs), test
`readme_quick_start_block_1`. These are test numbers, not a material fit.

## Find a function at the crate root

This table follows the function re-exports in [`src/lib.rs`](src/lib.rs).
Let U be the wavelength unit of your coefficients; refractiveindex.info coefficients use um.
Float calculations accept either `f32` or `f64` and return `Result<value, Error>`.
`material` and `find` return `Option<&Material>`; the parsers return a result.
The last columns give measured route O errors from [the report](docs/validation-report.json),
in units of `eps * scale + tiny`, before multiplication by the fixture bound `k`.
Exact rows compare decoded values exactly; a dash means that type has no separate report row.

| Function | Returns (units) | Main inputs (units) | Note | O error f64 | O error f32 | Exact |
|---|---|---|---|---|---|---|
| `sellmeier` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U) | Formula 1; factors the resonance denominator. | 7.206e-1 | 8.165e-1 | — |
| `sellmeier2` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U²) | Formula 2; uses a fused multiply-add in the denominator. | 8.036e-1 | 3.684e-1 | — |
| `sellmeier_derivatives` | `[n, dn/dlambda, d²n/dlambda²]` (dimensionless, U⁻¹, U⁻²) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U) | Formula 1; its `n` matches `sellmeier` bit for bit. | 1.210e0 | 1.113e0 | — |
| `cauchy` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[c, p]` | Formula 5; power series `a + sum c * lambda^p`. | 6.638e-1 | 5.227e-1 | — |
| `conrady` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `b`, `c` | Conrady formula `a + b / lambda + c / lambda^3.5`. | 6.642e-1 | 2.600e-1 | — |
| `herzberger` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 6 coefficients | Formula 7. | 7.228e-1 | 6.610e-1 | — |
| `polynomial` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `terms`: `[c, p]` | Formula 3; the square of `n` is a polynomial in `lambda`. | 6.694e-1 | 4.081e-1 | — |
| `formula4` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 17 coefficients | The general formula 4. | 6.313e-1 | 4.575e-1 | — |
| `gas` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `terms`: `[b, c]` | Formula 6 for gases. | 1.359e-1 | 4.195e-1 | — |
| `retro` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 4 coefficients | Formula 8, the Lorentz-Lorenz form. | 3.587e-1 | 2.922e-1 | — |
| `exotic` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 6 coefficients | Formula 9. | 6.633e-1 | 6.032e-1 | — |
| `drude` | Complex permittivity | `omega`, `eps_inf`, `omega_p`, `gamma` (one frequency unit) | Drude free-electron model. | 6.504e-1 | 4.566e-1 | — |
| `lorentz` | Complex permittivity | `omega`, `eps_inf`, `oscillators`: 3 values each | Sum of Lorentz oscillators. | 5.752e-1 | 9.437e-1 | — |
| `drude_lorentz` | Complex permittivity | `omega`, `omega_p`, `f0`, `gamma0`, `oscillators`: 3 values each | Drude-Lorentz model in the Rakic form. | 8.830e-1 | 1.118e0 | — |
| `brendel_bormann` | Complex permittivity | `omega`, `omega_p`, `f0`, `gamma0`, `oscillators`: 4 values each | Brendel-Bormann model. | 4.258e0 | 2.439e0 | — |
| `nk_from_permittivity` | Complex `n + i k` | `eps`: complex permittivity | Principal square root of the permittivity. | 5.000e-1 | 2.358e-1 | — |
| `permittivity_from_nk` | Complex permittivity | `n`, `k` (dimensionless) | Square of `n + i k`. | 0.000e0 | 1.371e-1 | — |
| `absorption_coefficient` | Absorption coefficient (U⁻¹) | `k` (dimensionless), `lambda` (U) | `4 pi k / lambda`. | 9.900e-1 | 5.547e-1 | — |
| `photon_energy_ev` | Photon energy (eV) | `lambda_um` (µm) | Energy from wavelength. | 6.452e-1 | 3.133e-1 | — |
| `wavelength_um` | Wavelength (µm) | `energy_ev` (eV) | Wavelength from photon energy. | 6.452e-1 | 3.133e-1 | — |
| `group_index` | Group index (dimensionless) | `lambda` (U), `n`, `dn_dlambda` (U⁻¹) | `n - lambda * dn/dlambda`. | 0.000e0 | 2.312e-1 | — |
| `group_velocity_dispersion` | Group velocity dispersion (ps²/km) | `lambda` (µm), `d2n_dlambda2` (µm⁻²) | From the second derivative of `n`. | 8.824e-1 | 4.404e-1 | — |
| `dispersion_parameter` | Dispersion parameter (ps/(nm km)) | `lambda` (µm), `d2n_dlambda2` (µm⁻²) | From the second derivative of `n`. | 0.000e0 | 5.497e-1 | — |
| `abbe_number` | Abbe number (dimensionless) | `n_d`, `n_f`, `n_c` (dimensionless) | `(n_d - 1) / (n_f - n_c)`. | 0.000e0 | 1.060e-3 | — |
| `interpolate_nk` | Complex `n + i k` | `lambda` (U), `table`: `[lambda, n, k]` rows | Linear interpolation over the wavelength. | 0.000e0 | 1.090e-1 | — |
| `parse_formula` | Formula entry | `text`: refractiveindex.info YAML | Reads the first formula entry; allocates nothing. | — | — | 0.000e0 |
| `parse_tabulated` | Row count | `text`: YAML, `out`: rows | Reads the first tabulated entry into `out`. | — | — | 0.000e0 |
| `evaluate` | Refractive index `n` (dimensionless) | `formula` (1 to 9), `coefficients`, `lambda` (U) | Dispatches to the formula by number. | 6.638e-1 | 4.959e-1 | — |
| `material` | Built-in record or `None` | `index` | One of the 13 built-in records by index. | — | — | 0.000e0 |
| `find` | Built-in record or `None` | `name` | One of the 13 built-in records by name. | — | — | 0.000e0 |
| `refractive_index` | Refractive index `n` (dimensionless) | `material`, `lambda_um` (µm) | Evaluates a built-in record inside its range. | 8.219e-1 | 8.931e-1 | — |

`Complex`, `Error` and the sealed `Float` trait are also re-exported; `VERSION` is a constant.
`FormulaEntry`, `Material` and `MATERIALS` are also re-exported; see the [`spec/`](spec/) files
for signatures, formulas, units and input rules.

## Handle errors and choose a float type

The crate uses the non-exhaustive [`Error`](src/error.rs) enum. The Sellmeier functions check
arguments in signature order: `lambda` must be finite and greater than zero; `a` and `b` must
be finite. Formula 1 (including its derivatives) requires finite, nonnegative `c`;
formula 2 permits any finite `c`. A bad argument returns `Error::InvalidInput { name, reason }`;
a bad row names the slice `terms`. An empty term slice is permitted.

`Error::NoValue { reason }` means a term is at a resonance, `n²` is nonpositive or nonfinite,
or a derivative is nonfinite. This can occur even when all inputs pass their rules.
The model does not return a real index inside a band where `n² <= 0`.

Choose the type with a suffix such as `2.0_f32` or `2.0_f64`; all coefficients in a call use that
type through `Float`. An input that overflows to infinity in `f32` is invalid; a nonfinite result
is `NoValue`. Keep wavelengths in the unit used to fit the coefficients.

For `no_std`, add `default-features = false` to the dependency. The library allocates nothing
and forbids unsafe code. Its only dependency is `libm`; floating-point math beyond plain
arithmetic goes through the `Float` trait and `libm`.

## Check accuracy and validation

Route O uses mpmath at 200 bits; route S checks a second form, derivatives or integrals.
Route X uses NumPy/SciPy calculations; route P checks properties in Rust tests.
Float fixtures use `|y - o| <= k * (eps * scale + tiny)`, with row-specific scales and bounds.
[The validation report](docs/validation-report.json) records row counts, rejected inputs, route X
counts and the worst route O error for each function and reported type. The gate regenerates it
and requires byte-for-byte agreement. The table above reports its measured errors; these are
scaled errors, not relative errors or a guarantee beyond the tested inputs.
See [`PLAN.md`](PLAN.md#sources-and-validation-routes), [`spec/`](spec/) and the replay tests under [`tests/`](tests/).
Fixture agreement checks implementations against formulas; it does not establish a material fit's experimental accuracy.

## Cite the sources

The specifications record `read: none` and `locator: missing` for their citations.
Source text has not been checked; reading this README does not change that state.
The citations below identify the sources already recorded by the crate, not new source reviews.

- Refractiveindex.info database documentation, formulas 1 to 9 (CC0 1.0), and W. Sellmeier's dispersion formula: [`spec/sellmeier.yaml`](spec/sellmeier.yaml).
- Cauchy, Conrady and Herzberger textbook forms: [`spec/cauchy.yaml`](spec/cauchy.yaml).
- Rakic, Djurisic, Elazar and Majewski's Drude-Lorentz form: [`spec/oscillator.yaml`](spec/oscillator.yaml).
- Brendel and Bormann's Gaussian-broadened model: [`spec/brendel_bormann.yaml`](spec/brendel_bormann.yaml). Weideman is listed as a possible Faddeeva method in [`PROVENANCE.md`](PROVENANCE.md), with source text not read.
- M. N. Polyanskiy's refractiveindex.info database citation and the papers for the built-in material records (Malitson; Malitson and Dodge; Dodge; Connolly et al.; Salzberg and Villa; Peter; Zelmon et al.; Ciddor; Peck and Reeder): [`NOTICE`](NOTICE), [`spec/material_table.yaml`](spec/material_table.yaml) and [`PLAN.md`](PLAN.md#data-hard-limits-of-ricemathplan-file-32). Coefficients and references await comparison with source files before publication.
- SI defining constants for the conversions: [`spec/optical.yaml`](spec/optical.yaml). Oracle packages mpmath, NumPy and SciPy, and their licences: [`PROVENANCE.md`](PROVENANCE.md).

## C library

The unpublished `capi/` library exports 95 C functions, including f64 and f32 entry points and error helpers.
See [docs/c-api.md](docs/c-api.md) for building, linking, function signatures and a checked example.

## JavaScript and WebAssembly

The unpublished `wasm/` crate builds a WebAssembly module with a plain C ABI, and `wasm/js/` holds a private JavaScript wrapper for Node and browsers.
See [docs/wasm.md](docs/wasm.md) for the build, the calls from Node and a checked example.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Python

The unpublished `ricemath_materials_optical` package in `python/` uses ctypes to call the C library.
See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.

Licence: **MIT OR Apache-2.0**, as declared in [`Cargo.toml`](Cargo.toml).
See [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE).
