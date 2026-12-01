# ricemath-materials-optical

Compute refractive index and complex relative permittivity in Rust for optical engineering and materials science with Sellmeier, Cauchy, Conrady, Herzberger, Drude, Lorentz and Brendel-Bormann models.

## What you can compute

- [Compute refractive index and wavelength derivatives with Sellmeier formulas 1 and 2](docs/guide/refractive-index-from-sellmeier.md).
- [Compute refractive index with Cauchy, Conrady and Herzberger models](docs/guide/refractive-index-from-cauchy-conrady-herzberger.md).
- [Compute refractive index with polynomial formula 3 and general formula 4](docs/guide/refractive-index-from-polynomial-and-formula-4.md).
- [Compute gas refractive index and the Lorentz-Lorenz and exotic forms (formulas 6, 8 and 9)](docs/guide/refractive-index-from-gas-retro-exotic.md).
- [Compute complex relative permittivity with Drude, Lorentz and Rakic Drude-Lorentz models](docs/guide/permittivity-from-drude-lorentz.md).
- [Compute complex relative permittivity with Gaussian resonance broadening using Brendel-Bormann](docs/guide/permittivity-from-brendel-bormann.md).

Each guide includes a runnable example, input units and ranges, error handling and validation limits.
The implemented models are in `sellmeier`, `cauchy`, `polynomial`, `forms`, `oscillator` and
`brendel_bormann`. Only the Sellmeier functions are currently re-exported at the crate root.
Conversions, derived dispersion quantities, tabulated interpolation, the YAML loader, formula
dispatch and built-in material lookup are planned modules, not callable APIs in this checkout.

## Install and compute a refractive index

This package is not published (`publish = false`, version `0.0.0`). Use a local checkout.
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
All three functions return `Result<value, Error>` and accept either `f32` or `f64`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `sellmeier` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U) | Formula 1; factors the resonance denominator. |
| `sellmeier2` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U²) | Formula 2; uses a fused multiply-add in the denominator. |
| `sellmeier_derivatives` | `[n, dn/dlambda, d²n/dlambda²]` (dimensionless, U⁻¹, U⁻²) | `lambda` (U), `a` (dimensionless), `terms`: `[b, c]` (dimensionless, U) | Formula 1; its `n` matches `sellmeier` bit for bit. |
| `cauchy` | Refractive index `n` (dimensionless) | `lambda` (U), `a` (dimensionless), `terms`: `[c, p]` | Formula 5; power series `a + sum c * lambda^p`. |
| `conrady` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `b`, `c` | Conrady formula `a + b / lambda + c / lambda^3.5`. |
| `herzberger` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 6 coefficients | Formula 7. |
| `polynomial` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `terms`: `[c, p]` | Formula 3; the square of `n` is a polynomial in `lambda`. |
| `formula4` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 17 coefficients | The general formula 4. |
| `gas` | Refractive index `n` (dimensionless) | `lambda` (U), `a`, `terms`: `[b, c]` | Formula 6 for gases. |
| `retro` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 4 coefficients | Formula 8, the Lorentz-Lorenz form. |
| `exotic` | Refractive index `n` (dimensionless) | `lambda` (U), `c`: 6 coefficients | Formula 9. |
| `drude` | Complex permittivity | `omega`, `eps_inf`, `omega_p`, `gamma` (one frequency unit) | Drude free-electron model. |
| `lorentz` | Complex permittivity | `omega`, `eps_inf`, `oscillators`: 3 values each | Sum of Lorentz oscillators. |
| `drude_lorentz` | Complex permittivity | `omega`, `omega_p`, `f0`, `gamma0`, `oscillators`: 3 values each | Drude-Lorentz model in the Rakic form. |
| `brendel_bormann` | Complex permittivity | `omega`, `omega_p`, `f0`, `gamma0`, `oscillators`: 4 values each | Brendel-Bormann model. |
| `nk_from_permittivity` | Complex `n + i k` | `eps`: complex permittivity | Principal square root of the permittivity. |
| `permittivity_from_nk` | Complex permittivity | `n`, `k` (dimensionless) | Square of `n + i k`. |
| `absorption_coefficient` | Absorption coefficient (U⁻¹) | `k` (dimensionless), `lambda` (U) | `4 pi k / lambda`. |
| `photon_energy_ev` | Photon energy (eV) | `lambda_um` (µm) | Energy from wavelength. |
| `wavelength_um` | Wavelength (µm) | `energy_ev` (eV) | Wavelength from photon energy. |
| `group_index` | Group index (dimensionless) | `lambda` (U), `n`, `dn_dlambda` (U⁻¹) | `n - lambda * dn/dlambda`. |
| `group_velocity_dispersion` | Group velocity dispersion | `lambda` (U), `d2n_dlambda2` (U⁻²) | From the second derivative of `n`. |
| `dispersion_parameter` | Dispersion parameter | `lambda` (U), `d2n_dlambda2` (U⁻²) | From the second derivative of `n`. |
| `abbe_number` | Abbe number (dimensionless) | `n_d`, `n_f`, `n_c` (dimensionless) | `(n_d - 1) / (n_f - n_c)`. |
| `interpolate_nk` | Complex `n + i k` | `lambda` (U), `table`: `[lambda, n, k]` rows | Linear interpolation over the wavelength. |
| `parse_formula` | Formula entry | `text`: refractiveindex.info YAML | Reads the first formula entry; allocates nothing. |
| `parse_tabulated` | Row count | `text`: YAML, `out`: rows | Reads the first tabulated entry into `out`. |
| `evaluate` | Refractive index `n` (dimensionless) | `formula` (1 to 9), `coefficients`, `lambda` (U) | Dispatches to the formula by number. |
| `material` | Built-in record or `None` | `index` | One of the 13 built-in records by index. |
| `find` | Built-in record or `None` | `name` | One of the 13 built-in records by name. |
| `refractive_index` | Refractive index `n` (dimensionless) | `material`, `lambda_um` (µm) | Evaluates a built-in record inside its range. |

`Complex`, `Error` and the sealed `Float` trait are also re-exported; `VERSION` is a constant.
Other implemented functions use their module paths; see the corresponding [`spec/`](spec/) files
for signatures, formulas, units and input rules.

## Handle errors and choose a float type

The crate uses the non-exhaustive [`Error`](src/error.rs) enum. Each root function checks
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
`docs/validation-report.json` is not present yet, so aggregate route counts and measured accuracy are unavailable.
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
- M. N. Polyanskiy's refractiveindex.info database citation and the papers for the planned material records (Malitson; Malitson and Dodge; Dodge; Connolly et al.; Salzberg and Villa; Peter; Zelmon et al.; Ciddor; Peck and Reeder): [`NOTICE`](NOTICE), [`spec/material_table.yaml`](spec/material_table.yaml) and [`PLAN.md`](PLAN.md#data-hard-limits-of-ricemathplan-file-32). Coefficients and references await comparison with source files before publication.
- SI defining constants for the planned conversions: [`spec/optical.yaml`](spec/optical.yaml). Oracle packages mpmath, NumPy and SciPy, and their licences: [`PROVENANCE.md`](PROVENANCE.md).

Licence: **MIT OR Apache-2.0**, as declared in [`Cargo.toml`](Cargo.toml).
See [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE).
