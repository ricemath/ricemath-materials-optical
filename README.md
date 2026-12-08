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
The implemented API has 31 root re-exports and 15 supplementary module functions.
The tables below distinguish their access paths, including conversions, derived dispersion
quantities, tabulated interpolation, the YAML loader, formula dispatch and the 13 built-in records. The [owner release checklist](docs/release-checklist-0.1.md)
blocks publishing until the material data and source formulas have been checked.

The release scope table and accuracy table in [`PLAN.md`](PLAN.md) describe the original
31-function baseline. Its scope cuts still list Tauc-Lorentz, Kramers-Kronig transforms,
additional unit conversions, the C ABI and other languages as later work. Those items now have
implementations in this checkout: see the supplementary table and binding sections below.
Cody-Lorentz, temperature/pressure dependence, embedded metal records, Fresnel/thin-film/colour
calculations and manufacturer catalogues remain outside the implemented core scope.
The crate-level claim that every public function has a root re-export applies to the baseline;
the supplementary functions use their module paths.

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

### Supplementary functions accessed through modules

Prefix each path below with `ricemath_materials_optical::`. These functions have no root
re-export. Derivatives return `[n, dn/dlambda, d²n/dlambda²]` in dimensionless, U⁻¹ and U⁻²
units; their input rules match the corresponding base model. Wavelengths must be finite and
positive; poles, nonpositive index squares and nonfinite outputs give `NoValue`.

| Access path | Output and input units; range/rules | Specification and citation provenance |
|---|---|---|
| `cauchy::cauchy_derivatives` | Derivatives; lambda U, terms [coefficient U⁻ᵖ, dimensionless power], finite a and terms | [Cauchy derivatives](spec/cauchy_derivatives.yaml) |
| `cauchy::conrady_derivatives` | Derivatives; lambda U, a dimensionless, b U, c U³⋅⁵, all finite | [Conrady derivatives](spec/cauchy_derivatives.yaml) |
| `cauchy::herzberger_derivatives` | Derivatives; lambda um; six finite coefficients, constant 0.028 um² | [Herzberger derivatives](spec/cauchy_derivatives.yaml) |
| `polynomial::polynomial_derivatives` | Derivatives; lambda U, finite a and [coefficient U⁻ᵖ, dimensionless power] terms | [Polynomial derivatives](spec/polynomial_derivatives.yaml) |
| `polynomial::formula4_derivatives` | Derivatives; lambda U, 17 finite coefficients, C4 and C8 nonnegative; coefficient units make n² dimensionless | [Formula 4 derivatives](spec/polynomial_derivatives.yaml) |
| `forms::gas_derivatives` | Derivatives; lambda U, finite a and [b U⁻², c U⁻²] rows | [Gas derivatives](spec/forms_derivatives.yaml) |
| `forms::retro_derivatives` | Derivatives; lambda U, four finite coefficients; coefficient units make the Lorentz-Lorenz ratio dimensionless | [Retro derivatives](spec/forms_derivatives.yaml) |
| `forms::exotic_derivatives` | Derivatives; lambda U, six finite coefficients; coefficient units make n² dimensionless | [Exotic derivatives](spec/forms_derivatives.yaml) |
| `oscillator::tauc_lorentz` | Dimensionless complex permittivity; energy, a, e0, c, eg in one energy unit; energy/e0/c positive, a/eg nonnegative, eps_inf finite, c < 2 e0 | [Tauc-Lorentz](spec/tauc_lorentz.yaml) |
| `optical::extinction_coefficient` | Dimensionless k; alpha U⁻¹ nonnegative, lambda U positive, both finite | [Optical units](spec/optical_units.yaml) |
| `optical::wavenumber_per_cm` | cm⁻¹ from vacuum lambda_um in um, finite positive input | [Optical units](spec/optical_units.yaml) |
| `optical::wavelength_from_wavenumber_um` | um from cm⁻¹, finite positive input | [Optical units](spec/optical_units.yaml) |
| `optical::frequency_thz` | THz from vacuum lambda_um in um, finite positive input | [Optical units](spec/optical_units.yaml) |
| `optical::wavelength_from_frequency_um` | um from THz, finite positive input | [Optical units](spec/optical_units.yaml) |
| `tabulated::kk_eps1` | Dimensionless real permittivity; energy positive, eps_inf finite, at least two [energy, dimensionless loss] rows; positive increasing energies, nonnegative loss, zero loss outside table; positive-loss endpoints give NoValue | [Kramers-Kronig table](spec/kk_table.yaml) |

