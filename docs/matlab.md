# MATLAB and Octave functions

## Status

Version 0.1.0 is not published. The functions in `ricemath.materialsoptical`
call the Rust core through the C library and one MEX gateway. No formulas are
recomputed in MATLAB or Octave. The package has no MATLAB toolbox dependency.
The Octave tarball contains a prebuilt MEX file and is specific to its platform
and Octave ABI; build it with the Octave installation that will load it.

## Build with Octave

Run from the repository root with Rust, Python 3 (standard library only), Octave
8 or later, a C99 compiler and `mkoctfile` installed. These are the gate's Linux
build commands, with two cargo jobs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-materials-optical-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_materialsoptical_mex
```

In Octave, from the repository root, use the checkout directly:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
ricemath.materialsoptical.photon_energy_ev(1)
```

Or build and install the binary package. The builder stages all files and the
archive under `out_dir`, which must be outside the checkout (symlinks are resolved).
It copies the source support files, generated namespace, MEX binary, DESCRIPTION,
both licence files and COPYING, and writes INDEX from the generator's `--list`.
The DESCRIPTION version must equal Cargo.toml. Staging is removed on return.

```matlab
addpath(fullfile(root, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', ...
                    ['ricemath_materialsoptical_mex.' mexext()]));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
clear ricemath_materialsoptical_mex;
pkg('load', 'ricemath-materialsoptical');
ricemath.materialsoptical.photon_energy_ev(1)
```

The archive is `ricemath-materialsoptical-0.1.0.tar.gz`. Use
`pkg('unload', 'ricemath-materialsoptical')` and
`pkg('uninstall', '-local', 'ricemath-materialsoptical')` to remove the installation.
The package test uses a temporary prefix, architecture prefix and package list;
it unloads, uninstalls, restores process state and removes its temporary folders
with `onCleanup`. No package state is written in the checkout.

## Build with MATLAB

First build the C static library as above. On Linux, from MATLAB in the repository
root, build against MATLAB's own headers and separate-complex API:

