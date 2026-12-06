# Expansion after release 0.1

This is a proposal inventory, not a change to PLAN.md or an authorization to implement.
Inputs: PLAN.md (scope cuts, G1–G8, Later), PROVENANCE.md, docs/sverif/dod.md
(D1.6–D1.8, D2.19–D2.22, D5), spec/ signatures and src/lib.rs public exports.
No function bodies or other optics libraries were used as sources.
SKIPPED: upstream download, module/docstring inventory and direct paper checks; this
session forbids network access. PROVENANCE.md has no pinned database revision
(version `-`); upstream coverage and licence terms have not been independently verified.
No upstream function names or new material coefficients are claimed here.

The repository already specifies derivatives for Cauchy, Conrady, Herzberger,
polynomial and formulas 4, 6, 8, 9, plus Tauc–Lorentz, kk_eps1 and inverse
absorption/wavenumber/frequency conversions. These are not new candidates.
DOD records their disagreement with the release scope and root exports; settle that
in scope reconciliation, without treating an implemented spec as a release decision.

## Source and sizing key

- R: repository API/spec mathematics, MIT OR Apache-2.0 (Cargo.toml); new algebra,
  no copied upstream code and no new data. Cited external text remains unread.
- D: refractiveindex.info database/doc, CC0 1.0 per PROVENANCE.md, revision missing;
  formula claims inherited from specs, not a direct read. Pin/check before relying on it.
- P13: papers of the 13 records per PROVENANCE.md, article copyright, version `-`;
  no new coefficients permitted. Citation locators remain missing, read: none.
- RA: Rakic and Brendel–Bormann papers listed in PROVENANCE.md, article copyright,
  version `-`, unread; no permission to embed metal parameters follows from this row.
- U: source/licence not established in permitted inputs: research blocked until an
  owner-authorized provenance row follows a licence check. No external text read.
- All signatures below have `pub fn` and `<T: Float>` unless they use only an index;
  sketches use the current Error and Complex types. Units are stated in each row.
- Size is a count of medium rows, not elapsed time. Core `1–2m` includes Rust,
  spec, independent oracle, generated fixtures and Rust properties. Every selected
  function also needs C (f32/f64 + detail), wasm, pure Go, ctypes and pyo3 work:
  budget one additional m row per surface, plus one integration/docs row (`+6m`).
  A pyo3 surface is not established by the read inputs: an owner choice and a
  separate dependency approval are needed before that row. Other existing language
  surfaces need a separate parity decision; no binding is silently exempted.
- Tool/lint baseline: reuse the existing oracle environment and lint standard v1;
  no new checker or dependency is requested. U items need research, not a library port.
- O: mpmath 1.4.1 (BSD-3-Clause), 200-bit formulas; S: independent 100-digit form
  or differentiation; X: numpy 2.5.5/scipy 1.18.1 (BSD-3-Clause) plain expressions
  or documented calls only; P: Rust properties. These are planned, not run results.
  Keep Float/libm only, no allocation, no_std, both float types and G2 signs.

## Candidates

Each need is a prerequisite, not an added dependency. WAVE-6 is this crate;
only WAVE-3 and WAVE-4 neighbour names are established by PLAN.md.

