SVERIF definitions of done, written from the inputs only, 2026-12-06, base 8d127c2

## Input limits

- SKIPPED: upstream sources. The refractiveindex.info database, its `database/doc` text and the papers of the
  13 records are not on disk (PROVENANCE.md says so). No download was tried. Route X (upstream) is
  therefore "where available": the upstream names come from the spec fields and PLAN.md only.
  No upstream function list was read, so "every upstream public function" is stated against the
  formula numbers 1 to 9 of the database and the PLAN.md scope list (D1.5).
- Read: PLAN.md, PROVENANCE.md, all 19 files of spec/, the `pub use` lines of src/lib.rs, the function
  names of the C header, the Go exported function names, the wasm `.d.ts` exports and the Python `.pyi` names.
  Not read: function bodies, tests/, capi/tests/, go test files, python tests, tools/oracle/.
  The Go function-name list also showed Go test function names (names only, no test text).
- Not run: any test. No value in this file is typed by hand; every numeric check is "draw a fresh point
  with the oracle" or "compare with a spec bound".
- Scope notes found while reading (for SVERIF-2 to judge, not judged here): PLAN.md says 31 public
  functions and lists Tauc-Lorentz, unit conversion beyond photon energy and Kramers-Kronig as "not in
  0.1", but spec/ holds `implemented` files for `tauc_lorentz`, `kk_table`, `optical_units` and the
  `*_derivatives` functions, and the Go and Python surfaces expose them. src/lib.rs re-exports none of them
  at the root.
- Check routes: O = oracle at stated precision, X = upstream or numpy/scipy where available,
  P = property test, R = read of a text, C = command.

## Statements

Gate command for C checks: `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`.