### Input domains and provenance for the baseline

Each specification provides the formula, argument order, input domain (`range_note` and
signature rules), citations and validation routes for its functions. Fixture sweeps are tested
ranges, not additional physical validity claims. Coefficients carry the powers of U required
by the formula. All refractive indices, extinction coefficients and relative
permittivities are dimensionless; frequency or energy parameters share one unit within a call.
In particular, oscillator eps_inf is dimensionless, rather than a frequency; oscillator
row coefficient units follow the formula in its specification.
Herzberger uses um because its fixed denominator constant is 0.028 um².

| Baseline functions | Units, input rules/ranges and citations |
|---|---|
| sellmeier, sellmeier2, sellmeier_derivatives | [Sellmeier](spec/sellmeier.yaml) |
| cauchy, conrady, herzberger | [Cauchy family](spec/cauchy.yaml) |
| polynomial, formula4 | [Polynomial models](spec/polynomial.yaml) |
| gas, retro, exotic | [Formulas 6, 8, 9](spec/forms.yaml) |
| drude, lorentz, drude_lorentz | [Oscillators](spec/oscillator.yaml) |
| brendel_bormann | [Brendel-Bormann](spec/brendel_bormann.yaml) |
| nk_from_permittivity, permittivity_from_nk, absorption_coefficient, photon_energy_ev, wavelength_um | [Optical conversions](spec/optical.yaml) |
| group_index, group_velocity_dispersion, dispersion_parameter, abbe_number | [Derived quantities](spec/derived.yaml) |
| interpolate_nk | [Tabulated interpolation](spec/tabulated.yaml) |
| parse_formula, parse_tabulated | [YAML reader](spec/loader.yaml) |
| evaluate | [Formula dispatch](spec/formula.yaml) |
| material, find | [Material lookup](spec/material_table.yaml) |
| refractive_index | [Material evaluation](spec/materials.yaml) |

`material(index)` accepts a zero-based usize and returns None at or beyond MATERIALS.len();
`find(name)` matches the exact name and returns None when absent. Neither performs floating
point arithmetic. `refractive_index(&Material, lambda_um)` takes a record, including a
caller-provided record; fixture and binding indices select a record before evaluation.
Its wavelength must be finite and within the record's inclusive range_um in um.
The fixture argument layout `index,lambda_um` is a serialization convention, not the Rust signature.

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

All generic model, derivative, optical conversion, dispersion, interpolation, KK and
formula-dispatch algorithms compute in the caller type T (`f32` or `f64`), including `Complex`
operations and the internal Brendel-Bormann calculation. Constants are converted to T before
use. `parse_formula` and `parse_tabulated` parse numeric text into T using the loader's
arithmetic; they do not evaluate a material model.

The required policy for published f64 material coefficients is to evaluate in f64 and
round once at the return boundary for an f32 caller. The current `refractive_index`
implementation converts published f64 coefficients to T before evaluation, so it does not
meet that policy. This known computation discrepancy is tracked in
[the verification report](docs/sverif/report.md) and [the regression test](tests/sverif.rs).
Documentation changes do not resolve that separate implementation finding.

For the C ABI, distinguish the full status from its kind. InvalidInput has kind 1;
a known argument position produces `kind + 256 * (position + 1)`, where position is the
zero-based C signature position, including pointer lengths. Thus the first argument gives
257, the second 513. An unassociated error returns its kind alone. Decode the kind with
`status & 255` and, when the high part is nonzero, the position with `(status / 256) - 1`.
NoValue has kind/status 2. The caller-owned detail preserves the Rust field name and reason;
a null pointer names the C argument. See [the C API guide](docs/c-api.md) and
[the encoding implementation](capi/src/lib.rs).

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

The `pyrmmaterialsoptical` package in `python/` uses ctypes to call the C library.
The PyPI package is `pyrmmaterialsoptical` (`pip install pyrmmaterialsoptical`): platform wheels with the C library inside.
See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.

Licence: **MIT OR Apache-2.0**, as declared in [`Cargo.toml`](Cargo.toml).
See [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE).
