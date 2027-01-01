# Functions and uncertain inputs

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This inventory describes the existing plain Rust API. It does not add uncertainty
support. A function is in scope when it accepts real scalar inputs and returns a
number or a small record of numbers. A complex input counts as two real inputs.
A material record is fixed metadata; only its wavelength is an uncertain input.
Arrays and slices are excluded, including fixed coefficient arrays. A derivative
record returned by a scalar-input function remains in scope. Root re-exports are
the same functions and do not create extra rows. The C declarations and both Rust
precisions are separately pinned by `tests/plain_api_unchanged.rs`.

P means finite and strictly positive; N means finite and nonnegative; F means
finite. All model outputs must be finite in the requested precision. Unless a
row states otherwise, an invalid input returns `InvalidInput`, and an undefined,
nonpositive index or overflowing result returns `NoValue`. These errors are
boundaries, not numeric values to propagate through. No function clamps a valid
scalar input. Rounding boundaries of IEEE arithmetic are not formula seams.

| Function | Scope | Input limits | Seams | Source |
|---|---|---|---|---|
| `Complex::abs` | Out: numeric helper | — | — | [complex.rs:132](../src/complex.rs#L132) |
| `Complex::conj` | Out: numeric helper | — | — | [complex.rs:87](../src/complex.rs#L87) |
| `Complex::is_finite` | Out: numeric helper | — | — | [complex.rs:179](../src/complex.rs#L179) |
| `Complex::new` | Out: numeric helper | — | — | [complex.rs:43](../src/complex.rs#L43) |
| `Complex::norm_sqr` | Out: numeric helper | — | — | [complex.rs:111](../src/complex.rs#L111) |
| `Complex::real` | Out: numeric helper | — | — | [complex.rs:65](../src/complex.rs#L65) |
| `Complex::scale` | Out: numeric helper | — | — | [complex.rs:154](../src/complex.rs#L154) |
| `Float::abs` | Out: numeric helper | — | — | [float.rs:59](../src/float.rs#L59) |
| `Float::atan2` | Out: numeric helper | — | — | [float.rs:83](../src/float.rs#L83) |
| `Float::cos` | Out: numeric helper | — | — | [float.rs:80](../src/float.rs#L80) |
| `Float::exp` | Out: numeric helper | — | — | [float.rs:68](../src/float.rs#L68) |
| `Float::fma` | Out: numeric helper | — | — | [float.rs:86](../src/float.rs#L86) |
| `Float::from_f64` | Out: numeric helper | — | — | [float.rs:53](../src/float.rs#L53) |
| `Float::hypot` | Out: numeric helper | — | — | [float.rs:74](../src/float.rs#L74) |
| `Float::is_finite` | Out: numeric helper | — | — | [float.rs:89](../src/float.rs#L89) |
| `Float::ln` | Out: numeric helper | — | — | [float.rs:71](../src/float.rs#L71) |
| `Float::powf` | Out: numeric helper | — | — | [float.rs:65](../src/float.rs#L65) |
| `Float::sin` | Out: numeric helper | — | — | [float.rs:77](../src/float.rs#L77) |
| `Float::sqrt` | Out: numeric helper | — | — | [float.rs:62](../src/float.rs#L62) |
| `Float::to_f64` | Out: numeric helper | — | — | [float.rs:56](../src/float.rs#L56) |
| `batch::absorption_coefficient_batch` | Out: batch arrays | — | — | [batch.rs:63](../src/batch.rs#L63) |
| `batch::batch_force_scalar` | Out: batch/SIMD helper | — | — | [dispatch.rs:70](../src/batch/dispatch.rs#L70) |
| `batch::batch_kernel` | Out: batch/SIMD helper | — | — | [dispatch.rs:23](../src/batch/dispatch.rs#L23) |
| `batch::photon_energy_ev_batch` | Out: batch arrays | — | — | [batch.rs:99](../src/batch.rs#L99) |
| `brendel_bormann::brendel_bormann` | Out: array or slice input | — | — | [brendel_bormann.rs:101](../src/brendel_bormann.rs#L101) |
| `cauchy::cauchy` | Out: array or slice input | — | — | [cauchy.rs:102](../src/cauchy.rs#L102) |
| `cauchy::cauchy_derivatives` | Out: array or slice input | — | — | [cauchy.rs:244](../src/cauchy.rs#L244) |
| `cauchy::conrady` | In scope | lambda P; a,b,c F; computed n > 0 | Smooth on valid domain; n=0 rejected; lambda=0 excluded | [cauchy.rs:146](../src/cauchy.rs#L146) |
| `cauchy::conrady_derivatives` | In scope | conrady limits; all three outputs finite | Same domain as conrady; b=0 and c=0 skip derivative terms: F | [cauchy.rs:296](../src/cauchy.rs#L296) |
| `cauchy::conrady_derivatives_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [cauchy.rs:465](../src/cauchy.rs#L465) |
| `cauchy::conrady_derivatives_u` | Out: uncertainty API (does not add a plain function) | — | — | [cauchy.rs:440](../src/cauchy.rs#L440) |
| `cauchy::conrady_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [cauchy.rs:387](../src/cauchy.rs#L387) |
| `cauchy::cauchy_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/cauchy.rs) |
| `cauchy::herzberger_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/cauchy.rs) |
| `forms::gas_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/forms.rs) |
| `forms::retro_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/forms.rs) |
| `forms::exotic_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/forms.rs) |
| `polynomial::formula4_u` | Out: uncertainty API (does not add a plain function) | — | — | [Source](../src/polynomial.rs) |
| `cauchy::conrady_u` | Out: uncertainty API (does not add a plain function) | — | — | [cauchy.rs:367](../src/cauchy.rs#L367) |
| `cauchy::herzberger` | Out: array or slice input | — | — | [cauchy.rs:192](../src/cauchy.rs#L192) |
| `cauchy::herzberger_derivatives` | Out: array or slice input | — | — | [cauchy.rs:335](../src/cauchy.rs#L335) |
| `derived::abbe_number` | In scope | n_d,n_f,n_c P; n_f != n_c | n_f=n_c: excluded pole; see B | [derived.rs:222](../src/derived.rs#L222) |
| `derived::abbe_number_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:453](../src/derived.rs#L453) |
| `derived::abbe_number_u` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:434](../src/derived.rs#L434) |
| `derived::dispersion_parameter` | In scope | lambda P; d2n_dlambda2 F | None inside domain | [derived.rs:179](../src/derived.rs#L179) |
| `derived::dispersion_parameter_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:388](../src/derived.rs#L388) |
| `derived::dispersion_parameter_u` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:370](../src/derived.rs#L370) |
| `derived::group_index` | In scope | lambda,n P; dn_dlambda F | None inside domain | [derived.rs:91](../src/derived.rs#L91) |
| `derived::group_index_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:264](../src/derived.rs#L264) |
| `derived::group_index_u` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:245](../src/derived.rs#L245) |
| `derived::group_velocity_dispersion` | In scope | lambda P; d2n_dlambda2 F | None inside domain | [derived.rs:136](../src/derived.rs#L136) |
| `derived::group_velocity_dispersion_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:324](../src/derived.rs#L324) |
| `derived::group_velocity_dispersion_u` | Out: uncertainty API (does not add a plain function) | — | — | [derived.rs:303](../src/derived.rs#L303) |
| `forms::exotic` | Out: array or slice input | — | — | [forms.rs:209](../src/forms.rs#L209) |
| `forms::exotic_derivatives` | Out: array or slice input | — | — | [forms.rs:337](../src/forms.rs#L337) |
| `forms::gas` | Out: array or slice input | — | — | [forms.rs:98](../src/forms.rs#L98) |
| `forms::gas_derivatives` | Out: array or slice input | — | — | [forms.rs:251](../src/forms.rs#L251) |
| `forms::retro` | Out: array or slice input | — | — | [forms.rs:156](../src/forms.rs#L156) |
| `forms::retro_derivatives` | Out: array or slice input | — | — | [forms.rs:294](../src/forms.rs#L294) |
| `formula::evaluate` | Out: array or slice input | — | — | [formula.rs:93](../src/formula.rs#L93) |
| `loader::parse_formula` | Out: text parser / caller buffer | — | — | [loader.rs:197](../src/loader.rs#L197) |
| `loader::parse_tabulated` | Out: text parser / caller buffer | — | — | [loader.rs:292](../src/loader.rs#L292) |
| `materials::find` | Out: exact name lookup | — | — | [materials.rs:317](../src/materials.rs#L317) |
| `materials::material` | Out: exact integer lookup | — | — | [materials.rs:286](../src/materials.rs#L286) |
| `materials::refractive_index` | In scope | lambda_um F within inclusive material.range_um; <=17 coefficients; formula 1..9; model rules | Range ends: E; fixed record selects one formula; no table-row switching | [materials.rs:363](../src/materials.rs#L363) |
| `materials::refractive_index_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [materials.rs:424](../src/materials.rs#L424) |
| `materials::refractive_index_u` | Out: uncertainty API (does not add a plain function) | — | — | [materials.rs:398](../src/materials.rs#L398) |
| `optical::absorption_coefficient` | In scope | k N; lambda P | None inside domain | [optical.rs:195](../src/optical.rs#L195) |
| `optical::absorption_coefficient_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:441](../src/optical.rs#L441) |
| `optical::absorption_coefficient_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:423](../src/optical.rs#L423) |
| `optical::extinction_coefficient` | In scope | alpha N; lambda P | None inside domain | [optical.rs:302](../src/optical.rs#L302) |
| `optical::extinction_coefficient_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:503](../src/optical.rs#L503) |
| `optical::extinction_coefficient_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:485](../src/optical.rs#L485) |
| `optical::frequency_thz` | In scope | lambda_um P | None inside domain | [optical.rs:381](../src/optical.rs#L381) |
| `optical::frequency_thz_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:781](../src/optical.rs#L781) |
| `optical::frequency_thz_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:766](../src/optical.rs#L766) |
| `optical::nk_from_permittivity` | In scope | eps.re F; eps.im N | eps.re=0: A; eps=(0,0): singular boundary A0 | [optical.rs:97](../src/optical.rs#L97) |
| `optical::nk_from_permittivity_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:968](../src/optical.rs#L968) |
| `optical::nk_from_permittivity_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:946](../src/optical.rs#L946) |
| `optical::permittivity_from_nk` | In scope | n,k N | None inside domain; n=k is smooth (factored difference) | [optical.rs:151](../src/optical.rs#L151) |
| `optical::permittivity_from_nk_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:904](../src/optical.rs#L904) |
| `optical::permittivity_from_nk_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:882](../src/optical.rs#L882) |
| `optical::photon_energy_ev` | In scope | lambda_um P | None inside domain | [optical.rs:236](../src/optical.rs#L236) |
| `optical::photon_energy_ev_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:564](../src/optical.rs#L564) |
| `optical::photon_energy_ev_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:547](../src/optical.rs#L547) |
| `optical::wavelength_from_frequency_um` | In scope | frequency_thz P | None inside domain | [optical.rs:406](../src/optical.rs#L406) |
| `optical::wavelength_from_frequency_um_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:839](../src/optical.rs#L839) |
| `optical::wavelength_from_frequency_um_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:822](../src/optical.rs#L822) |
| `optical::wavelength_from_wavenumber_um` | In scope | wavenumber_per_cm P | None inside domain | [optical.rs:356](../src/optical.rs#L356) |
| `optical::wavelength_from_wavenumber_um_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:725](../src/optical.rs#L725) |
| `optical::wavelength_from_wavenumber_um_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:705](../src/optical.rs#L705) |
| `optical::wavelength_um` | In scope | energy_ev P | None inside domain | [optical.rs:276](../src/optical.rs#L276) |
| `optical::wavelength_um_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:613](../src/optical.rs#L613) |
| `optical::wavelength_um_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:598](../src/optical.rs#L598) |
| `optical::wavenumber_per_cm` | In scope | lambda_um P | None inside domain | [optical.rs:330](../src/optical.rs#L330) |
| `optical::wavenumber_per_cm_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:664](../src/optical.rs#L664) |
| `optical::wavenumber_per_cm_u` | Out: uncertainty API (does not add a plain function) | — | — | [optical.rs:647](../src/optical.rs#L647) |
| `oscillator::drude` | In scope | omega P; eps_inf F; omega_p,gamma N | Smith division at omega=gamma: C; omega=0 excluded | [oscillator.rs:118](../src/oscillator.rs#L118) |
| `oscillator::drude_lorentz` | Out: array or slice input | — | — | [oscillator.rs:231](../src/oscillator.rs#L231) |
| `oscillator::drude_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [oscillator.rs:383](../src/oscillator.rs#L383) |
| `oscillator::drude_u` | Out: uncertainty API (does not add a plain function) | — | — | [oscillator.rs:359](../src/oscillator.rs#L359) |
| `oscillator::lorentz` | Out: array or slice input | — | — | [oscillator.rs:167](../src/oscillator.rs#L167) |
| `oscillator::tauc_lorentz` | In scope | energy,e0,c P; eps_inf F; a,eg N; c < 2 e0 | energy=eg: D; a=0: D0; domain ends at c=2 e0 | [oscillator.rs:286](../src/oscillator.rs#L286) |
| `oscillator::tauc_lorentz_propagate` | Out: uncertainty API (does not add a plain function) | — | — | [oscillator.rs:473](../src/oscillator.rs#L473) |
| `oscillator::tauc_lorentz_u` | Out: uncertainty API (does not add a plain function) | — | — | [oscillator.rs:446](../src/oscillator.rs#L446) |
| `polynomial::formula4` | Out: array or slice input | — | — | [polynomial.rs:160](../src/polynomial.rs#L160) |
| `polynomial::formula4_derivatives` | Out: array or slice input | — | — | [polynomial.rs:322](../src/polynomial.rs#L322) |
| `polynomial::polynomial` | Out: array or slice input | — | — | [polynomial.rs:97](../src/polynomial.rs#L97) |
| `polynomial::polynomial_derivatives` | Out: array or slice input | — | — | [polynomial.rs:258](../src/polynomial.rs#L258) |
| `sellmeier::sellmeier` | Out: array or slice input | — | — | [sellmeier.rs:115](../src/sellmeier.rs#L115) |
| `sellmeier::sellmeier2` | Out: array or slice input | — | — | [sellmeier.rs:169](../src/sellmeier.rs#L169) |
| `sellmeier::sellmeier_derivatives` | Out: array or slice input | — | — | [sellmeier.rs:240](../src/sellmeier.rs#L240) |
| `tabulated::interpolate_nk` | Out: array or slice input | — | — | [tabulated.rs:94](../src/tabulated.rs#L94) |
| `tabulated::kk_eps1` | Out: array or slice input | — | — | [tabulated.rs:160](../src/tabulated.rs#L160) |
| `uncertain::exact` | Out: uncertainty API (does not add a plain function) | — | — | [uncertain.rs:41](../src/uncertain.rs#L41) |
| `uncertain::new` | Out: uncertainty API (does not add a plain function) | — | — | [uncertain.rs:24](../src/uncertain.rs#L24) |
| `uncertain::std_dev` | Out: uncertainty API (does not add a plain function) | — | — | [uncertain.rs:72](../src/uncertain.rs#L72) |
| `uncertain::value` | Out: uncertainty API (does not add a plain function) | — | — | [uncertain.rs:58](../src/uncertain.rs#L58) |

## Seam measurements

The following calculations use mpmath at **50 decimal digits**, from the formulas
and branches in the source links above. They use test numbers, not material data.
Regenerate with `python3 -I tools/oracle/gen_uncertainty_scope.py`. The Python and
mpmath versions are recorded below. No optics package is used.

The signed step is right limit minus left limit. Slopes are derivatives with
respect to the crossing variable, with other inputs held fixed; pairs mean
(real, imaginary). Analytic common limits are used where they exist. At the
Tauc-Lorentz gap, samples at gap +/- 1e-20 approach the common limit, with a
residual of order h log(h) in the slopes; displayed digits are limited accordingly.

For illustration, take an expected **output std_dev of 0.001** in each displayed
component (dimensionless n, k or permittivity). For a derivative record at a
wavelength in um, use 0.001, 0.001/um and 0.001/um^2 for its three components.
The corner threshold in the corresponding output unit is then
0.00001. By the requested rule, a finite step of at most this threshold is called
**corner**, including a smooth implementation seam; a larger step is a **jump**.
This is a stated example, not a universal uncertainty estimate. A caller must
compare the step with its own propagated output std_dev. At singular boundaries
there is no finite step or two-sided slope and linear propagation is unsuitable.

| Seam / test inputs | Left value | Right value | Step | Left slope | Right slope | Result |
|---|---|---|---|---|---|---|
| A: eps.re=0, eps.im=2 | (1.0, 1.0) | (1.0, 1.0) | (0.0, 0.0) | (0.25, -0.25) | (0.25, -0.25) | corner (smooth) |
| C: omega=gamma=1, eps_inf=1.5, omega_p=2 | (-0.5, 2.0) | (-0.5, 2.0) | (0.0, 0.0) | (2.0, -4.0) | (2.0, -4.0) | corner (smooth) |
| D: energy=eg=1; eps_inf=1.5, a=2, e0=3, c=0.5 | (1.8057302417, 0.0) | (1.8057302417, 4.66926070039e-42) | limit (0,0); sample (1.8131185587e-21, 4.66926070039e-42) | (0.0906559279349, 0.0) | (0.0906559279349, 9.33852140078e-22) | corner (C1; second derivative singular) |
| D0: a=0, energy=2 | (1.5,0) endpoint | (1.5,0) limit | (0,0) | outside domain | (0.252748106651, 0.0288461538462) | one-sided corner |
| F: conrady_derivatives b=0; lambda=1, a=1.5, b=0.0, c=0.001 | (1.501, -0.0035, 0.01575) | (1.501, -0.0035, 0.01575) | (0.0, 0.0, 0.0) | (1.0, -1.0, 2.0) | (1.0, -1.0, 2.0) | corner (smooth coefficient limit) |
| F: conrady_derivatives c=0; lambda=1, a=1.5, b=0.01, c=0.0 | (1.51, -0.01, 0.02) | (1.51, -0.01, 0.02) | (0.0, 0.0, 0.0) | (1.0, -3.5, 15.75) | (1.0, -3.5, 15.75) | corner (smooth coefficient limit) |

A0: At eps.im=0, the root changes from (0,sqrt(-eps.re)) to
(sqrt(eps.re),0) at the origin. Both limits are (0,0), so the value
step is zero (corner by the stated rule); the respective nonzero-component slopes
diverge as -1/(2 sqrt(-eps.re)) and 1/(2 sqrt(eps.re)). There is no finite
linearization at the origin. For eps.im>0 the A seam is smooth; its slope is
(1/(2 sqrt(2 eps.im)), -1/(2 sqrt(2 eps.im))). Along eps.im=0 away from
the origin there is only a one-sided input domain in eps.im.

B: With n_d=1.5, n_c=1.5 and crossing n_f=1.5, the Abbe number is
0.5/(n_f-1.5). Its limits are -infinity and +infinity, and both slopes tend
to -infinity. This is an excluded pole (unbounded jump), not a finite corner.
If n_d=1 exactly, the punctured value is zero, but the call at the pole still
returns NoValue. The uncertainty support must retain that domain restriction.

D0: At a=0 the Tauc-Lorentz code returns eps_inf directly. For fixed
energy=2, eps_inf=1.5, e0=3, c=0.5, eg=1, the right limit and derivative
are measured below. There is no negative-a domain, hence no left slope. The
right-limit value step from the endpoint value is zero (corner by the rule).
At eg=0 the nonnegative-gap boundary is likewise one-sided. At c=2 e0 the
function rejects the input; neither an accepted value beyond the boundary nor a
two-sided step exists. No clamp or accepted regime lies beyond it.

E: A material wavelength is accepted at both range endpoints and rejected outside.
Within that interval the selected formula applies without a table change. Value
and slope at an endpoint depend on the supplied record and that formula; there
is no numeric outside value, step or outside slope. The real-index domain cuts
of conrady and conrady_derivatives (n<=0), and all nonfinite-result cuts, have
the same error-boundary status. They must not be assigned a made-up outside value.
The f32 material path evaluates published f64 coefficients in f64 and rounds once.

## Release notes

The plain API is unchanged. This table records limits and seams for later work.

Generator environment: mpmath 1.3.0; Python 3.14.4; precision 50 decimal digits.

## Function meanings

The names above refer to these plain operations.

### absorption_coefficient_batch

**In plain words:** Computes the absorption for each pair of extinction coefficient and wavelength.

### batch_kernel

**In plain words:** Tells you which implementation runs the batch functions.

### photon_energy_ev_batch

**In plain words:** Converts each vacuum wavelength in micrometres to photon energy in eV.

### brendel_bormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

### cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

### conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

### herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

### abbe_number

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

### dispersion_parameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

### group_index

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

### group_velocity_dispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

### exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

### gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

### retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

### evaluate

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

### parse_formula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

### parse_tabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

### find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

### material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

### refractive_index

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

### absorption_coefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

### nk_from_permittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

### permittivity_from_nk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

### photon_energy_ev

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

### wavelength_um

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

### drude

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

### drude_lorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

### lorentz

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

### formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

### polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

### sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

### sellmeier_derivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

### sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

### interpolate_nk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