| ID / kind | Name and Rust signature sketch | User reason and its source | Source/licence and data terms | Oracle routes | Size / owner / needs |
|---|---|---|---|---|---|
| C1 Convenience | `group_velocity(group_index: T) -> Result<T, Error>`; m/s | Users with group index can obtain velocity without repeating SI scaling (composition of spec/derived.yaml). | R; scipy.constants.c via existing optical constants provenance; no data | O: c/ng; S: reciprocal slowness; X: numpy + scipy.constants.c; P: c = ng vg | 1m +6m; WAVE-6; decide vacuum c units and positive-ng domain; no new tool/lint/crate |
| C2 Convenience | `material_abbe_number(index: usize) -> Result<T, Error>` | Users choosing a built-in optical material need its Abbe number from three model evaluations (spec/materials.yaml + derived.yaml). | R+D+P13; only existing 13 records, release data check still applies | O/S: evaluate independent models at named lines; X: numpy models; P: composition and range errors | 1–2m +6m; WAVE-6; fix d/F/C wavelength convention, no new tool/lint/crate |
| C3 Convenience | `evaluate_many(formula: u8, coefficients: &[T], wavelengths: &[T], out: &mut [T]) -> Result<usize, Error>` | Spectral sweeps otherwise repeat dispatch and buffer bookkeeping (spec/formula.yaml; PLAN G8). | R+D; caller coefficients only | O/S: model per point; X: numpy vector expression; P: scalar equality, buffer behavior | 1–2m +6m; WAVE-6; specify partial writes and validation order; no new tool/lint/crate |
| S1 Sibling | `sellmeier2_derivatives(lambda: T, a: T, terms: &[[T; 2]]) -> Result<[T; 3], Error>` | Formula-2 users need the same dispersion inputs formula-1 users receive (spec/sellmeier.yaml + derived.yaml). | R+D; no new material data | O: analytic derivative; S: mpmath.diff; X: numpy rational derivatives; P: value equality and constant limit | 1–2m +6m; WAVE-6; no explicit scope-cut reason for this missing twin, formula-1-only seed scope still holds until approved; no new tool/lint/crate |
| C4 Convenience | `evaluate_energy_ev(formula: u8, coefficients: &[T], energy_ev: T) -> Result<T, Error>` | Energy-domain spectra can reuse wavelength models without manual conversion (spec/formula.yaml + optical.yaml). | R+D; caller coefficients must use um | O/S: hc/(e E) composition; X: numpy + scipy.constants; P: wavelength equivalence, bad energy | 1m +6m; WAVE-6; decide um-only naming and error names; no new tool/lint/crate |
| S2 Sibling | `cody_lorentz(energy_ev: T, eps_inf: T, parameters: &[T]) -> Result<Complex<T>, Error>` | Absorbing-film fits may need the other gap model named in PLAN scope cuts. | U; article and parameter licence unverified, caller data only | O: independent KK quadrature; X: numpy loss form after source approval; P: passivity and limits | At least 3m +6m, split research/model/numerics; WAVE-6; closed forms unavailable was the cut and still holds; fix parameter layout before spec; no new crate authorized |
| S3 Sibling | `air_index(lambda_um: T, temperature_k: T, pressure_pa: T, humidity: T, co2_fraction: T) -> Result<T, Error>` | Metrology users need ambient conditions instead of the fixed air records (PLAN scope cuts; P13 Ciddor topic). | P13; article copyright; new coefficients require owner check and a data-scope decision | O/S: sourced density/refractivity forms; X: numpy expressions; P: dry/zero-pressure limits | At least 3m +6m; WAVE-6; temperature/pressure scope cut still holds; read paper, choose humidity/CO2 convention; no new crate authorized |
| S4 Sibling | `thermo_optic_index(n_ref: T, delta_temperature_k: T, coefficients: &[T]) -> Result<T, Error>` | Thermal design needs index change from user-supplied thermo-optic coefficients (PLAN scope cuts). | U; no model/source terms established; no embedded manufacturer data | O/S: approved polynomial model; X: numpy polynomial; P: reference-temperature identity | 2m +6m after research; WAVE-6; temperature-dependence cut still holds; select physical model and coefficient units; no new crate/tool authorized |
| S5 Sibling | `kk_residual(energy: T, measured_eps1: T, eps_inf: T, loss_table: &[[T; 2]]) -> Result<T, Error>` | Users need a numerical discrepancy for tabulated-data consistency (PLAN Later; spec/kk_table.yaml). | R; KK source inherited unread; caller table with caller's terms | O: PV quadrature minus measured value; S: segment antiderivatives; X: numpy segments; P: zero loss, linearity | 1–2m +6m; WAVE-6; consistency-check cut still holds; establish tails and avoid claiming causality from finite support; no new tool/lint/crate |
| S6 Sibling | `metal_nk(lambda_um: T, eps_inf: T, omega_p_ev: T, gamma_ev: T, oscillators: &[[T; 3]]) -> Result<Complex<T>, Error>` | Users with metal fit parameters want n/k directly from a wavelength (PLAN metal-record cut; spec/oscillator.yaml). | R+RA; caller parameters only; added metal records remain forbidden | O/S: oscillator then complex root; X: numpy complex; P: passivity and composition | 1–2m +6m; WAVE-6; missing papers/data cut still holds for records, wrapper avoids new records; choose oscillator layout/energy units; no new tool/lint/crate |
| C5 Convenience | `evaluate_entry(entry: &FormulaEntry<'_, T>, lambda_um: T) -> Result<T, Error>` | Users loading an external glass record need range-checked evaluation without unpacking fields (spec/loader.yaml + formula.yaml; PLAN glass-catalogue cut). | R+D; caller supplies text and verifies maker terms; no catalogue is distributed | O/S: parsed-coefficient model and range checks; X: numpy expression; P: entry/scalar equality and rejected extrapolation | 1–2m +6m; WAVE-6; catalogue cut still holds for embedded data; decide range semantics, no new tool/lint/crate |
| A1 Adjacent | `uniaxial_effective_index(n_o: T, n_e: T, angle_rad: T) -> Result<T, Error>` | Users of the two crystal-axis records need a direction-dependent index (PLAN birefringence cut). | U; crystal-optics source/licence not established; caller indices only | O/S: index ellipsoid forms; X: numpy trig; P: principal axes, isotropic limit | 2m +6m after research; provisional WAVE-6, owner to confirm; cut beyond two records still holds; define wave-normal angle, no polarization propagation |
| A2 Adjacent | `fresnel_normal(nk_incident: Complex<T>, nk_transmitted: Complex<T>) -> Result<[Complex<T>; 2], Error>` | A material-index user next needs interface reflection/transmission amplitudes (PLAN WAVE-3 boundary). | U; textbook source/licence check required; no material data | O/S: boundary equations; X: numpy complex; P: identical media, lossless energy | 1–2m +6m in ricemath-thinfilm WAVE-3; Fresnel scope cut still holds here; define field normalization, no new WAVE-6 dependency |
| A3 Adjacent | `film_rt(lambda_um: T, nk_incident: Complex<T>, nk_film: Complex<T>, nk_exit: Complex<T>, thickness_um: T) -> Result<[T; 2], Error>` | Coating users need reflectance/transmittance after obtaining n/k (PLAN WAVE-3). | U; source/licence check required; caller layer data | O/S: boundary solve vs transfer form; X: numpy linear solve; P: zero thickness, energy balance | At least 3m +6m in ricemath-thinfilm WAVE-3; thin-film cut still holds; fix normal incidence and passive conventions; split stability work |
| A4 Adjacent | `sphere_efficiencies(size_parameter: T, relative_index: Complex<T>) -> Result<[T; 3], Error>` | Particle users need scattering from the index (PLAN WAVE-4 neighbour). | U; scattering source/licence check required; no miepython or other library source | O/S: independent series and small-particle limit; X: approved scipy special-function calls; P: nonnegative efficiencies and extinction balance | At least 4m +6m in ricemath-mie WAVE-4; new-topic boundary still holds; choose truncation/convergence rules and approve any dependency there |

