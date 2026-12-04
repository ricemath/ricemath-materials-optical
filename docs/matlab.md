# MATLAB and Octave functions

## Status

Version 0.1.0 is not published. `ricemath.materialsoptical` calls the Rust core through the C library and one MEX gateway; it requires no MATLAB toolbox. The Octave package contains a prebuilt binary specific to its platform and Octave ABI.

## Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0, a C99 compiler and `mkoctfile`, run the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_materialsoptical_mex
```

In Octave, add the checkout paths, then build and install a package:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
addpath(fullfile(root, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_materialsoptical_mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
clear ricemath_materialsoptical_mex;
pkg('load', 'ricemath-materialsoptical');
ricemath.materialsoptical.photon_energy_ev(1)
```

`build_pkg` stages source support files, the generated namespace, MEX, DESCRIPTION, both licences, COPYING and an INDEX from `--list` under `out_dir`, outside the checkout (symlinks resolved). It checks the Cargo version, removes staging and returns `ricemath-materialsoptical-0.1.0.tar.gz`. Remove an installation with `pkg('unload', 'ricemath-materialsoptical')` then `pkg('uninstall', '-local', 'ricemath-materialsoptical')`.

## Build with MATLAB

Build the C static library as above, then run this Linux command in MATLAB from the repository root:

```matlab
mex('-R2017b', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_materials_optical_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_materialsoptical_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Other platforms need native library names and linker options. Build against MATLAB's headers and separate-complex API; Octave binaries cannot be reused. The gate has no MATLAB licence: MATLAB compilation and `checkcode` are owner validation steps (D54).

## API

All MATLAB calls below have the prefix `ricemath.materialsoptical.`. Numeric inputs are full `double` or `single` arrays. Any `single` numeric argument selects `_f32` and single results; otherwise the calls use double. Scalars broadcast; nonscalars must have equal sizes. Complex results are native arrays; derivatives append a dimension of size 3 ordered `[n, dn, d2n]`.

Slices are flat real vectors in row order: pass `[b1 c1 b2 c2]`, not a matrix. Row widths are 2 for Sellmeier/gas `[b,c]` and Cauchy/polynomial `[c,p]`; 3 for Lorentz `[strength,resonance,damping]`, Drude-Lorentz `[f,resonance,damping]` and interpolation `[lambda,n,k]`; 4 for Brendel-Bormann `[f,resonance,damping,sigma]`; 2 for `kk_eps1` `[energy,eps2]`. Empty slices are allowed subject to model rules. Fixed `c` lengths are 6 for Herzberger/exotic, 4 for retro and 17 for formula4, including derivatives; `evaluate` accepts variable-length coefficients.

Wavelengths use the coefficients' unit (um for built-ins); photon energy uses eV, frequency THz, wavenumber inverse cm. Oscillator frequencies share one unit per call. GVD is ps^2/km and dispersion ps/(nm km) for wavelengths in um. See [the C API](c-api.md) for model rules. Text inputs/outputs are character vectors encoded/decoded as UTF-8; outputs are copied into MATLAB/Octave-owned storage.

| C export(s) | MATLAB call | Arguments | Result or fields |
|---|---|---|---|
| `rm_materialsoptical_abbe_number`, `rm_materialsoptical_abbe_number_f32` | `abbe_number()` | `n_d, n_f, n_c` | real array, in the input shape |
| `rm_materialsoptical_absorption_coefficient`, `rm_materialsoptical_absorption_coefficient_f32` | `absorption_coefficient()` | `k, lambda` | real array, in the input shape |
| `rm_materialsoptical_brendel_bormann`, `rm_materialsoptical_brendel_bormann_f32` | `brendel_bormann()` | `omega, omega_p, f0, gamma0, oscillators` | complex array, in the input shape |
| `rm_materialsoptical_cauchy`, `rm_materialsoptical_cauchy_f32` | `cauchy()` | `lambda, a, terms` | real array, in the input shape |
| `rm_materialsoptical_cauchy_derivatives`, `rm_materialsoptical_cauchy_derivatives_f32` | `cauchy_derivatives()` | `lambda, a, terms` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_conrady`, `rm_materialsoptical_conrady_f32` | `conrady()` | `lambda, a, b, c` | real array, in the input shape |
| `rm_materialsoptical_conrady_derivatives`, `rm_materialsoptical_conrady_derivatives_f32` | `conrady_derivatives()` | `lambda, a, b, c` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_dispersion_parameter`, `rm_materialsoptical_dispersion_parameter_f32` | `dispersion_parameter()` | `lambda, d2n_dlambda2` | real array, in the input shape |
| `rm_materialsoptical_drude`, `rm_materialsoptical_drude_f32` | `drude()` | `omega, eps_inf, omega_p, gamma` | complex array, in the input shape |
| `rm_materialsoptical_drude_lorentz`, `rm_materialsoptical_drude_lorentz_f32` | `drude_lorentz()` | `omega, omega_p, f0, gamma0, oscillators` | complex array, in the input shape |
| `rm_materialsoptical_evaluate`, `rm_materialsoptical_evaluate_f32` | `evaluate()` | `formula, coefficients, lambda` | real array, in the input shape |
| `rm_materialsoptical_exotic`, `rm_materialsoptical_exotic_f32` | `exotic()` | `lambda, c` | real array, in the input shape |
| `rm_materialsoptical_exotic_derivatives`, `rm_materialsoptical_exotic_derivatives_f32` | `exotic_derivatives()` | `lambda, c` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_extinction_coefficient`, `rm_materialsoptical_extinction_coefficient_f32` | `extinction_coefficient()` | `alpha, lambda` | real array, in the input shape |
| `rm_materialsoptical_find`, `rm_materialsoptical_find_f32` | `find()` | `name` | material struct, or [] when the record is absent |
| `rm_materialsoptical_formula4`, `rm_materialsoptical_formula4_f32` | `formula4()` | `lambda, c` | real array, in the input shape |
| `rm_materialsoptical_formula4_derivatives`, `rm_materialsoptical_formula4_derivatives_f32` | `formula4_derivatives()` | `lambda, c` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_frequency_thz`, `rm_materialsoptical_frequency_thz_f32` | `frequency_thz()` | `lambda_um` | real array, in the input shape |
| `rm_materialsoptical_gas`, `rm_materialsoptical_gas_f32` | `gas()` | `lambda, a, terms` | real array, in the input shape |
| `rm_materialsoptical_gas_derivatives`, `rm_materialsoptical_gas_derivatives_f32` | `gas_derivatives()` | `lambda, a, terms` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_group_index`, `rm_materialsoptical_group_index_f32` | `group_index()` | `lambda, n, dn_dlambda` | real array, in the input shape |
| `rm_materialsoptical_group_velocity_dispersion`, `rm_materialsoptical_group_velocity_dispersion_f32` | `group_velocity_dispersion()` | `lambda, d2n_dlambda2` | real array, in the input shape |
| `rm_materialsoptical_herzberger`, `rm_materialsoptical_herzberger_f32` | `herzberger()` | `lambda, c` | real array, in the input shape |
| `rm_materialsoptical_herzberger_derivatives`, `rm_materialsoptical_herzberger_derivatives_f32` | `herzberger_derivatives()` | `lambda, c` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_interpolate_nk`, `rm_materialsoptical_interpolate_nk_f32` | `interpolate_nk()` | `lambda, table` | complex array, in the input shape |
| `rm_materialsoptical_kk_eps1`, `rm_materialsoptical_kk_eps1_f32` | `kk_eps1()` | `energy, eps_inf, table` | real array, in the input shape |
| `rm_materialsoptical_lorentz`, `rm_materialsoptical_lorentz_f32` | `lorentz()` | `omega, eps_inf, oscillators` | complex array, in the input shape |
| `rm_materialsoptical_material`, `rm_materialsoptical_material_f32` | `material()` | `index` | material struct, or [] when the record is absent |
| `rm_materialsoptical_nk_from_permittivity`, `rm_materialsoptical_nk_from_permittivity_f32` | `nk_from_permittivity()` | `epsilon` | complex array, in the input shape |
| `rm_materialsoptical_parse_formula`, `rm_materialsoptical_parse_formula_f32` | `parse_formula()` | `text` | struct: formula, range_um, coefficients, count, references |
| `rm_materialsoptical_parse_tabulated`, `rm_materialsoptical_parse_tabulated_f32` | `parse_tabulated()` | `text, optional capacity` | real column of the written rows |
| `rm_materialsoptical_permittivity_from_nk`, `rm_materialsoptical_permittivity_from_nk_f32` | `permittivity_from_nk()` | `n, k` | complex array, in the input shape |
| `rm_materialsoptical_photon_energy_ev`, `rm_materialsoptical_photon_energy_ev_f32` | `photon_energy_ev()` | `lambda_um` | real array, in the input shape |
| `rm_materialsoptical_polynomial`, `rm_materialsoptical_polynomial_f32` | `polynomial()` | `lambda, a, terms` | real array, in the input shape |
| `rm_materialsoptical_polynomial_derivatives`, `rm_materialsoptical_polynomial_derivatives_f32` | `polynomial_derivatives()` | `lambda, a, terms` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_refractive_index`, `rm_materialsoptical_refractive_index_f32` | `refractive_index()` | `material, lambda_um` | real array, in the input shape |
| `rm_materialsoptical_retro`, `rm_materialsoptical_retro_f32` | `retro()` | `lambda, c` | real array, in the input shape |
| `rm_materialsoptical_retro_derivatives`, `rm_materialsoptical_retro_derivatives_f32` | `retro_derivatives()` | `lambda, c` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_sellmeier`, `rm_materialsoptical_sellmeier_f32` | `sellmeier()` | `lambda, a, terms` | real array, in the input shape |
| `rm_materialsoptical_sellmeier2`, `rm_materialsoptical_sellmeier2_f32` | `sellmeier2()` | `lambda, a, terms` | real array, in the input shape |
| `rm_materialsoptical_sellmeier_derivatives`, `rm_materialsoptical_sellmeier_derivatives_f32` | `sellmeier_derivatives()` | `lambda, a, terms` | real array with a last dimension of 3, in the input shape |
| `rm_materialsoptical_tauc_lorentz`, `rm_materialsoptical_tauc_lorentz_f32` | `tauc_lorentz()` | `energy, eps_inf, a, e0, c, eg` | complex array, in the input shape |
| `rm_materialsoptical_version` | `version()` | `none` | character vector |
| `rm_materialsoptical_wavelength_from_frequency_um`, `rm_materialsoptical_wavelength_from_frequency_um_f32` | `wavelength_from_frequency_um()` | `frequency_thz` | real array, in the input shape |
| `rm_materialsoptical_wavelength_from_wavenumber_um`, `rm_materialsoptical_wavelength_from_wavenumber_um_f32` | `wavelength_from_wavenumber_um()` | `wavenumber_per_cm` | real array, in the input shape |
| `rm_materialsoptical_wavelength_um`, `rm_materialsoptical_wavelength_um_f32` | `wavelength_um()` | `energy_ev` | real array, in the input shape |
| `rm_materialsoptical_wavenumber_per_cm`, `rm_materialsoptical_wavenumber_per_cm_f32` | `wavenumber_per_cm()` | `lambda_um` | real array, in the input shape |

Record/parser wrappers use double exports. `parse_formula` returns 17 zero-padded double coefficients, `count`, `formula`, `range_um`, `references`. `material(index)` takes a zero-based index; `material` and `find` return `[]` if absent, otherwise `name`, `formula`, `coefficients`, `range_um`, `references`. Pass these records to `refractive_index`. `parse_tabulated` returns a double column of flattened triples (`numel(out)/3` rows); capacity defaults to the input's UTF-8 byte count. The C helpers `rm_materialsoptical_error_kind` and `rm_materialsoptical_error_kind_name` decode errors without separate MATLAB wrappers.

Use `value = ricemath.materialsoptical.photon_energy_ev(1)` for one output, or `[value, err] = ricemath.materialsoptical.photon_energy_ev(-1)` for two. One output throws `ricemath:materialsoptical:<kind_name>`, such as `invalid_input` or `no_value`. Two outputs return `value = []` on native failure and `err = []` on success. Errors contain `status`, `kind_name`, `field`, `reason`, `message` and only present detail fields: `expected`, `found`, `index`, `expected_value`, `found_value`; integer details retain uint64. Messages and statuses follow the C API. Wrapper argument checks can still throw with two outputs; broadcast failures return no partial results.

## Bits

The gateway preserves Rust result bits at matching precision, including signed zero. `matlab/tests/test_replay.m` compares every native `R` fixture-result row's bits, statuses and detail fields against the Rust `fixture_results` example. Record operations use double; single results need not equal double. These checks cover fixture inputs and tested shapes.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. It checks generation with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab`, and lints the C gateway with GCC warnings/analyzer, clang-tidy and cppcheck. It builds the MEX and runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`, including shape, error, precision and fixture replay tests.

`test_docs.m` checks API coverage, script text and output, including a changed-output diagnostic naming the line. `test_pkg.m` builds, installs and loads the tarball with temporary prefixes and a package list, checks wrapper/MEX paths, then uninstalls and restores state with `onCleanup`. The new tests run in under one minute and write no package state into the checkout.

Full replay needs `RICEMATH_MATERIALS_OPTICAL_RESULTS` pointing to the gate's generated native results. MATLAB lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The example and builder need none.

## Example

[example.m](../matlab/examples/example.m) uses test coefficients, four modules and a two-output failure. Numbers use `%.12g`; `test_docs.m` runs it with `evalc` and compares every line.

```matlab
% Example calls with test coefficients, not a material fit.
% Copyright (c) 2026 Kevin J. Rice
n = ricemath.materialsoptical.sellmeier(2, 0, [1.25 1]);
fprintf('Sellmeier n=%.12g\n', n);
epsilon = ricemath.materialsoptical.drude(1, 1, 2, 1);
fprintf('Drude eps=%.12g + i %.12g\n', real(epsilon), imag(epsilon));
ng = ricemath.materialsoptical.group_index(1, 1.5, -0.2);
fprintf('Group index=%.12g\n', ng);
energy = ricemath.materialsoptical.photon_energy_ev(single(2));
fprintf('Photon energy single=%.12g eV\n', energy);
[r, err] = ricemath.materialsoptical.photon_energy_ev(-1);
fprintf('Failure status=%.12g field=%s: %s\n', err.status, err.field, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
Sellmeier n=1.63299316186
Drude eps=-1 + i 2
Group index=1.7
Photon energy single=0.619920969009 eV
Failure status=257 field=lambda_um: invalid input lambda_um: must be finite and greater than 0
```
