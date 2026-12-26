# PLAN: ricemath-materials-optical

Status: all implementation rows of release 0.1 are complete, including the 31 public functions,
root re-exports, validation report and release documentation. Version 0.1.0 is ready for the owner's
release review. The owner must complete the DATA CHECK in `docs/release-checklist-0.1.md` before
publishing. Nothing is published; the crate retains `publish = false`.

Plan row: WAVE-6 (`ricemathplan/domains/wave-acoustics-optics.md`): "Sellmeier/Cauchy/Drude-Lorentz
dispersion models + a CC0 refractive-index dataset subset"; source "refractiveindex.info (CC0)"; size
S; note "Data-carrying crate". Data licence check: `ricemathplan/32-data-licence-chem-props-materials-optical.md`
(owner answer 2026-12-01: seed now with the planned scope). Neighbour rows: WAVE-3 `ricemath-thinfilm`
(transfer matrices, Fresnel coefficients, colour of films) and WAVE-4 `ricemath-mie` (scattering).
This crate gives them `n + i k`; it holds no Fresnel or transfer-matrix code.

## Why the crate is worth it

1. One `no_std` crate for all formulas 1 to 9 of the refractiveindex.info database, the Conrady
   formula, and the Drude, Lorentz, Drude-Lorentz and Brendel-Bormann permittivity models, for `f32`
   and `f64`, bit-identical on every platform.
2. Stable forms near a resonance (factored differences and `fma`): the plain forms lose digits
   there, and the fixtures prove it.
3. A reader for the YAML files of the database that allocates nothing: a user loads any shelf,
   also the manufacturer `specs` shelf that the crate does not embed.
4. Every function is checked by two oracle routes (mpmath at 200 bits, and a second form,
   `mpmath.diff` or `mpmath.quad`) and numpy or scipy.

## Scope of release 0.1 (decisions the owner can change)

| Module | Items | Row |
|---|---|---|
| `float`, `complex`, `error` | `Float`, `Complex`, `Error` and the input rules | seed |
| `sellmeier` | `sellmeier` (formula 1), `sellmeier2` (formula 2), `sellmeier_derivatives` | seed |
| `cauchy` | `cauchy` (formula 5), `conrady`, `herzberger` (formula 7) | CAUCHY-CONRADY-HERZBERGER |
| `polynomial` | `polynomial` (formula 3), `formula4` | POLYNOMIAL-AND-FORMULA-4 |
| `forms` | `gas` (formula 6), `retro` (formula 8), `exotic` (formula 9) | GAS-RETRO-EXOTIC |
| `oscillator` | `drude`, `lorentz`, `drude_lorentz` (Rakic form) | DRUDE-LORENTZ |
| `brendel_bormann` | `brendel_bormann` (private Faddeeva function) | BRENDEL-BORMANN |
| `optical` | `nk_from_permittivity`, `permittivity_from_nk`, `absorption_coefficient`, `photon_energy_ev`, `wavelength_um` | NK-AND-ENERGY-CONVERSIONS |
| `derived` | `group_index`, `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number` | GROUP-INDEX-AND-DISPERSION |
| `tabulated` | `interpolate_nk` | TABULATED-NK |
| `cauchy_derivatives` | 9.045e-1 | 1.247e0 | — |
| `conrady_derivatives` | 9.774e-1 | 6.864e-1 | — |
| `herzberger_derivatives` | 2.467e4 | 6.829e4 | — |
| `gas_derivatives` | 2.354e-1 | 4.006e-1 | — |
| `retro_derivatives` | 4.108e-2 | 2.903e-1 | — |
| `exotic_derivatives` | 1.136e-1 | 4.235e-1 | — |
| `polynomial_derivatives` | 1.429e0 | 9.569e-1 | — |
| `formula4_derivatives` | 9.570e0 | 1.254e0 | — |
| `extinction_coefficient` | 6.434e-1 | 3.384e-1 | — |
| `wavenumber_per_cm` | 0.000e0 | 1.250e-1 | — |
| `wavelength_from_wavenumber_um` | 0.000e0 | 1.250e-1 | — |
| `frequency_thz` | 6.671e-1 | 2.252e-1 | — |
| `wavelength_from_frequency_um` | 6.400e-1 | 2.252e-1 | — |
| `tauc_lorentz` | 1.688e0 | 2.706e0 | — |
| `kk_eps1` | 2.371e-1 | 4.439e-1 | — |
| `loader` | `FormulaEntry`, `parse_formula`, `parse_tabulated` | RII-YAML-READER |
| `formula` | `evaluate` (formula number and C1 to C17 to a model) | FORMULA-DISPATCH |
| `materials` | `Material`, `MATERIALS` (13 records), `material`, `find`, `refractive_index` | BUILT-IN-MATERIALS |