## Implementation entry conditions

A generated CC0 data crate remains a separate owner decision, not a way to relax
the 13-record limit here. Manufacturer catalogues stay caller-owned runtime input.

Drafts below are repository-derived algebra; they introduce no coefficients or fixture values.
They preserve the spec/ field layout but are intentionally outside the implemented-spec checker.
Future rows generate every reference through tools/oracle, extend replay coverage and use
error names/order fixed in the approved spec. A generator/integration row must explicitly
own files forbidden to function rows. Root exports and each binding need their own scope.
No proposed implementation row should exceed 40 minutes of writing; split larger items
into dependent rows, with tests separately budgeted and each new test under one minute.
No board reads, persistent settings, Petri changes, publishing or deployment are involved.

## Validation environment

The prescribed in-checkout TMPDIR conflicts with Octave test_pkg, which requires
"Output directory must be outside the checkout"; the prescribed gate exits 1 there.
Both runs clear the retained golangci-lint lock failure: Go lint reports `0 issues`,
and race tests and benchmarks pass with target/sverif-cache as XDG_CACHE_HOME.
For package validation, use a unique run-local temporary directory outside the
checkout, retaining the local cache:

```sh
sverif_temp=$(mktemp -d)
TMPDIR="$sverif_temp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh
```

That rerun passes all preceding checks, including Octave package tests (2/2),
Octave replay (1900 rows, zero differences), Excel (26 tests), and XLL cross-build/lint.
It exits 1 at the final XLL Wine UDF harness: wineserver cannot create its server
directory in the inherited read-only runtime location. A local XDG_RUNTIME_DIR
override also fails. GATE GREEN remains unverified; rerun with writable Wine
runtime storage. No gate, test, fixture or implementation source was changed.
Two temporary Rust document tests pass: candidate_fields_and_ranking and
proposed_spec_shape_and_links (candidate counts/fields, ranking, draft keys,
proposed status, O/X/P routes, draft links and the 400-line limit).

## Ranked list and decisions before work starts

Ranking favors reusable composition and missing symmetry over new physical models.
Only ranks 1–4 have draft specs; the rest remain gated research sketches.

1. C1 `group_velocity` — [draft](proposed/group_velocity.yaml); approve m/s and positive group index only.
2. S1 `sellmeier2_derivatives` — [draft](proposed/sellmeier2_derivatives.yaml); approve new public twin, error order and independent derivative fixtures.
3. C2 `material_abbe_number` — [draft](proposed/material_abbe_number.yaml); approve the d/F/C convention, source check and all-three-lines-in-range rule.
4. C3 `evaluate_many` — [draft](proposed/evaluate_many.yaml); approve prefix-write failure semantics and binding buffer contracts.
5. C4 `evaluate_energy_ev` — decide um-only coefficients and whether conversion composition alone merits API surface.
6. S6 `metal_nk` — decide energy-unit wrapper and row layout; keep all metal parameter records external.
7. C5 `evaluate_entry` — approve loaded-entry range enforcement and keep manufacturer terms with caller data.
8. S5 `kk_residual` — decide finite-support/tail disclaimer and reconcile existing kk_table scope first.
9. A1 `uniaxial_effective_index` — decide ownership and wave-normal angle after an approved source read.
10. S4 `thermo_optic_index` — select a sourced model without embedding any manufacturer coefficients.
11. S3 `air_index` — read the permitted paper; approve additional model coefficients and humidity convention.
12. S2 `cody_lorentz` — approve a source/licence check and fixed parameter/domain specification before implementation.
13. A2 `fresnel_normal` — assign to WAVE-3 and approve amplitude normalization there.
14. A3 `film_rt` — assign to WAVE-3 and split physical boundary, stable solver and binding work.
15. A4 `sphere_efficiencies` — assign to WAVE-4 and approve series/convergence and dependency policy there.