```matlab
mex('-R2017b', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_materials_optical_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_materialsoptical_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Other platforms need their native static-library name and linker options.
An Octave MEX binary cannot be reused in MATLAB. The gate has no MATLAB licence
and does not run this command. MATLAB compilation and `checkcode` are owner
validation steps (D54); the automated checks below run in Octave.

## API

Every call in the table has the prefix `ricemath.materialsoptical.`. The argument
column is the argument order inside the parentheses. C names have the prefix
`rm_materialsoptical_`; the table spells out both exports for each numeric call.
The helpers `rm_materialsoptical_error_kind` and
`rm_materialsoptical_error_kind_name` support gateway error decoding and have
no separate MATLAB wrappers. `version()` calls `rm_materialsoptical_version`.

Numeric inputs are full `double` or `single` arrays. A `single` numeric argument
selects the `_f32` export and a `single` numeric result; otherwise calculations
use `double`. Scalars broadcast to the common size of the nonscalar arguments.
Nonscalar numeric arguments must have equal sizes; there is no implicit expansion
between two different nonscalar shapes. Complex outputs are native complex arrays.
A derivative result appends a dimension of size 3, ordered `[n, dn, d2n]`.

Slices are **flat real vectors** in row order, not matrices. For two rows
`[b1, c1]`, `[b2, c2]`, pass `[b1 c1 b2 c2]`. The vector length must be a multiple
of the stated row width. Empty slices are allowed; the model may reject them.
Fixed vectors require exactly the stated number of coefficients. The `c` of
`evaluate` is a variable-length coefficient vector. Text inputs are character
vectors encoded as UTF-8, and record text outputs are decoded character vectors.

Term rows have width 2: `[b, c]` for Sellmeier and gas, and `[c, p]` for
Cauchy and polynomial. Lorentz rows are `[strength, resonance, damping]`;
Drude-Lorentz rows are `[f, resonance, damping]`; Brendel-Bormann rows have
width 4, `[f, resonance, damping, sigma]`. `interpolate_nk` uses width-3
`[lambda, n, k]` rows; `kk_eps1` uses width-2 `[energy, eps2]` rows.
The fixed `c` vectors have length 6 for Herzberger and exotic, 4 for retro,
and 17 for formula4, including their derivative variants.

Wavelengths use the coefficients' unit (um for built-in records). Photon energy
uses eV, frequency conversions THz, and wavenumber conversions inverse cm.
Oscillator frequencies share one unit per call. GVD is ps^2/km and dispersion
is ps/(nm km), for wavelengths in um. See [the C API](c-api.md) and Rust module
docs for model input rules and coefficient meanings.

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

`parse_formula` returns double coefficients (17 zero-padded entries), `count`,
`formula`, `range_um` and `references`. `material(index)` uses a zero-based index;
`material` and `find` return `[]` for an absent record. Present records have `name`,
`formula`, `coefficients`, `range_um`, `references`, with double coefficients.
These records can be passed to `refractive_index`. The record/parser entry points
use the double C exports. `parse_tabulated(text, capacity)` returns a double column
of flattened `[lambda, n, k]` triples; the number of rows is `numel(out)/3`.
Its capacity defaults to the UTF-8 byte count of the input. All record text and
arrays are copied into MATLAB/Octave-owned values.

Each wrapper supports two output forms:

```matlab
value = ricemath.materialsoptical.photon_energy_ev(1);
[value, err] = ricemath.materialsoptical.photon_energy_ev(-1);
```

With one output, a native failure throws an identifier
`ricemath:materialsoptical:<kind_name>` such as
`ricemath:materialsoptical:invalid_input` or `ricemath:materialsoptical:no_value`.
With two outputs, a native failure returns `value = []` and an error struct;
success returns `err = []`. The error has `status`, `kind_name`, `field`, `reason`,
`message` and only the set optional detail fields: `expected`, `found`, `index`,
`expected_value`, `found_value`. Integer detail values retain their uint64 type.
Messages use the Rust display words; status encoding follows the C API.
Wrapper argument checks (for example a non-character text input) can still throw
in the two-output form. An invalid argument in a broadcast call fails the whole
call; no partial result is returned.

## Bits

The MEX gateway copies data without recomputing the optical formulas. At matching
precision the results retain the Rust core's bits, including signed zero.
`matlab/tests/test_replay.m` replays every native `R` fixture-result row and compares
result bits, statuses and detail field names. The gate writes those native results
using the Rust `fixture_results` example. Record parsers and lookups use double;
the replay does not claim that single results equal double results. Checks cover
the fixture inputs and the input shapes exercised by the tests.

## Lint and tests

Run the full gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate checks the generated files with `python3 -I tools/matlab/gen_mex.py --check`,
then runs `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci matlab`.
It lints the C gateway with GCC warnings and analyzer, clang-tidy and cppcheck,
builds the MEX gateway and runs every `matlab/tests/test_*.m` via
`matlab/tests/run_tests.m`. The existing tests check shapes, errors, precision,
and native fixture replay. `test_docs.m` checks every API name, script text and
output line, and proves that a changed output line produces a diagnostic naming
that line. `test_pkg.m` installs and loads the temporary tarball and verifies that
both a wrapper and the MEX resolve inside the temporary prefix.

A focused run after building the MEX is:

```sh
octave --no-gui --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); [p,n]=test('test_docs'); assert(p==n); [p,n]=test('test_pkg'); assert(p==n)"
```

For the full replay, use the gate's `RICEMATH_MATERIALS_OPTICAL_RESULTS` environment
variable pointing to its generated native results. The new tests run in under
one minute. MATLAB lint exceptions require either
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. No exceptions are needed by the example or builder.

## Example

The script [example.m](../matlab/examples/example.m) uses test coefficients,
four modules and a failed call in the two-output form. All numbers use `%.12g`.
`test_docs.m` executes the script with `evalc` and compares each output line.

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