Scope cuts of the 31-function baseline (the README section "Supplementary functions accessed through modules" lists later additions: the Kramers-Kronig `tabulated::kk_eps1`, the unit conversions `optical::extinction_coefficient`, `optical::wavenumber_per_cm`, `optical::wavelength_from_wavenumber_um`, `optical::frequency_thz` and `optical::wavelength_from_frequency_um`, and the C library `capi/`; these are reached through their module path, not the crate root): the Cody-Lorentz model (its closed form was
not available to check; the Tauc-Lorentz model is implemented in `src/oscillator.rs`); metal records (Rakic 1998 parameters, Johnson and Christy tables: the papers
and the CC0 files were not on disk); temperature and pressure dependence (for example the full
Ciddor air model with humidity and CO2, the thermo-optic coefficients); Kramers-Kronig transforms beyond `tabulated::kk_eps1`;
birefringence and crystal axes beyond two records per crystal; Fresnel coefficients, thin films and
colour (crate `ricemath-thinfilm`, WAVE-3); unit conversion beyond the photon energy and the `optical::` conversions named above; a glass
catalogue (manufacturer data: use the reader); calculator pages; the platform matrix. The C ABI
(`capi/`) and the Python, WebAssembly, Go, Perl, MATLAB and Excel bindings are present in this
repository and are not scope cuts; the C status word is a kind in the low byte plus
`256 * argument position`, so 1 is the kind INVALID_INPUT, not the whole status.

## Data (hard limits of ricemathplan file 32)

1. Equations and methods are free: all models are written from the mathematics.
2. Coefficients that a paper gives for one material may be embedded, with the paper cited.
3. The CC0 shelves `main`, `organic` and `other` of the refractiveindex.info database may be embedded
   with a NOTICE line, the citation Polyanskiy, Sci. Data 11, 94 (2024), doi:10.1038/s41597-023-02898-2,
   and the REFERENCES text of each file.
4. NOT embedded: the `specs` shelf (manufacturer datasheets: Schott, Ohara, Hoya, CDGM and others),
   Palik and CRC tables, NIST SRD data. A user reads them at run time with `loader`.
5. Every embedded record names its source (`references`), and `PROVENANCE.md` lists the sources.

The 13 records of `materials` (`tools/oracle/materials.py` is the one source of their values):
fused silica (Malitson 1965), sapphire ordinary and extraordinary (Malitson and Dodge 1972), calcium
fluoride (Malitson 1963), barium fluoride (Malitson 1964), magnesium fluoride ordinary and
extraordinary (Dodge 1984), zinc selenide (Connolly et al. 1979), silicon (Salzberg and Villa 1957),
diamond (Peter 1923), YAG (Zelmon et al. 1998), air (Ciddor 1996; Peck and Reeder 1972).

PROVENANCE WARNING. The database and the papers were not on disk when the seed was made, and the
seed downloaded nothing. The seed author typed the coefficients from memory of the papers and the CC0
files (`read: none`). The generator checks each record against an index value that the seed author
also recalls (tolerance 3e-3; all agree within 2e-3, silicon has the largest difference). This finds
gross typing errors only. Before the first publish, the owner or a row with the CC0 files compares
every value, range and reference with the database file and the paper (release checklist item).

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`; `sqrt`, `powf`, `exp`,
  `ln`, `hypot`, `sin`, `cos`, `atan2` and `fma` through `libm`, so results are the same bits on every
  platform.
- G2. Complex: `Complex<T>` (`src/complex.rs`), Smith division, `hypot` modulus. Sign rule: the time
  factor is `exp(-i omega t)`; an absorbing medium has `eps2 >= 0` and `k >= 0`.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the
  signature; a slice error names the slice) and `Error::NoValue` (a pole of the model, `n^2 <= 0`
  inside a band, a result that is not finite in the type). `#[non_exhaustive]`.
  `#![forbid(unsafe_code)]`; `no_std` without the default feature `std`.
- G4. Input rules (`crate::error::Rule`, `check`, `check_rows`): `P` finite and greater than 0
  (wavelength, frequency, broadening), `N` finite and not negative (resonance, damping, plasma
  frequency, `k`), `F` finite (fitted coefficients, exponents, `eps1`).
- G5. Units: a wavelength is in the unit of the coefficients (micrometres for refractiveindex.info
  and the built-in records; formula 7 has the constant 0.028 um^2). The frequencies of one
  permittivity call are in any one unit. `group_velocity_dispersion` gives ps^2/km and
  `dispersion_parameter` ps/(nm km) for lambda in um and d2n in 1/um^2.
