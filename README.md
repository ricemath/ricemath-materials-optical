# ricemath-materials-optical

This crate calculates the refractive index and the complex relative permittivity of optical materials.
It is for optical engineers and materials scientists who work in Rust.
It uses the Sellmeier, Cauchy, Conrady, Herzberger, Drude, Lorentz and Brendel-Bormann models.
It also uses formulas 1 to 9 of the refractiveindex.info database.

- `no_std`: the `std` feature is on by default, and you can turn it off.
- No allocation: the library allocates nothing.
- No unsafe code: the crate forbids `unsafe`.
- `f32` and `f64`: each calculation accepts the two types through the sealed `Float` trait.
- Same bits on every platform: all float math goes through `libm`, the only dependency.
- 13 built-in material records. The loader reads other refractiveindex.info YAML data.

## Install

```sh
cargo add ricemath-materials-optical
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-materials-optical = "0.1"
```

For `no_std`, add `default-features = false` to the dependency.

## Example

This example calculates a dimensionless index `n` and its wavelength derivatives.
The coefficients are test numbers, not a material fit.
The wavelengths are in micrometres (um), so `dn` is in um⁻¹ and `d2n` is in um⁻².
Put the body in a function that returns `Result<(), Error>`.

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

The test `readme_quick_start_block_1` in [`tests/doc_examples.rs`](tests/doc_examples.rs) runs the same body.

## What you can calculate

- [Calculate the refractive index and its wavelength derivatives with Sellmeier formulas 1 and 2](docs/guide/refractive-index-from-sellmeier.md).
- [Calculate the refractive index with the Cauchy, Conrady and Herzberger models](docs/guide/refractive-index-from-cauchy-conrady-herzberger.md).
- [Calculate the refractive index with polynomial formula 3 and general formula 4](docs/guide/refractive-index-from-polynomial-and-formula-4.md).
- [Calculate the gas refractive index, the Lorentz-Lorenz form and the exotic form (formulas 6, 8 and 9)](docs/guide/refractive-index-from-gas-retro-exotic.md).
- [Calculate the complex relative permittivity with the Drude, Lorentz and Rakic Drude-Lorentz models](docs/guide/permittivity-from-drude-lorentz.md).
- [Calculate the complex relative permittivity with Gaussian broadening (Brendel-Bormann)](docs/guide/permittivity-from-brendel-bormann.md).

Each guide has a runnable example, the input units and ranges, the errors and the validation limits.
The API has 31 root re-exports and 15 supplementary module functions.
The tables below give the access path of each function.
They include conversions, derived dispersion quantities, table interpolation, the YAML loader,
formula dispatch and the 13 built-in records.

The scope and accuracy tables in [`PLAN.md`](PLAN.md) describe the first 31 functions.
The scope cuts in that file list Tauc-Lorentz, Kramers-Kronig transforms, more unit conversions,
the C ABI and other languages as later work. These items are now implemented: see the
supplementary table and the other languages below.
These items are not in the core scope: Cody-Lorentz, temperature and pressure dependence,
embedded metal records, Fresnel, thin-film and colour calculations, and manufacturer catalogues.
Each of the first 31 functions has a root re-export. The supplementary functions use their module paths.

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

The crate uses the non-exhaustive [`Error`](src/error.rs) enum.
The Sellmeier functions check the arguments in signature order.
`lambda` must be finite and greater than zero. `a` and `b` must be finite.
Formula 1 and its derivatives require a finite, nonnegative `c`. Formula 2 accepts any finite `c`.
A bad argument returns `Error::InvalidInput { name, reason }`. A bad row names the slice `terms`.
An empty term slice is permitted.

`Error::NoValue { reason }` means one of these: a term is at a resonance,
`n²` is nonpositive or nonfinite, or a derivative is nonfinite.
This error can occur when all inputs obey their rules.
The model gives no real index inside a band where `n² <= 0`.

Choose the type with a suffix, such as `2.0_f32` or `2.0_f64`.
All coefficients in a call use that type through `Float`.
An input that overflows to infinity in `f32` is invalid. A nonfinite result is `NoValue`.
Keep the wavelengths in the unit of the coefficient fit.