### D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of the 31 functions of the PLAN.md scope table exists as `pub fn` in its module and is re-exported at the crate root: sellmeier, sellmeier2, sellmeier_derivatives, cauchy, conrady, herzberger, polynomial, formula4, gas, retro, exotic, drude, lorentz, drude_lorentz, brendel_bormann, nk_from_permittivity, permittivity_from_nk, absorption_coefficient, photon_energy_ev, wavelength_um, group_index, group_velocity_dispersion, dispersion_parameter, abbe_number, interpolate_nk, parse_formula, parse_tabulated, evaluate, material, find, refractive_index | PLAN.md lines 29-43 | C: `grep -n 'pub use' src/lib.rs`; R: each name appears |
| D1.2 | `Float`, `Complex`, `Error`, `FormulaEntry`, `Material`, `MATERIALS` and `VERSION` exist as public items | PLAN.md lines 31, 41, 43; src/lib.rs `pub use` | C: grep `pub use`, `pub const` |
| D1.3 | Each function of D1.1 (except `find`, `material`, `parse_*`, which take no float type argument, and `refractive_index` with its index) is generic over `Float` and works for `f32` and `f64` | spec `types: [f32, f64]` of 19 files | C: grep signatures `<T: Float>`; P: compile a call for both types |
| D1.4 | Each signature in the `signatures` field of each spec file equals the `pub fn` signature in src (name, argument order, argument types, return type) | spec/*.yaml `signatures` | R: compare per function; C: `python tools/check_specs.py` is not run by SVERIF-2 unless the gate runs it |
| D1.5 | The formulas 1 to 9 of the database each map to a function: 1 sellmeier, 2 sellmeier2, 3 polynomial, 4 formula4, 5 cauchy, 6 gas, 7 herzberger, 8 retro, 9 exotic; the Conrady formula, `drude`, `lorentz`, `drude_lorentz` and `brendel_bormann` are the other models. Any upstream function in no PLAN.md list is named by SVERIF-2 (upstream list not available here: see Input limits) | PLAN.md lines 17-19, 29-43 | R + X where upstream is present |
| D1.6 | Items in the PLAN.md "Scope cuts" and "Later, not in 0.1" lists (Tauc-Lorentz, Cody-Lorentz, metal records, temperature and pressure dependence, Kramers-Kronig, Fresnel, thin films, glass catalogue, unit conversion beyond photon energy) are either absent or reported as a doc finding when present | PLAN.md lines 45-52, 232-236 | R: list each of these in the src module docs; C: `grep -rn 'tauc_lorentz\|kk_eps1\|extinction_coefficient\|wavenumber_per_cm\|frequency_thz' src spec` |
| D1.7 | Each function named in a spec `functions` field exists in src: cauchy_derivatives, conrady_derivatives, herzberger_derivatives, gas_derivatives, retro_derivatives, exotic_derivatives, polynomial_derivatives, formula4_derivatives, kk_eps1, tauc_lorentz, extinction_coefficient, wavenumber_per_cm, wavelength_from_wavenumber_um, frequency_thz, wavelength_from_frequency_um; or the spec status is not `implemented` | spec/cauchy_derivatives, forms_derivatives, polynomial_derivatives, kk_table, tauc_lorentz, optical_units | C: grep `pub fn <name>` in src/ |
| D1.8 | `status: implemented` is true of each of the 19 spec files: its functions exist and its `row` is merged | spec/*.yaml `status`, `row` | C: grep status; R |
| D1.9 | No `todo!`, `unimplemented!`, `unreachable!` that a public call can reach, and no stub error text remain in src/ | AGENTS.md, PLAN.md lines 244-245 | C: `grep -rn 'todo!\|unimplemented!\|stub' src` |
| D1.10 | `MATERIALS` holds exactly 13 records in the order of PLAN.md lines 65-69: fused silica, sapphire o and e, CaF2, BaF2, MgF2 o and e, ZnSe, Si, diamond, YAG, air; names are unique and `find` of each name returns its index | PLAN.md 65-69 | C: `MATERIALS.len()`; P: round trip `find(material(i).name) == i` |
| D1.11 | Each of the 13 records has a `references` text, a wavelength range and a formula number between 1 and 9 | PLAN.md 63; PROVENANCE.md | R |
| D1.12 | PROVENANCE.md and NOTICE name every embedded source; no `specs` shelf, Palik, CRC or NIST value is embedded | PLAN.md 54-63 | R: grep NOTICE and src/materials.rs for those names |
| D1.13 | The crate is `no_std` without the feature `std`, has `#![forbid(unsafe_code)]` and allocates nothing | PLAN.md G3, G8 | C: `cargo build --no-default-features`; C: `grep -n 'forbid(unsafe_code)' src/lib.rs`; C: `grep -rn 'alloc::\|Vec<\|String' src` |

### D2 Formula correct

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `sellmeier` equals n^2 = 1 + a + sum b l^2/(l^2 - c^2) at fresh points off tests/fixtures/, within bound k (eps scale + tiny), k = 16 | spec/sellmeier.yaml formula; PLAN.md 142-147 | O: new points drawn with the oracle (route O); X: numpy plain form |
| D2.2 | `sellmeier2` equals n^2 = 1 + a + sum b l^2/(l^2 - c) at fresh points | spec/sellmeier.yaml | O, X |
| D2.3 | `sellmeier_derivatives` returns n, dn, d2n that agree with the oracle derivative (route S, mpmath.diff) at fresh points, within bound | spec/sellmeier.yaml | O + S |
| D2.4 | `cauchy` equals a + sum c l^p, including negative, fractional and zero p | spec/cauchy.yaml | O, X |
| D2.5 | `conrady` equals a + b/l + c/l^3.5 | spec/cauchy.yaml | O, X |
| D2.6 | `herzberger` equals C1 + C2 L + C3 L^2 + C4 l^2 + C5 l^4 + C6 l^6 with L = 1/(l^2 - 0.028) | spec/cauchy.yaml | O, X |
| D2.7 | `polynomial` and `formula4` equal their spec formulas (n = sqrt of the sum) at fresh points; terms with zero coefficient add nothing | spec/polynomial.yaml; PLAN.md G7 | O, X |
| D2.8 | `gas`, `retro` and `exotic` equal their spec formulas at fresh points | spec/forms.yaml | O, X |
| D2.9 | `drude`, `lorentz` and `drude_lorentz` equal their spec formulas (re and im) at fresh points; the time factor is exp(-i omega t) so im >= 0 for a passive medium | spec/oscillator.yaml; PLAN.md G2 | O, X |
| D2.10 | `brendel_bormann` equals the spec formula at fresh points within norm-wise bound k 2^20 (f64) and 2^8 (f32); also agrees with `scipy.special.wofz` form within 1e-9 of the scale | spec/brendel_bormann.yaml; PLAN.md 134, 146 | O (route S quad at 30 digits), X (wofz) |
| D2.11 | `nk_from_permittivity` returns n + ik = sqrt(eps1 + i eps2) with k >= 0, and the branch by sign of eps1 loses no digits when |eps1| >> eps2 | spec/optical.yaml; PLAN.md G6 | O, X at fresh metal-like points |
| D2.12 | `permittivity_from_nk` equals (n + ik)^2 using (n - k)(n + k) for the real part | spec/optical.yaml; PLAN.md G6 | O, X |
| D2.13 | `absorption_coefficient` = 4 pi k / lambda; `photon_energy_ev` = hc/(e lambda); `wavelength_um` = hc/(e E), with h, c, e from scipy.constants (CODATA), same constants in both directions | spec/optical.yaml | O, X (scipy.constants) |
| D2.14 | `group_index` = n - l dn; `group_velocity_dispersion` = l^3 d2n / (2 pi c^2) 1e9 in ps^2/km; `dispersion_parameter` = -(l/c) d2n 1e6 in ps/(nm km); `abbe_number` = (n_d - 1)/(n_f - n_c) | spec/derived.yaml; PLAN.md G5 | O, X |
| D2.15 | `interpolate_nk` is linear in n and k between table rows, exact at nodes | spec/tabulated.yaml | O: fresh midpoints and nodes; P |
| D2.16 | `evaluate(formula, l, C1..C17)` gives the same value as the direct function of that formula number for the same coefficients, for formulas 1 to 9, with trailing zero coefficients padded | spec/formula.yaml; PLAN.md G7 | O + P: compare with the D2.1 to D2.8 functions at fresh points |
| D2.17 | `refractive_index(i, l)` equals `evaluate` on the record i inside its range | spec/materials.yaml | P: fresh wavelengths inside each of 13 ranges |
| D2.18 | `parse_formula` returns formula number, wavelength range, coefficients C1..C17 and references of a database YAML text; `parse_tabulated` returns the rows of `nk`, `n` and `k` tables | spec/loader.yaml; PLAN.md 119-122 | O: a new text built by the oracle generator; R |
| D2.19 | The `*_derivatives` functions (cauchy, conrady, herzberger, gas, retro, exotic, polynomial, formula4) agree with `mpmath.diff` of the value function at fresh points, within the 1e-30 route S bound | spec/*_derivatives.yaml | O + S |
| D2.20 | `tauc_lorentz` equals its spec closed form (eps2, and eps1 by closed partial fractions) at fresh points | spec/tauc_lorentz.yaml | O (mpmath.quad of the principal value) |
| D2.21 | `kk_eps1` equals eps_inf + (2/pi) PV integral of x eps2/(x^2 - E^2) for a piecewise-linear loss table | spec/kk_table.yaml | O (mpmath.quad) |
| D2.22 | `extinction_coefficient` = alpha l/(4 pi); `wavenumber_per_cm` = 1e4/l and its inverse; `frequency_thz` = 299.792458/l and its inverse | spec/optical_units.yaml | O |
| D2.23 | Each of the 13 records agrees with the database file and the paper it cites (PLAN.md says the values were typed from memory); SKIPPED while upstream is not on disk | PLAN.md 71-76; PROVENANCE.md 9 | X: compare with the CC0 file when present; else report "not verified" |
| D2.24 | The stable forms are at least as accurate as the plain forms within 2^-30, 2^-20 and 2^-10 of a resonance: the bound holds at fresh points near each resonance | PLAN.md G6, 148-150 | O: fresh near-resonance points |
| D2.25 | Each function in f32 equals the oracle at the f32-rounded arguments within the f32 bound; the f64 coefficients of a published formula are computed in f64 and rounded once (D45) | PLAN.md 153-154 | O: fresh points per function, f32 |

### D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each of the 31 functions returns `InvalidInput` naming the first bad argument in signature order for NaN and for +/- infinity in each float input | PLAN.md G3, G4 | P: loop over functions and arguments; the `name` equals the argument name |
| D3.2 | Rule P (finite and > 0) inputs: lambda, omega, energy, broadening, `s_j`, `n` of `abbe_number` give `InvalidInput` for 0 and for negative values | PLAN.md G4; spec range_note | P |
| D3.3 | Rule N (finite and >= 0) inputs: resonance, damping, plasma frequency, k, eps2, `c` of formula 1 accept 0 and give `InvalidInput` for -1e-300 and for -0.0 handled as 0 | PLAN.md G4 | P |
| D3.4 | Rule F inputs (coefficients, exponents, eps1, strengths) accept negative values and 0 | PLAN.md G4 | P |
| D3.5 | A subnormal input (f64 5e-324 and f32 1e-45) is accepted where the rule allows it and gives a finite value or `NoValue`, never NaN or a panic | task text D3 | P |
| D3.6 | The largest finite value of each float input (f64::MAX, f32::MAX) gives a finite result or `NoValue`, never infinity, NaN or a panic | task text D3; PLAN.md 153-154 | P |
| D3.7 | f32 rule: an f64 argument that is not finite in f32 is `InvalidInput`; a result not finite in f32 is `NoValue`, also when the f64 value would be fine | PLAN.md 153-154 | P: call each f32 function with 1e39 and a result that overflows |
| D3.8 | Each variant of `Error` (`InvalidInput`, `NoValue`) is reachable from a public call; `Error` is `#[non_exhaustive]` | PLAN.md G3 | P: one call per variant |
| D3.9 | `sellmeier` at lambda = c exactly gives `NoValue`; inside a band where n^2 <= 0 gives `NoValue`; lambda = 1e30 gives a finite value with no overflow | PLAN.md G6, 148-152; spec/sellmeier.yaml | P |
| D3.10 | `sellmeier` with no term, with c = 0, and with lambda = 5e-4 follow the spec range_note | spec/sellmeier.yaml range_note | P: O value at fresh point |
| D3.11 | `herzberger` at lambda^2 = 0.028 gives `NoValue`; within 2^-20 of the pole gives the oracle value | PLAN.md G5; spec/cauchy.yaml | P, O |
| D3.12 | `cauchy`, `conrady` and `herzberger` give `NoValue` for n <= 0 | spec/cauchy.yaml range_note | P |
| D3.13 | `polynomial` and `formula4` give `NoValue` for n^2 <= 0; `formula4` pole within 2^-25 keeps the bound; terms with zero coefficient skip a pole | PLAN.md G7; spec/polynomial.yaml | P |
| D3.14 | `gas` pole (c = lambda^-2) gives `NoValue`; within 2^-20 keeps the bound | spec/forms.yaml | P, O |
| D3.15 | `retro` with r >= 1 and `exotic` with n^2 <= 0 or at their poles give `NoValue` | spec/forms.yaml | P |
| D3.16 | A pair whose first value is 0 is left out of `evaluate`, so a zero term at a pole gives no NaN | PLAN.md G7 | P |
| D3.17 | `evaluate` with a formula number outside 1 to 9 or with more than 17 coefficients gives `InvalidInput`; a short list is padded with zeros | spec/formula.yaml | P |
| D3.18 | `drude`, `lorentz`, `drude_lorentz` at omega within 2^-30 and 2^-20 of a resonance keep the bound; a resonance with zero damping at omega = resonance gives `NoValue` | spec/oscillator.yaml | P, O |
| D3.19 | `drude` at very small and very large omega is finite or `NoValue`, never NaN | spec/oscillator.yaml | P |
| D3.20 | `nk_from_permittivity` at eps = 0 gives n = 0, k = 0; with eps1 < 0 and eps2 = 0 gives n = 0 and k = sqrt(-eps1); overflow gives `NoValue` | spec/optical.yaml range_note | P, O |
| D3.21 | `permittivity_from_nk` with n near k (within 2^-30) keeps the bound on the real part | spec/optical.yaml; PLAN.md 150 | O |
| D3.22 | `photon_energy_ev` and `wavelength_um` with tiny and huge arguments give a finite value or `NoValue` | spec/optical.yaml | P |
| D3.23 | `abbe_number` with n_f = n_c gives `NoValue` | spec/derived.yaml | P |
| D3.24 | `group_index` with a cancellation in n - l dn keeps the bound | spec/derived.yaml | O |
| D3.25 | `interpolate_nk`: lambda outside the table gives `InvalidInput`; a table with fewer than 2 rows or non-increasing wavelengths gives `InvalidInput` naming the slice; the ends and a point 2^-40 after a node are accepted | spec/tabulated.yaml | P |
| D3.26 | `refractive_index` just outside each end of `range_um` gives `InvalidInput`; an index of 13 or more gives `InvalidInput`; `material(13)` is none; `find` of an unknown name is none | spec/materials.yaml, material_table.yaml | P |
| D3.27 | `parse_formula` rejects the eleven malformed texts of the spec range_note with `InvalidInput`; accepts CRLF line ends, a block REFERENCES and an item order with the table first | spec/loader.yaml | P: new malformed texts |
| D3.28 | `parse_tabulated` with a too short output buffer, a k-only file, repeated wavelengths, wrong column counts or NaN follows the spec range_note | spec/loader.yaml | P |
| D3.29 | `brendel_bormann` with no oscillator equals the Drude part; with large omega far above the oscillators is finite; `s_j` = 0 gives `InvalidInput` | spec/brendel_bormann.yaml | P |
| D3.30 | `*_derivatives` with nonfinite derivative results give `NoValue`; nonpositive n (or n^2) gives `NoValue` | spec/*_derivatives.yaml | P |
| D3.31 | `tauc_lorentz` with c >= 2 e0 gives `InvalidInput`; E <= eg gives eps2 = 0; nonfinite output gives `NoValue` | spec/tauc_lorentz.yaml | P |
| D3.32 | `kk_eps1` with fewer than two rows, non-increasing energies, or positive loss at an endpoint outside the table gives `InvalidInput` or `NoValue` as the spec says | spec/kk_table.yaml | P |
| D3.33 | The unit functions give `InvalidInput` for 0 and negative arguments (alpha = 0 is allowed) and `NoValue` for a result that is not finite | spec/optical_units.yaml | P |
| D3.34 | Errors from a slice of rows name the slice and the argument order of the signature is the order of validation | PLAN.md G3; spec | P |
| D3.35 | `FormulaEntry` from `parse_formula` for a formula with pairs has the pair list that `evaluate` accepts (round trip of parsing and evaluation) | PLAN.md G7; spec/loader.yaml | P |

### D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Normal dispersion: n falls as the wavelength rises for the fused-silica sweep and for each sellmeier, cauchy and herzberger material away from resonance (the `mono` fixture column) | PLAN.md 140-141 | P: fresh monotone sweeps |
| D4.2 | Re eps rises with omega below a resonance of `lorentz` and `drude_lorentz` | PLAN.md 141 | P |
| D4.3 | eps2 >= 0 and k >= 0 for every passive input: `drude`, `lorentz`, `drude_lorentz`, `brendel_bormann` (positive strength) and `nk_from_permittivity` | PLAN.md G2; spec/brendel_bormann.yaml | P |
| D4.4 | Round trip: `permittivity_from_nk(nk_from_permittivity(eps))` returns eps within the bound for any eps2 >= 0 | spec/optical.yaml | P |
| D4.5 | Round trip: `wavelength_um(photon_energy_ev(l))` returns l within 4 eps; same for `wavenumber_per_cm`/`wavelength_from_wavenumber_um` and `frequency_thz`/`wavelength_from_frequency_um` | spec/optical.yaml, optical_units.yaml | P |
| D4.6 | `photon_energy_ev(l) * l` is constant (hc/e, about 1.2398 eV um) for all l | spec/optical.yaml | P with the scipy.constants value |
| D4.7 | `group_index` equals n - l dn from `sellmeier_derivatives`; with `dn` = 0 equals n | spec/derived.yaml | P |
| D4.8 | `dispersion_parameter` = -2 pi c beta2 / l^2 (follows from `group_velocity_dispersion`) up to the unit constants; it changes sign near the zero of d2n | spec/derived.yaml | P |
| D4.9 | `sellmeier` equals `sellmeier2` when c2 = c^2 for the same coefficients; `sellmeier` is invariant to the order of its terms | spec/sellmeier.yaml | P: fresh coefficients |
| D4.10 | `sellmeier` tends to sqrt(1 + a + sum b) as l tends to infinity and to 1 + a-limit as l tends to 0 (sum b l^2/(l^2 - c^2) tends to 0) | spec/sellmeier.yaml | P |
| D4.11 | `cauchy` with only a gives a; `polynomial` with only a gives sqrt(a); `conrady` with b = c = 0 gives a | spec formula fields | P |
| D4.12 | `drude` tends to eps_inf as omega tends to infinity; `lorentz` with no term equals eps_inf; `drude_lorentz` with no oscillator equals the Drude part | spec/oscillator.yaml | P |
| D4.13 | `brendel_bormann` with s_j small against g_j equals a Lorentz oscillator within a stated bound | spec/brendel_bormann.yaml validation route P | P |
| D4.14 | `interpolate_nk` result lies between the two neighbour rows for n and k; it is continuous at each node | spec/tabulated.yaml | P |
| D4.15 | A numerical derivative (central difference at a step chosen by SVERIF-2) of each value function agrees with the matching `*_derivatives` function | spec/*_derivatives.yaml | P |
| D4.16 | `evaluate` for formula k with coefficient padding is independent of the number of trailing zeros | PLAN.md G7 | P |
| D4.17 | `tauc_lorentz` eps2 is 0 below the gap eg and positive above it; eps1 tends to eps_inf at large energy | spec/tauc_lorentz.yaml | P |
| D4.18 | `kk_eps1` with zero loss gives eps_inf; it is linear in the loss values | spec/kk_table.yaml | P |
| D4.19 | Bit identity: the same input gives the same bits on two runs and in f64 through every binding (G1: `libm`, no platform math) | PLAN.md G1 | P: compare bits of Rust, C, Go and Python results for the same fresh inputs |
| D4.20 | Air n at 0.5876 um lies between 1.00027 and 1.00029 and every glass or crystal n computed from the 13 embedded records lies between 1.0 and 4.0 over its full band. This is a model sanity bound: the former 1.3 floor excludes infrared band edges. Agreement with published values remains D2.23, SKIPPED where the reference is not on disk | PLAN.md 65-76 | X: published index values only from the database file or paper when present |

### D5 Bindings agree

Surfaces present on the base: C (capi/, header capi/include/ricemath_materialsoptical.h, prefix `rm_materialsoptical_`, each function with an `_f32` twin), wasm (wasm/src/lib.rs, wrapper wasm/js/materials-optical.js and `.d.ts` exporting `load` and `MaterialsOpticalError`), Go pure (go/, one exported function per Rust function plus `Complex` helpers and the types `InvalidInputError`, `NoValueError`), Python ctypes (python/ricemath_materials_optical/: `_native.py`, `_functions.py`, `_errors.py`, `__init__.pyi` with 40 functions and `_f32` twins). Rust-only surfaces (pyo3, SIMD) are not on the base and are not checked.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | The C header exposes each Rust public function of D1.1 and D1.7 in f64 and in an `_f32` twin | header; PLAN.md 224 (95 C functions) | C: `grep -c '^int32_t rm_materialsoptical_' capi/include/*.h`; R: each name |
| D5.2 | The C status codes map the error variants: 0 OK, 1 INVALID_INPUT (`Error::InvalidInput`), 2 NO_VALUE (`Error::NoValue`), 3 NULL_POINTER, 4 PANIC, 5 UNKNOWN_ERROR (a new `#[non_exhaustive]` variant); `detail` carries the argument name through the DETAIL flags | header lines `#define RM_MATERIALSOPTICAL_*` | P: call with NaN, a pole, a null pointer |
| D5.3 | A null output or input pointer returns code 3 and does not write or crash | header | P in C |
| D5.4 | No panic crosses the C boundary; code 4 is returned for a caught panic | header | R: grep `catch_unwind` in capi/src/lib.rs |
| D5.5 | The wasm module exposes through `load` each function of the C surface and its wrapper throws `MaterialsOpticalError` carrying code and argument name for codes 1 and 2 | wasm/js/materials-optical.d.ts | R: list exports; P: Node call with NaN |
| D5.6 | The Go package has one exported function for each Rust public function (including the derivative, unit, `TaucLorentz` and `KkEps1` ones); the Go list is checked by the test `TestEveryRustFunctionHasAGoFunction` and by a fresh grep of `^func [A-Z]` | go/*.go | C: `grep -n '^func [A-Z]' go/*.go`; compare with D1.1 |
| D5.7 | The Go errors `InvalidInputError` and `NoValueError` map `Error::InvalidInput` and `Error::NoValue`, support `errors.Is`, and the name of the argument is the Rust name | go/errors.go | P: Go call with NaN and a pole |
| D5.8 | The Python package exposes each C function in f64 and `_f32`; `_errors.py` maps codes 1 to 5 to distinct exception classes | python/ricemath_materials_optical/__init__.pyi, _errors.py | R: compare names with the header |
| D5.9 | Each binding returns, for fresh points, the same value as the Rust function within the route tolerance (bit-identical where G1 applies) | PLAN.md G1, 224-226 | P: SVERIF-2 fresh points through each binding |
| D5.10 | Each binding replays the three files of tests/fixtures/ (values.tsv, values_f32.tsv, exact.tsv) within the route tolerances and fails on a changed value | PLAN.md 106-125 | C: run each binding replay once (SVERIF-2); P: change one value and see a failure |
| D5.11 | `parse_formula`, `parse_tabulated`, `material`, `find` in each binding return the same text and numbers as Rust, including `none` | spec/loader.yaml, material_table.yaml | P |
| D5.12 | The slice arguments (terms, oscillators, table rows) are passed flat in each binding and the row layout (2, 3 or 4 values per row) equals the Rust one; a wrong length gives `InvalidInput` | PLAN.md G8, 108-112 | P |
| D5.13 | Each binding is safe to call from threads (C library thread test) | PLAN.md 224 | C: run the thread test |
| D5.14 | The binding docs under docs/*.md name the same function lists and the same error mapping as the code; an outdated PLAN.md sentence "later: C ABI and other languages" is a doc finding only | docs/c-api.md, wasm.md, go.md, python.md; PLAN.md 51-52 | R |

### D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each public function (Rust root and module) has a doc comment that states units, valid range (the rule P, N or F of each argument), a citation and the f32 rule | task text D6; PLAN.md G4, G5 | R + C: `cargo doc --no-deps`, lint of missing docs |
| D6.2 | Each public function has one doc example that compiles and runs | task text D6 | C: `cargo test --doc` |
| D6.3 | The doc of each function says whether it computes in f64 and rounds once (published f64 coefficients) or uses the caller's number type (general algorithms and types), as owner decision D45 | task text D6 | R: one function per class: sellmeier, `interpolate_nk`, `photon_energy_ev`, `Complex` |
| D6.4 | Wavelength units are stated: micrometre for the built-in records; formula 7 constant 0.028 um^2; `group_velocity_dispersion` in ps^2/km; `dispersion_parameter` in ps/(nm km); derivatives in inverse wavelength units | PLAN.md G5 | R |
| D6.5 | The doc of the sign rule (time factor exp(-i omega t), eps2 >= 0, k >= 0) is on `Complex` or on the oscillator module | PLAN.md G2 | R |
| D6.6 | Each citation in a spec file is also in the source doc of the function and in PROVENANCE.md; no locator is given that was not read (`read: none` gives locator `missing`) | spec/*.yaml citations; AGENTS.md | R |
| D6.7 | README table, CHANGELOG and docs/validation-report.json list the same functions and the same f64 and f32 errors as PLAN.md "Accuracy table" | PLAN.md 156-194; docs/validation-report.json | R: compare; C: run `examples/validation_report.rs` once |
| D6.8 | The PROVENANCE WARNING (coefficients typed from memory) is in README and docs/release-checklist-0.1.md | PLAN.md 71-76 | R |

### D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Fixtures in tests/fixtures/ and tests/data/ come from `tools/oracle` generators or upstream; tests/fixtures/MANIFEST names the generator of each file and its hash | PLAN.md 196-202; MANIFEST | R + C: `cat tests/fixtures/MANIFEST`; hash check |
| D7.2 | No test computes its expected value with the crate's own function | task text D7 | R: sample the test of each function for an expected value from the crate |
| D7.3 | No tolerance in a test is wider than the spec allows: k = 16 (or 2^20 and 2^8 for Brendel-Bormann); the fixture bound `|y - o| <= k (eps scale + tiny)`; no relative tolerance 1e-6 on a function whose spec gives eps | PLAN.md 142-147; spec range_note | C: `grep -rn 'epsilon\|tol\|1e-' tests` and compare per function |
| D7.4 | No test is `#[ignore]` without a reason, and no `#[allow]` or lint switch-off exists (lint standard v1) | AGENTS.md; CLAUDE.md | C: `grep -rn '#\[ignore\|#\[allow\|noqa' src tests capi go python wasm` |
| D7.5 | The guard tests prove that a broken value fails (tests/replay_guard.rs), and the same for the C, Go, Python and wasm replays | PLAN.md 244-245 | P: change one fixture value in a copy and see each replay fail |
| D7.6 | Mutation testing reaches the bar of docs/mutants/: each listed surviving mutant is explained or none survive | AGENTS.md; docs/mutants/ | R: read the mutants summary; no new run is required |
| D7.7 | Each function has a test of the f32 type and the f64 type; each error variant has a test that names the argument | spec `types`; PLAN.md G3 | R: list tests per function |
| D7.8 | Each fixture family includes the hard cases of PLAN.md 148-152 (near a resonance 2^-30, 2^-20, 2^-10; at a resonance; lambda = 1e30; n near k; a table node plus 2^-40) | PLAN.md 148-152 | C: `grep` fixture rows by function |
| D7.9 | `tools/gate.sh` exits 0 and its last line is `GATE GREEN` at the base | task text | C: the gate command at the top of Statements |

## Count

D1 13, D2 25, D3 35, D4 20, D5 14, D6 8, D7 9: 124 statements.