- G6. Stable forms: `(l / (l - c)) (l / (l + c))` for formula 1, `fma(l, l, -c)` for the squared
  resonances, `(w - omega)(w + omega)` for the oscillators, the branch by the sign of `eps1` in
  `nk_from_permittivity`, `(n - k)(n + k)` in `permittivity_from_nk`. No intermediate overflow
  for a large wavelength in formula 1.
- G7. The coefficient list of refractiveindex.info: `C1, ..., C17`; `evaluate` pads it with zeros;
  for the formulas with pairs, a pair whose first value is 0 is left out (so a zero term at a pole
  gives no NaN); formula 4 skips a term with a zero coefficient.
- G8. No allocation: slices of rows (`&[[T; 2]]`, `&[[T; 3]]`, `&[[T; 4]]`), fixed arrays for the
  fixed formulas, a caller buffer for tabulated data, and `&str` slices of the text for references.

## Fixture layout

Float files (`values.tsv` f64, `values_f32.tsv` f32): columns `function, args, error, o, scale, k,
x, mono, group`; `args` are the arguments in the order of the signature with slices flat (the rows
of `terms`, `oscillators`, `c`, `table` one after another); `o`, `scale` and `x` are comma lists,
one entry per output: `n`; `n, dn, d2n` for `sellmeier_derivatives`; `re, im` for a complex result.
`evaluate` args: `formula,lambda,C1,...`; `refractive_index` args: `index,lambda_um`.

`exact.tsv` (f64 only): columns `function, args, error, value, x`; floats are the 16 hex digits of
their f64 bits; texts are escaped (`\\`, `\n`, `\t`, `\r`).

| Function | args | value |
|---|---|---|
| `parse_formula` | the text | `formula|count|lo,hi|c1,...,c17|references` |
| `parse_tabulated` | `out.len()`, then the text | `count|l1,n1,k1,...` |
| `material` | the index | `name|formula|c1,...|lo,hi|references`, or `none` |
| `find` | the name | the index, or `none` |

The decoders are in `tests/common/mod.rs` (`rows_of`, `index`, `unescape`, `hex`, `one`, `three`,
`pair`).

## Sources and validation routes

- Route O: the method of the stub doc, operation by operation, at 200 bits in mpmath
  (`tools/oracle/formulas.py`). Route S: a second calculation at 100 digits that does not use that
  form (another algebraic form; mpmath complex arithmetic; `mpmath.diff` for the derivatives;
  `mpmath.quad` of the Gaussian average of Lorentz terms for Brendel-Bormann, at 30 digits). The
  generator stops when O and S differ by more than 1e-40 of the scale (1e-30 for the numerical
  derivatives, 1e-20 for Brendel-Bormann).
- Route X: numpy float64 or complex128 of the plain forms, `scipy.special.wofz` for
  Brendel-Bormann, `scipy.constants` for the photon energy and the dispersion constants; kept where
  within 1e-9 of the scale. No independent package reads the YAML files or holds the records: those
  rows have no `x`. numpy is an independent calculation, not an independent library of the models:
  no Python package of these models is in the oracle environment.
- Route P: the column `mono` (n falls with the wavelength in normal dispersion; Re eps rises below
  a resonance) and the property tests of each test file.