The algorithms calculate in the caller type T (`f32` or `f64`).
This applies to the models, derivatives, optical conversions, dispersion, interpolation, KK and formula dispatch.
It also applies to the `Complex` operations and the internal Brendel-Bormann calculation.
The constants are converted to T before use.
`parse_formula` and `parse_tabulated` parse numeric text into T with the loader arithmetic.
They do not evaluate a material model.

The policy for published f64 material coefficients is: evaluate in f64 and round once
at the return boundary for an f32 caller.
The current `refractive_index` converts published f64 coefficients to T before evaluation.
Thus it does not obey that policy.
[The verification report](docs/sverif/report.md) and [the regression test](tests/sverif.rs) record this known discrepancy.
A change to the documents does not correct it.

For the C ABI, the full status is different from its kind. InvalidInput has kind 1.
A known argument position gives `kind + 256 * (position + 1)`.
The position is the zero-based C signature position, and it includes pointer lengths.
Thus the first argument gives 257, and the second gives 513.
An error with no argument returns its kind alone.
Decode the kind with `status & 255`.
When the high part is not zero, decode the position with `(status / 256) - 1`.
NoValue has kind and status 2.
The detail that the caller owns keeps the Rust field name and reason.
A null pointer names the C argument.
See [the C API guide](docs/c-api.md) and [the encoding implementation](capi/src/lib.rs).

## Check accuracy and validation

Route O uses mpmath at 200 bits. Route S checks a second form, derivatives or integrals.
Route X uses NumPy and SciPy calculations. Route P checks properties in Rust tests.
Float fixtures use `|y - o| <= k * (eps * scale + tiny)`, with a scale and a bound for each row.
[The validation report](docs/validation-report.json) records the row counts, the rejected inputs,
the route X counts and the worst route O error for each function and type.
The gate makes the report again and requires the same bytes.
The function table above gives these measured errors.
They are scaled errors, not relative errors. They give no guarantee outside the tested inputs.
See [`PLAN.md`](PLAN.md#sources-and-validation-routes), [`spec/`](spec/) and the replay tests in [`tests/`](tests/).
Fixture agreement checks the code against the formulas.
It does not show the experimental accuracy of a material fit.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C, with 95 exported C functions.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

For JavaScript, install the npm package `@ricemath/materials-optical` (Node 22 or later):

```sh
npm install @ricemath/materials-optical
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go.
Status: complete, not yet published. See [docs/go.md](docs/go.md).

```sh
go get ricemath.com/materials-optical@latest
```

Package page: https://pkg.go.dev/ricemath.com/materials-optical

### Perl

The repository of this crate also contains a binding over the C library for Perl.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in).
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specifications record `read: none` and `locator: missing` for their citations.
Nobody has checked the source text yet. This README does not change that state.
The list below identifies the sources that the crate records. It adds no new source reviews.

- Refractiveindex.info database documentation, formulas 1 to 9 (CC0 1.0), and the dispersion formula of W. Sellmeier: [`spec/sellmeier.yaml`](spec/sellmeier.yaml).
- Cauchy, Conrady and Herzberger textbook forms: [`spec/cauchy.yaml`](spec/cauchy.yaml).
- The Drude-Lorentz form of Rakic, Djurisic, Elazar and Majewski: [`spec/oscillator.yaml`](spec/oscillator.yaml).
- The Gaussian-broadened model of Brendel and Bormann: [`spec/brendel_bormann.yaml`](spec/brendel_bormann.yaml). [`PROVENANCE.md`](PROVENANCE.md) lists Weideman as a possible Faddeeva method. Its source text is not read.
- The refractiveindex.info database citation of M. N. Polyanskiy and the papers for the built-in material records (Malitson; Malitson and Dodge; Dodge; Connolly et al.; Salzberg and Villa; Peter; Zelmon et al.; Ciddor; Peck and Reeder): [`NOTICE`](NOTICE), [`spec/material_table.yaml`](spec/material_table.yaml) and [`PLAN.md`](PLAN.md#data-hard-limits-of-ricemathplan-file-32). The coefficients and references are not yet compared with the source files.
- SI defining constants for the conversions: [`spec/optical.yaml`](spec/optical.yaml). The oracle packages mpmath, NumPy and SciPy, and their licences: [`PROVENANCE.md`](PROVENANCE.md).

Licence: **MIT OR Apache-2.0**, as declared in [`Cargo.toml`](Cargo.toml).
See [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE).
