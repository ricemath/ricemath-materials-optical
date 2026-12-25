# ricemath-materials-optical, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates how light moves through glass, crystal, gas and metal. You give it a wavelength, which is the colour of the light, and the data of a material. It gives back the refractive index, a number that tells how much the material slows down and bends light. It also gives the absorption of the material. The functions are in the MATLAB package `ricemath.materialsoptical`. They call the Rust core. They need no MATLAB toolbox.

## Install

This package is in this repository. It is in no package registry. Build it from a checkout of the repository. You need Rust, a C99 compiler and Octave 8.0.0 or newer, or MATLAB. The Linux commands below work today. Other platforms need the library names and linker options of that platform. A MEX file is a compiled function that MATLAB or Octave can call. Octave MEX files cannot be used in MATLAB.

### Build with Octave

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
addpath('matlab/src', 'matlab/generated', 'target/matlab');
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_materialsoptical_mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
clear ricemath_materialsoptical_mex;
pkg('load', 'ricemath-materialsoptical');
ricemath.materialsoptical.photon_energy_ev(1)
```

`build_pkg` stages source support files, the generated namespace, MEX, DESCRIPTION, both licences, COPYING and an INDEX from `--list` under `out_dir`, outside the checkout (symlinks resolved). It checks the Cargo version, removes staging and returns `ricemath-materialsoptical-0.1.1.tar.gz`. Remove an installation with `pkg('unload', 'ricemath-materialsoptical')` then `pkg('uninstall', '-local', 'ricemath-materialsoptical')`.

### Build with MATLAB

Build the C static library as above, then run this Linux command in MATLAB from the repository root:

```matlab
mex('-R2017b', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_materials_optical_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_materialsoptical_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Other platforms need native library names and linker options. Build against MATLAB's headers and separate-complex API; Octave binaries cannot be reused. The gate has no MATLAB licence: MATLAB compilation and `checkcode` are owner validation steps (D54).


After the build, the import line is `addpath('matlab/src', 'matlab/generated', 'target/matlab');` for a checkout, or `pkg('load', 'ricemath-materialsoptical');` for the Octave package. Then call every function with the prefix `ricemath.materialsoptical.`.

## Quick start

This complete program gets four results and then shows one error. It is the file `matlab/examples/example.m`. Numbers use `%.12g`; `test_docs.m` runs it with `evalc` and compares every line.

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

To catch an error with one output, use `try` and `catch`:

```matlab
try
    ricemath.materialsoptical.photon_energy_ev(-1);
catch err
    disp(err.identifier);
end
```

The identifier is `ricemath:materialsoptical:invalid_input`.

## Functions

All calls have the prefix `ricemath.materialsoptical.`. Click a name to go to its section.

- [`abbe_number()`](#abbe_number)
- [`absorption_coefficient()`](#absorption_coefficient)
- [`brendel_bormann()`](#brendel_bormann)
- [`cauchy()`](#cauchy)
- [`cauchy_derivatives()`](#cauchy_derivatives)
- [`conrady()`](#conrady)
- [`conrady_derivatives()`](#conrady_derivatives)
- [`dispersion_parameter()`](#dispersion_parameter)
- [`drude()`](#drude)
- [`drude_lorentz()`](#drude_lorentz)
- [`evaluate()`](#evaluate)
- [`exotic()`](#exotic)
- [`exotic_derivatives()`](#exotic_derivatives)
- [`extinction_coefficient()`](#extinction_coefficient)
- [`find()`](#find)
- [`formula4()`](#formula4)
- [`formula4_derivatives()`](#formula4_derivatives)
- [`frequency_thz()`](#frequency_thz)
- [`gas()`](#gas)
- [`gas_derivatives()`](#gas_derivatives)
- [`group_index()`](#group_index)
- [`group_velocity_dispersion()`](#group_velocity_dispersion)
- [`herzberger()`](#herzberger)
- [`herzberger_derivatives()`](#herzberger_derivatives)
- [`interpolate_nk()`](#interpolate_nk)
- [`kk_eps1()`](#kk_eps1)
- [`lorentz()`](#lorentz)
- [`material()`](#material)
- [`nk_from_permittivity()`](#nk_from_permittivity)
- [`parse_formula()`](#parse_formula)
- [`parse_tabulated()`](#parse_tabulated)
- [`permittivity_from_nk()`](#permittivity_from_nk)
- [`photon_energy_ev()`](#photon_energy_ev)
- [`polynomial()`](#polynomial)
- [`polynomial_derivatives()`](#polynomial_derivatives)
- [`refractive_index()`](#refractive_index)
- [`retro()`](#retro)
- [`retro_derivatives()`](#retro_derivatives)
- [`sellmeier()`](#sellmeier)
- [`sellmeier2()`](#sellmeier2)
- [`sellmeier_derivatives()`](#sellmeier_derivatives)
- [`tauc_lorentz()`](#tauc_lorentz)
- [`version()`](#version)
- [`wavelength_from_frequency_um()`](#wavelength_from_frequency_um)
- [`wavelength_from_wavenumber_um()`](#wavelength_from_wavenumber_um)
- [`wavelength_um()`](#wavelength_um)
- [`wavenumber_per_cm()`](#wavenumber_per_cm)

### `abbe_number`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `[result, err] = ricemath.materialsoptical.abbe_number(n_d, n_f, n_c)` or `result = ricemath.materialsoptical.abbe_number(n_d, n_f, n_c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_d` | real array | - | the index at the yellow d line. | Finite and greater than 0. |
| `n_f` | real array | - | the index at the blue F line. | Finite and greater than 0. |
| `n_c` | real array | - | the index at the red C line. | Finite and greater than 0. |

- **Result:** The Abbe number, no unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; `n_f` equals `n_c`; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.abbe_number(1.52, 1.53, 1.51);
fprintf('%.12g\n', result);
```

```text
26
```

- **Method:** It divides `n_d - 1` by `n_f - n_c`.

### `absorption_coefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `[result, err] = ricemath.materialsoptical.absorption_coefficient(k, lambda)` or `result = ricemath.materialsoptical.absorption_coefficient(k, lambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | real array | none | the extinction coefficient, no unit. | Finite, not negative. |
| `lambda` | real array | - | the wavelength, in any unit of length. | Finite and greater than 0. |

- **Result:** The absorption per unit of length of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.absorption_coefficient(0.1, 0.5);
fprintf('%.12g\n', result);
```

```text
2.51327412287
```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.

### `brendel_bormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `[result, err] = ricemath.materialsoptical.brendel_bormann(omega, omega_p, f0, gamma0, oscillators)` or `result = ricemath.materialsoptical.brendel_bormann(omega, omega_p, f0, gamma0, oscillators)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega` | real array | - | the frequency. | Finite and greater than 0. |
| `omega_p` | real array | - | the plasma frequency. | Finite, not negative. |
| `f0` | real array | - | the strength of the free-electron term. | Finite, not negative. |
| `gamma0` | real array | - | the damping of that term. | Finite, not negative. |
| `oscillators` | real vector, flat | - | rows of `[strength, resonance frequency, damping, width]`. | The strength is finite. The resonance and the damping are not negative. The width is above 0. |

- **Result:** The complex relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or a part of the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.brendel_bormann(1.5, 9.0, 0.5, 0.05, [0.3 1.0 0.1 0.2]);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
-38.8252606996 5.82486826118
```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `[result, err] = ricemath.materialsoptical.cauchy(lambda, a, terms)` or `result = ricemath.materialsoptical.cauchy(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | the constant term. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.cauchy(0.6, 1.5, [0.004 2.0]);
fprintf('%.12g\n', result);
```

```text
1.50144
```

- **Method:** It adds each coefficient times the wavelength to its power.

### `cauchy_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Cauchy formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.cauchy_derivatives(lambda, a, terms)` or `result = ricemath.materialsoptical.cauchy_derivatives(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | the constant term. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.cauchy_derivatives(0.6, 1.5, [0.004 2.0]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.50144 0.0048 0.008
```

- **Method:** It differentiates the cauchy formula.

### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `[result, err] = ricemath.materialsoptical.conrady(lambda)` or `result = ricemath.materialsoptical.conrady(lambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.conrady(0.6, 1.5, 0.004, 0.0002);
fprintf('%.12g\n', result);
```

```text
1.5078620319
```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

### `conrady_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Conrady formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.conrady_derivatives(lambda)` or `result = ricemath.materialsoptical.conrady_derivatives(lambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.conrady_derivatives(0.6, 1.5, 0.004, 0.0002);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.5078620319 -0.0180840749546 0.0893342658631
```

- **Method:** It differentiates the conrady formula.

### `dispersion_parameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `[result, err] = ricemath.materialsoptical.dispersion_parameter(lambda, d2n_dlambda2)` or `result = ricemath.materialsoptical.dispersion_parameter(lambda, d2n_dlambda2)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | - | the wavelength. | Finite and greater than 0. |
| `d2n_dlambda2` | real array | - | the second rate of change of `n` with the wavelength. | Finite. |

- **Result:** The dispersion parameter. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.dispersion_parameter(1.55, 0.001);
fprintf('%.12g\n', result);
```

```text
-5.17024347557
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `[result, err] = ricemath.materialsoptical.drude(omega, eps_inf, omega_p, gamma)` or `result = ricemath.materialsoptical.drude(omega, eps_inf, omega_p, gamma)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega` | real array | - | the frequency. | Finite and greater than 0. |
| `eps_inf` | real array | - | the permittivity at very high frequency. | Any finite number. |
| `omega_p` | real array | - | the plasma frequency. | Finite, not negative. |
| `gamma` | real array | - | the damping. | Finite, not negative. All frequencies use the same unit. |

- **Result:** The complex relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or a result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.drude(1.0, 1.0, 2.0, 1.0);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
-1 2
```

- **Method:** It subtracts the free-electron term from the high-frequency value.

### `drude_lorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `[result, err] = ricemath.materialsoptical.drude_lorentz(omega, omega_p, f0, gamma0, oscillators)` or `result = ricemath.materialsoptical.drude_lorentz(omega, omega_p, f0, gamma0, oscillators)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega` | real array | - | the frequency. | Finite and greater than 0. |
| `omega_p` | real array | - | the plasma frequency. | Finite, not negative. |
| `f0` | real array | - | the strength of the free-electron term. | Finite, not negative. |
| `gamma0` | real array | - | the damping of that term. | Finite, not negative. |
| `oscillators` | real vector, flat | - | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** The complex relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.drude_lorentz(1.5, 9.0, 0.8, 0.05, [0.3 2.0 0.1]);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
-13.9835946733 2.14045801801
```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `[result, err] = ricemath.materialsoptical.evaluate(formula, coefficients, lambda)` or `result = ricemath.materialsoptical.evaluate(formula, coefficients, lambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `formula` | real scalar | - | the formula number, from 1 to 9. | none stated |
| `coefficients` | real vector, flat | - | the list `C1`, `C2` and so on. | At most 17 numbers. Missing numbers count as 0. |
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.evaluate(1, [0.0 1.25 1.0], 2.0);
fprintf('%.12g\n', result);
```

```text
1.63299316186
```

- **Method:** It sends the numbers to the function for that formula.

### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `[result, err] = ricemath.materialsoptical.exotic(lambda, c)` or `result = ricemath.materialsoptical.exotic(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 6 coefficients. | Each is finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.exotic(0.6, [1.5 0.01 0.02 0.001 0.1 0.3]);
fprintf('%.12g\n', result);
```

```text
1.23706137908
```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

### `exotic_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Exotic formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.exotic_derivatives(lambda, c)` or `result = ricemath.materialsoptical.exotic_derivatives(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 6 coefficients. | Each is finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.exotic_derivatives(0.6, [1.5 0.01 0.02 0.001 0.1 0.3]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.23706137908 -0.0418899744467 0.22323996981
```

- **Method:** It differentiates the exotic formula.

### `extinction_coefficient`

- **In plain words:** Tells you the extinction coefficient `k` of a material from its absorption coefficient. Use it to turn a measured absorption into `k`.

- **Call:** `[result, err] = ricemath.materialsoptical.extinction_coefficient(alpha, lambda)` or `result = ricemath.materialsoptical.extinction_coefficient(alpha, lambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | real array | 1/cm | the absorption coefficient, in 1/cm. | Finite and not negative. |
| `lambda` | real array | um | the wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** The extinction coefficient `k`, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A value is not finite, `alpha` is negative, or the wavelength is not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.extinction_coefficient(1000.0, 0.5);
fprintf('%.12g\n', result);
```

```text
39.788735773
```

- **Method:** It multiplies `alpha` by the wavelength and divides by 4 pi.

### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `result = ricemath.materialsoptical.find(name)`.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | real array | - | the exact name of the record. | Capital letters and spaces count. |

- **Result:** The record, or nothing when the name is not in the table. MATLAB returns a struct with the fields `name`, `formula`, `coefficients`, `range_um` and `references`, or `[]` when the record is absent.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>`. Cause: It never fails. It gives nothing for an unknown name. Correct the input that the error field names.
- **Example:**

```matlab
m = ricemath.materialsoptical.find('fused_silica');
fprintf('%s\n', m.name);
```

```text
fused_silica
```

- **Method:** It compares the name with the name of each record.

### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `[result, err] = ricemath.materialsoptical.formula4(lambda, c)` or `result = ricemath.materialsoptical.formula4(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 17 coefficients. | Each is finite. The 4th and the 8th are also not negative. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.formula4(0.6, [1.5 0.5 2.0 0.1 1.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0]);
fprintf('%.12g\n', result);
```

```text
1.48064435038
```

- **Method:** It adds two rational terms and a power series, and takes the square root.

### `formula4_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Formula4 formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.formula4_derivatives(lambda, c)` or `result = ricemath.materialsoptical.formula4_derivatives(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 17 coefficients. | Each is finite. The 4th and the 8th are also not negative. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.formula4_derivatives(0.6, [1.5 0.5 2.0 0.1 1.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.48064435038 -0.299725577 2.20648181179
```

- **Method:** It differentiates the formula4 formula.

### `frequency_thz`

- **In plain words:** Tells you the frequency of light, in terahertz (THz), from its wavelength. Use it to compare optical and terahertz work.

- **Call:** `[result, err] = ricemath.materialsoptical.frequency_thz(lambda_um)` or `result = ricemath.materialsoptical.frequency_thz(lambda_um)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_um` | real array | um | the wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** The frequency, in THz. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The wavelength is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.frequency_thz(1.55);
fprintf('%.12g\n', result);
```

```text
193.414489032
```

- **Method:** It divides the speed of light by the wavelength.

### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `[result, err] = ricemath.materialsoptical.gas(lambda, a, terms)` or `result = ricemath.materialsoptical.gas(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | a constant offset. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[strength, resonance]` pairs. | Both are finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.gas(0.6, 0.0, [0.0005 0.1]);
fprintf('%.12g\n', result);
```

```text
0.999813278008
```

- **Method:** It adds one resonance term for each pair to the constant.

### `gas_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Gas formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.gas_derivatives(lambda, a, terms)` or `result = ricemath.materialsoptical.gas_derivatives(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | a constant offset. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[strength, resonance]` pairs. | Both are finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.gas_derivatives(0.6, 0.0, [0.0005 0.1]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
0.999813278008 -0.000645650040461 -0.00123682614943
```

- **Method:** It differentiates the gas formula.

### `group_index`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `[result, err] = ricemath.materialsoptical.group_index(lambda, n, dn_dlambda)` or `result = ricemath.materialsoptical.group_index(lambda, n, dn_dlambda)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | - | the wavelength. | Finite and greater than 0. |
| `n` | real array | - | the refractive index. | Finite and greater than 0. |
| `dn_dlambda` | real array | - | the rate of change of `n` with the wavelength. | Finite. It uses the inverse of the wavelength unit. |

- **Result:** The group index, no unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.group_index(1.0, 1.5, -0.2);
fprintf('%.12g\n', result);
```

```text
1.7
```

- **Method:** It subtracts the wavelength times the rate of change from the index.

### `group_velocity_dispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `[result, err] = ricemath.materialsoptical.group_velocity_dispersion(lambda, d2n_dlambda2)` or `result = ricemath.materialsoptical.group_velocity_dispersion(lambda, d2n_dlambda2)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | - | the wavelength. | Finite and greater than 0. |
| `d2n_dlambda2` | real array | - | the second rate of change of `n` with the wavelength. | Finite. |

- **Result:** The group velocity dispersion. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.group_velocity_dispersion(1.55, 0.001);
fprintf('%.12g\n', result);
```

```text
6.59437773187
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `[result, err] = ricemath.materialsoptical.herzberger(lambda, c)` or `result = ricemath.materialsoptical.herzberger(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 6 coefficients. | Each is finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.herzberger(0.6, [1.5 0.01 0.001 0.0 0.0 0.0]);
fprintf('%.12g\n', result);
```

```text
1.53919291624
```

- **Method:** It adds two rational terms and three power terms.

### `herzberger_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Herzberger formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.herzberger_derivatives(lambda, c)` or `result = ricemath.materialsoptical.herzberger_derivatives(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 6 coefficients. | Each is finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.herzberger_derivatives(0.6, [1.5 0.01 0.001 0.0 0.0 0.0]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.53919291624 -0.174453074309 1.20740154292
```

- **Method:** It differentiates the herzberger formula.

### `interpolate_nk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `[result, err] = ricemath.materialsoptical.interpolate_nk(lambda, table)` or `result = ricemath.materialsoptical.interpolate_nk(lambda, table)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `table` | real vector, flat | - | rows of `[wavelength, n, k]`. | The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table. |

- **Result:** A complex number: `n` (the real part) and `k` (the imaginary part). MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.interpolate_nk(1.0, [0.5 1.5 0.0 1.5 1.7 0.1]);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
1.6 0.05
```

- **Method:** It draws a straight line between the two rows that surround the wavelength.

### `kk_eps1`

- **In plain words:** Gives the real part of the relative permittivity from a table of the imaginary part. Use it when you measured the absorption and need the bending.

- **Call:** `[result, err] = ricemath.materialsoptical.kk_eps1(energy, eps_inf, table)` or `result = ricemath.materialsoptical.kk_eps1(energy, eps_inf, table)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | real array | eV | the photon energy, in eV. | Finite and greater than 0. |
| `eps_inf` | real array | none | the permittivity at high energy, no unit. | Finite. |
| `table` | real vector, flat | - | rows of `[energy, eps2]`, as a flat vector. | The energy rises from row to row. |

- **Result:** The real part of the relative permittivity, no unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The table has too few rows, the energies do not rise, or an input is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.kk_eps1(1.5, 1.0, [1.0 0.5 2.0 0.8 3.0 0.4]);
fprintf('%.12g\n', result);
```

```text
1.43525247303
```

- **Method:** It applies the Kramers-Kronig relation to the table.

### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `[result, err] = ricemath.materialsoptical.lorentz(omega, eps_inf, oscillators)` or `result = ricemath.materialsoptical.lorentz(omega, eps_inf, oscillators)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega` | real array | - | the frequency. | Finite and greater than 0. |
| `eps_inf` | real array | - | the permittivity at very high frequency. | Any finite number. |
| `oscillators` | real vector, flat | - | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** The complex relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.lorentz(1.5, 1.0, [0.5 2.0 0.1]);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
1.28363047002 0.0243111831442
```

- **Method:** It adds one resonance term for each row to the high-frequency value.

### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `result = ricemath.materialsoptical.material(index)`.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | real array | - | the place in the list, from 0 to 12. | none stated |

- **Result:** The record, or nothing when the place does not exist. MATLAB returns a struct with the fields `name`, `formula`, `coefficients`, `range_um` and `references`, or `[]` when the record is absent. The index starts at zero.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>`. Cause: It never fails. It gives nothing for an index of 13 or more. Correct the input that the error field names.
- **Example:**

```matlab
m = ricemath.materialsoptical.material(0);
fprintf('%s\n', m.name);
```

```text
fused_silica
```

- **Method:** It reads one place in the table of records.

### `nk_from_permittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `[result, err] = ricemath.materialsoptical.nk_from_permittivity(eps)` or `result = ricemath.materialsoptical.nk_from_permittivity(eps)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eps` | real array | - | the complex relative permittivity. | The real part is finite. The imaginary part is finite and not negative. |

- **Result:** A complex number: `n` (real part) and `k` (imaginary part). MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A part of the input breaks its rule; or a part of the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.nk_from_permittivity((-1+2i));
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
0.786151377757 1.27201964951
```

- **Method:** It takes the complex square root of the permittivity.

### `parse_formula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `result = ricemath.materialsoptical.parse_formula(text)`.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | character vector | - | the file text. | It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers. |

- **Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference. MATLAB returns a struct with the fields `formula`, `range_um`, `coefficients` (17 numbers, filled with zeros), `count` and `references`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>`. Cause: The text is not in the expected form; a field is missing; or a number is not finite. Correct the input that the error field names.
- **Example:**

```matlab
text = sprintf('DATA:\n  - type: formula 1\n    wavelength_range: 0.3 2.5\n    coefficients: 0 1.25 1\n');
entry = ricemath.materialsoptical.parse_formula(text);
fprintf('%d %.12g %d\n', entry.formula, entry.range_um(1), entry.count);
```

```text
1 0.3 3
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

### `parse_tabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `result = ricemath.materialsoptical.parse_tabulated(text, out)`.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | character vector | - | the file text with rows of three numbers. | none stated |
| `out` | real array | - | a space for the rows that you give. | It must be large enough. |

- **Result:** The number of rows that it wrote into `out`. MATLAB returns a real column that holds the rows as flat triples `[lambda n k]`. `numel(table)/3` is the number of rows. The optional second input `capacity` sets the room for rows; it defaults to the UTF-8 byte count of the text.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>`. Cause: The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small. Correct the input that the error field names.
- **Example:**

```matlab
text = sprintf('DATA:\n  - type: tabulated nk\n    data: |\n        0.5 1.5 0.0\n        1.5 1.7 0.1\n');
table = ricemath.materialsoptical.parse_tabulated(text);
fprintf('%d\n', numel(table) / 3);
```

```text
2
```

- **Method:** It reads the rows in order and writes them into the space that you give.

### `permittivity_from_nk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `[result, err] = ricemath.materialsoptical.permittivity_from_nk(n, k)` or `result = ricemath.materialsoptical.permittivity_from_nk(n, k)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real array | - | the refractive index. | Finite, not negative. |
| `k` | real array | none | the extinction coefficient, no unit. | Finite, not negative. |

- **Result:** The complex relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input breaks its rule; or a part of the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.permittivity_from_nk(1.5, 0.1);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
2.24 0.3
```

- **Method:** It squares the complex index `n + i k`.

### `photon_energy_ev`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `[result, err] = ricemath.materialsoptical.photon_energy_ev(lambda_um)` or `result = ricemath.materialsoptical.photon_energy_ev(lambda_um)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_um` | real array | um | the vacuum wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** The energy in eV. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The wavelength breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.photon_energy_ev(1.0);
fprintf('%.12g\n', result);
```

```text
1.23984198433
```

- **Method:** It divides a constant by the wavelength.

### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `[result, err] = ricemath.materialsoptical.polynomial(lambda, a, terms)` or `result = ricemath.materialsoptical.polynomial(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | a constant offset. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.polynomial(2.0, 1.0, [0.5 2.0]);
fprintf('%.12g\n', result);
```

```text
1.73205080757
```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

### `polynomial_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Polynomial formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.polynomial_derivatives(lambda, a, terms)` or `result = ricemath.materialsoptical.polynomial_derivatives(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | - | a constant offset. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[coefficient, power]` pairs. | Both are finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.polynomial_derivatives(2.0, 1.0, [0.5 2.0]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.73205080757 0.57735026919 0.0962250448649
```

- **Method:** It differentiates the polynomial formula.

### `refractive_index`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `result = ricemath.materialsoptical.refractive_index(material, lambda_um)`.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `material` | struct | - | a record from `find` or `material`. | none stated |
| `lambda_um` | real array | um | the wavelength, in micrometres (um). | Finite and inside the range of the record. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real array in the shape of `lambda_um`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>`. Cause: The wavelength is not finite or is outside the range of the record; or the formula of the record fails. Correct the input that the error field names.
- **Example:**

```matlab
m = ricemath.materialsoptical.material(0);
n = ricemath.materialsoptical.refractive_index(m, 0.55);
fprintf('%.12g\n', n);
```

```text
1.45991088647
```

- **Method:** It checks the range and then runs the formula of the record.

### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `[result, err] = ricemath.materialsoptical.retro(lambda, c)` or `result = ricemath.materialsoptical.retro(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 4 coefficients. | Each is finite. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.retro(0.6, [0.2 0.1 0.05 0.01]);
fprintf('%.12g\n', result);
```

```text
1.55241985218
```

- **Method:** It solves the Lorentz-Lorenz form for the index.

### `retro_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call, for the Retro formula. Use it when you need the index and its slope.

- **Call:** `[result, err] = ricemath.materialsoptical.retro_derivatives(lambda, c)` or `result = ricemath.materialsoptical.retro_derivatives(lambda, c)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `c` | real vector, flat | - | 4 coefficients. | Each is finite. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. A derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.retro_derivatives(0.6, [0.2 0.1 0.05 0.01]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.55241985218 -0.105305222303 0.842205369792
```

- **Method:** It differentiates the retro formula.

### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `[result, err] = ricemath.materialsoptical.sellmeier(lambda, a, terms)` or `result = ricemath.materialsoptical.sellmeier(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | none | a constant offset, no unit. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[b, c]` pairs. | `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative). |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.sellmeier(2.0, 0.0, [1.25 1.0]);
fprintf('%.12g\n', result);
```

```text
1.63299316186
```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.

### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `[result, err] = ricemath.materialsoptical.sellmeier2(lambda, a, terms)` or `result = ricemath.materialsoptical.sellmeier2(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | none | a constant offset, no unit. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[b, c]` pairs. | Both numbers are finite. A negative `c` is allowed. |

- **Result:** The refractive index, a number without a unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.sellmeier2(2.0, 0.0, [1.25 1.0]);
fprintf('%.12g\n', result);
```

```text
1.63299316186
```

- **Method:** It adds one term for each pair and takes the square root.

### `sellmeier_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `[result, err] = ricemath.materialsoptical.sellmeier_derivatives(lambda, a, terms)` or `result = ricemath.materialsoptical.sellmeier_derivatives(lambda, a, terms)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | real array | um | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
| `a` | real array | none | a constant offset, no unit. | Any finite number. |
| `terms` | real vector, flat | - | a list of `[b, c]` pairs. | `b` is finite. `c` is finite and not negative. |

- **Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.sellmeier_derivatives(2.0, 0.0, [1.25 1.0]);
fprintf('%.12g %.12g %.12g\n', result);
```

```text
1.63299316186 -0.17010345436 0.350838374617
```

- **Method:** It differentiates the Sellmeier sum term by term.

### `tauc_lorentz`

- **In plain words:** Gives the relative permittivity of an amorphous material from the Tauc-Lorentz model. Use it for thin films with a band gap.

- **Call:** `[result, err] = ricemath.materialsoptical.tauc_lorentz(energy, eps_inf, a, e0, c, eg)` or `result = ricemath.materialsoptical.tauc_lorentz(energy, eps_inf, a, e0, c, eg)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | real array | eV | the photon energy, in eV. | Finite and greater than 0. |
| `eps_inf` | real array | none | the permittivity at high energy, no unit. | Finite. |
| `a` | real array | eV | the strength, in eV. | Finite. |
| `e0` | real array | eV | the peak energy, in eV. | Finite. |
| `c` | real vector, flat | eV | the broadening, in eV. | Finite. |
| `eg` | real array | eV | the band gap, in eV. | Finite. |

- **Result:** A complex number: the real part and the imaginary part of the relative permittivity. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: An input is not finite, the energy is not above 0, or the model has no valid value. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.tauc_lorentz(2.0, 1.0, 50.0, 3.0, 1.0, 1.5);
fprintf('%.12g %.12g\n', real(result), imag(result));
```

```text
7.31503185754 0.646551724138
```

- **Method:** It adds the Tauc-Lorentz imaginary part and finds the real part with a Kramers-Kronig integral.

### `version`

- **In plain words:** Tells you the version of the library that the package uses. Use it to check which release you run.

- **Call:** `result = ricemath.materialsoptical.version()`.
- **Inputs:** none.
- **Result:** A character vector, for example `0.1.2`.
- **Errors:** This function does not fail.
- **Example:**

```matlab
fprintf('%s\n', ricemath.materialsoptical.version());
```

```text
0.1.2
```

- **Method:** It reads the version text of the compiled library.

### `wavelength_from_frequency_um`

- **In plain words:** Tells you the wavelength of light, in micrometres, from its frequency in THz. Use it to go back from a frequency to a wavelength.

- **Call:** `[result, err] = ricemath.materialsoptical.wavelength_from_frequency_um(frequency_thz)` or `result = ricemath.materialsoptical.wavelength_from_frequency_um(frequency_thz)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency_thz` | real array | THz | the frequency, in THz. | Finite and greater than 0. |

- **Result:** The wavelength, in micrometres (um). MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The frequency is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.wavelength_from_frequency_um(193.4);
fprintf('%.12g\n', result);
```

```text
1.55011612203
```

- **Method:** It divides the speed of light by the frequency.

### `wavelength_from_wavenumber_um`

- **In plain words:** Tells you the wavelength from a wavenumber. Use it to go back from an infrared spectrum to a wavelength.

- **Call:** `[result, err] = ricemath.materialsoptical.wavelength_from_wavenumber_um(wavenumber_per_cm)` or `result = ricemath.materialsoptical.wavelength_from_wavenumber_um(wavenumber_per_cm)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wavenumber_per_cm` | real array | 1/cm | the wavenumber, in 1/cm. | Finite and greater than 0. |

- **Result:** The wavelength, in micrometres (um). MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The wavenumber is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.wavelength_from_wavenumber_um(6451.6);
fprintf('%.12g\n', result);
```

```text
1.55000310001
```

- **Method:** It divides 10000 by the wavenumber in 1/cm.

### `wavelength_um`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `[result, err] = ricemath.materialsoptical.wavelength_um(energy_ev)` or `result = ricemath.materialsoptical.wavelength_um(energy_ev)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy_ev` | real array | eV | the photon energy, in eV. | Finite and greater than 0. |

- **Result:** The vacuum wavelength in um. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The energy breaks its rule; or the result is not finite. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.wavelength_um(2.0);
fprintf('%.12g\n', result);
```

```text
0.619920992166
```

- **Method:** It divides a constant by the energy.

### `wavenumber_per_cm`

- **In plain words:** Tells you the wavenumber, the number of waves in one centimetre, from a wavelength. Use it for infrared spectra.

- **Call:** `[result, err] = ricemath.materialsoptical.wavenumber_per_cm(lambda_um)` or `result = ricemath.materialsoptical.wavenumber_per_cm(lambda_um)`. Use `single` inputs to get single results.
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda_um` | real array | um | the wavelength, in micrometres (um). | Finite and greater than 0. |

- **Result:** The wavenumber, in 1/cm. MATLAB returns a real or complex `double` array in the shape of the input; with `single` inputs it returns `single`.
- **Errors:** The call throws `ricemath:materialsoptical:<kind_name>` (for example `invalid_input` or `no_value`). Cause: The wavelength is not finite or not above 0. Correct the input that the error field names. With two outputs, `err` holds the details and `result` is `[]`.
- **Example:**

```matlab
result = ricemath.materialsoptical.wavenumber_per_cm(1.55);
fprintf('%.12g\n', result);
```

```text
6451.61290323
```

- **Method:** It divides 10000 by the wavelength in um.

## Errors

- With one output, a failed call throws an error. The identifier is `ricemath:materialsoptical:<kind_name>`, for example `invalid_input` or `no_value`. Catch it with `try` and `catch`, and read `err.identifier`.
- With two outputs, `[value, err] = ...` gives `value = []` on failure, and `err = []` on success. `err` is a struct with `status`, `kind_name`, `field`, `reason` and `message`. It has `expected`, `found`, `index`, `expected_value` and `found_value` only when they apply.
- Wrong argument types or sizes can still throw an error with two outputs. If sizes do not match, the call returns no partial results.

## Number types

- Inputs are `double` or `single` arrays. A `single` input makes the call use single precision and return `single` results. Other calls use `double`.
- A scalar broadcasts. Other arrays must have the same size.
- Complex results are native complex arrays. Derivative functions add a last dimension of size 3: `[n, dn, d2n]`.
- Slices (`terms`, `oscillators`, `table`, `c`) are flat real vectors in row order: pass `[b1 c1 b2 c2]`, not a matrix.
- Text is a character vector. The library reads and writes it as UTF-8.

## What differs between MATLAB and Octave

- Octave builds a package with `pkg('install', '-local', archive)`. The package holds a binary for one platform and one Octave version.
- MATLAB builds the MEX file with `mex`, as shown above.
- The gate has no MATLAB licence. The gate tests the Octave build.

## Accuracy

The results of the MATLAB calls have the same bits as the results of the Rust core. The tests compare every result row for the double precision calls, including the sign of zero. A `single` result does not need to equal a `double` result. The Rust page lists the largest error of each function against reference values.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Uncertain inputs

The [guide to numbers with an uncertainty](guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

Plain calls do not change. A call with numbers returns the same type and the same bits as before, and
it needs no extra argument.

A measured input is a scalar struct with the fields `value` and `std_dev`. The standard deviation is in
the unit of the input. You can mix numbers and structs in the plain argument order. A number is exact:
it has a standard deviation of 0. A struct array is an error, and so is a `std_dev` that is negative or
not finite (the message names `std_dev`).

Plain call and measured call, side by side:

```matlab
plain = ricemath.materialsoptical.absorption_coefficient(0.1, 0.8)
r = ricemath.materialsoptical.absorption_coefficient(struct('value', 0.1, 'std_dev', 0.01), 0.8)
```

The first call gives `1.57079632679`. The second call gives a struct with `r.value` equal to the plain
result (the same bits), `r.std_dev = 0.157079632679` and `r.gradient = [15.7079632679 -1.96349540849]`.
The gradient has one row per output and one column per input, in the plain argument order.

The inputs are independent: the calculation does not use any correlation between them. If two inputs
are correlated, use `r.gradient` and your own covariance, `sqrt(g * C * g')`.

Functions with more than one output (`permittivity_from_nk`, `drude`, `tauc_lorentz` and
`conrady_derivatives`) give `r.value` and `r.std_dev` as rows and `r.gradient` as a matrix. `r.outputs`
names the columns. An output with no usable uncertainty has NaN in `r.value`, `r.std_dev` and
`r.gradient`, and `r.unavailable` has a field with its name and the reason. When a single output is
unavailable, or no output is left, the call is an error.

When the interval of two standard deviations crosses a limit or a seam, the call gives the full result
and a warning with the identifier `ricemath:materialsoptical:near_limit`. The message names the input.

Limitation: MATLAB cannot recognize a RiceMath Uncertain handle that is carried in a plain double.
Pass a struct with `value` and `std_dev`.

## Release notes

- Unreleased: the MATLAB and Octave functions are in this repository. They are in no package registry. Build them from a checkout, as this page shows.
- The Rust crate `ricemath-materials-optical` 0.1.2 (2026-12-14), 0.1.1 and 0.1.0 (2026-12-08) are on crates.io. The core of this package has the same version, 0.1.2.
- The Python package `pyrmathmaterialsoptical` 0.1.1 (2026-12-13) and the npm package `@ricemath/materials-optical` 0.1.1 (2026-12-10) are released.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

## Technical notes

### API and C export names

All MATLAB calls below have the prefix `ricemath.materialsoptical.`. Numeric inputs are full `double` or `single` arrays. Any `single` numeric argument selects `_f32` and single results; otherwise the calls use double. Scalars broadcast; nonscalars must have equal sizes. Complex results are native arrays; derivatives append a dimension of size 3 ordered `[n, dn, d2n]`.

Slices are flat real vectors in row order: pass `[b1 c1 b2 c2]`, not a matrix. Row widths are 2 for Sellmeier/gas `[b,c]` and Cauchy/polynomial `[c,p]`; 3 for Lorentz `[strength,resonance,damping]`, Drude-Lorentz `[f,resonance,damping]` and interpolation `[lambda,n,k]`; 4 for Brendel-Bormann `[f,resonance,damping,sigma]`; 2 for `kk_eps1` `[energy,eps2]`. Empty slices are allowed subject to model rules. Fixed `c` lengths are 6 for Herzberger/exotic, 4 for retro and 17 for formula4, including derivatives; `evaluate` accepts variable-length coefficients.

Wavelengths use the coefficients' unit (um for built-ins); photon energy uses eV, frequency THz, wavenumber inverse cm. Oscillator frequencies share one unit per call. GVD is ps^2/km and dispersion ps/(nm km) for wavelengths in um. See [the C API](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) for model rules. Text inputs/outputs are character vectors encoded/decoded as UTF-8; outputs are copied into MATLAB/Octave-owned storage.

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

### Bits

The gateway preserves Rust result bits at matching precision, including signed zero. `matlab/tests/test_replay.m` compares every native `R` fixture-result row's bits, statuses and detail fields against the Rust `fixture_results` example. Record operations use double; single results need not equal double. These checks cover fixture inputs and tested shapes.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. It checks generation with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab`, and lints the C gateway with GCC warnings/analyzer, clang-tidy and cppcheck. It builds the MEX and runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`, including shape, error, precision and fixture replay tests.

`test_docs.m` checks API coverage, script text and output, including a changed-output diagnostic naming the line. `test_pkg.m` builds, installs and loads the tarball with temporary prefixes and a package list, checks wrapper/MEX paths, then uninstalls and restores state with `onCleanup`. The new tests run in under one minute and write no package state into the checkout.

Full replay needs `RICEMATH_MATERIALS_OPTICAL_RESULTS` pointing to the gate's generated native results. MATLAB lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The example and builder need none.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