- The bound of a float output: `|y - o| <= k (eps scale + tiny)`. `scale` is the sum of the moduli
  of the terms of the stated sum (with the condition of a difference where the method cannot avoid
  it), so a cancellation does not make the bound 0. `k` is the smallest power of two at least 4
  times the largest error of the method run at the precision of the type (mpmath rounds each
  operation), at least 16 (today 16 for every function and type; Brendel-Bormann 2^20 for f64 and
  2^8 for f32 as a floor, because its Faddeeva method is the row's choice).
- Hard cases with rows: a wavelength within 2^-30, 2^-20 and 2^-10 of a resonance (the plain form
  `l^2 - c^2` fails these rows: 7 rows in f64, 4 in f32), at a resonance and inside a band
  (`NoValue`), lambda = 1e30 (no overflow in the stable form), an oscillator within 2^-30 of its
  resonance, a metal permittivity with `|eps1| >> eps2` (the plain `n` fails), `n` within 2^-30 of
  `k`, a pole of formula 6 within 2^-20, a table node and a point 2^-40 after it, every input rule.
- f32 rule: an argument not finite in f32 is `InvalidInput`; a result not finite in f32 is
  `NoValue`. The f32 rows hold the arguments rounded to f32; the oracle uses these values.

## Accuracy table

Measured route O errors from `docs/validation-report.json`, in units of `eps * scale + tiny`
(not multiplied by the fixture bound `k`). Exact rows have no separate float measurement;
their decoded values match exactly. These measurements cover the fixture inputs only.

| Function | f64 | f32 | Exact |
|---|---|---|---|
| `brendel_bormann` | 4.258e0 | 2.439e0 | — |
| `cauchy` | 6.638e-1 | 5.227e-1 | — |
| `conrady` | 6.642e-1 | 2.600e-1 | — |
| `herzberger` | 7.228e-1 | 6.610e-1 | — |
| `group_index` | 0.000e0 | 2.312e-1 | — |
| `group_velocity_dispersion` | 8.824e-1 | 4.404e-1 | — |
| `dispersion_parameter` | 0.000e0 | 5.497e-1 | — |
| `abbe_number` | 0.000e0 | 1.060e-3 | — |
| `gas` | 1.359e-1 | 4.195e-1 | — |
| `retro` | 3.587e-1 | 2.922e-1 | — |
| `exotic` | 6.633e-1 | 6.032e-1 | — |
| `evaluate` | 6.638e-1 | 4.959e-1 | — |
| `parse_formula` | — | — | 0.000e0 |
| `parse_tabulated` | — | — | 0.000e0 |
| `material` | — | — | 0.000e0 |
| `find` | — | — | 0.000e0 |
| `refractive_index` | 8.219e-1 | 4.967e-1 | — |
| `nk_from_permittivity` | 5.000e-1 | 2.358e-1 | — |
| `permittivity_from_nk` | 0.000e0 | 1.371e-1 | — |
| `absorption_coefficient` | 9.900e-1 | 5.547e-1 | — |
| `photon_energy_ev` | 6.452e-1 | 3.133e-1 | — |
| `wavelength_um` | 6.452e-1 | 3.133e-1 | — |
| `drude` | 6.504e-1 | 4.566e-1 | — |
| `lorentz` | 5.752e-1 | 9.437e-1 | — |
| `drude_lorentz` | 8.830e-1 | 1.118e0 | — |
| `polynomial` | 6.694e-1 | 4.081e-1 | — |
| `formula4` | 6.313e-1 | 4.575e-1 | — |
| `sellmeier` | 7.206e-1 | 8.165e-1 | — |
| `sellmeier2` | 8.036e-1 | 3.684e-1 | — |
| `sellmeier_derivatives` | 1.210e0 | 1.113e0 | — |
| `interpolate_nk` | 0.000e0 | 1.090e-1 | — |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row.
If a row cannot meet a tolerance with a correct method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (arguments), the largest measured error
in units of the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `MATOPT-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `sellmeier`, oracle, fixtures, stubs, specs, gate | - |
| CAUCHY-CONRADY-HERZBERGER | `cauchy` | - |
| POLYNOMIAL-AND-FORMULA-4 | `polynomial` | - |
| GAS-RETRO-EXOTIC | `forms` | - |
| DRUDE-LORENTZ | `oscillator` | - |
| BRENDEL-BORMANN | `brendel_bormann` | - |
| NK-AND-ENERGY-CONVERSIONS | `optical` | - |
| GROUP-INDEX-AND-DISPERSION | `derived` | - |
| TABULATED-NK | `tabulated` | - |
| RII-YAML-READER | `loader` | - |
| FORMULA-DISPATCH | `formula` | CAUCHY-CONRADY-HERZBERGER, POLYNOMIAL-AND-FORMULA-4, GAS-RETRO-EXOTIC |
| BUILT-IN-MATERIALS | `materials` | FORMULA-DISPATCH |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -8 | C library (`capi/`), 95 C functions, boundary and replay tests, thread test, document and checked example | Rust function rows |
| MATOPT-WASM-1 to -5 | WebAssembly module (`wasm/`), JavaScript wrapper, gate step with fixture replay, document and checked Node example | C library rows |
| MATOPT-PYTHON-1 to -4 | Python ctypes package, fixture and thread replay tests, document and checked example | C library rows |

The nine function rows without a dependency edit disjoint files and run in parallel. Only the seed
and the report row edit `src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit
`Cargo.toml`, `README.md`, `CHANGELOG.md` and `PLAN.md`.

## Later, not in 0.1

The scope cuts above; a `specs`-shelf glass catalogue only with the maker's permission; a CC0 data
crate generated from the database files (an owner decision); Kramers-Kronig consistency checks of
tabulated data.

## Not measured or not done in the seed

- No paper and no database file was read: every citation is `read: none` with locator `missing`; the
  13 records wait for the check against the CC0 files (section "Data").
- The formulas 3, 4, 6, 7, 8 and 9 follow the database documentation as the seed author recalls it.
  The check against the CC0 `database/doc` text is a release checklist item.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`).
- libm `pow`, `exp` and `hypot` are not correctly rounded; the mirror uses correctly rounded
  functions; the factor 4 and the floor 16 of `k` cover the difference.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
