# ricemath-materials-optical, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

## In plain words

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

This page covers the C interface. It has 95 exported functions. Each function that works with numbers has a `_f32` twin for single precision. Below, the Functions section has one section for each of the 31 core functions. The index lists the other functions too, such as the derivatives and the unit conversions. The header `ricemath_materialsoptical.h` also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout.

- **Needs:** Rust 1.85 or newer, and a C99 compiler (`cc`).
- **Platforms:** It is built and tested on Linux. Other platforms use their own shared library suffix and linker options.
- **Build command:**

```sh
cargo build --release -p ricemath-materials-optical-capi
```

This makes the static library `target/release/libricemath_materials_optical_capi.a` and, on Linux, the shared library `target/release/libricemath_materials_optical_capi.so`.

- **Import line:** `#include "ricemath_materialsoptical.h"`. The header is [`capi/include/ricemath_materialsoptical.h`](https://github.com/ricemath/ricemath-materials-optical/blob/main/capi/include/ricemath_materialsoptical.h). Add `-I capi/include` to the compiler command.
- **Link the static library** (Linux):

```sh
cc -std=c99 -I capi/include program.c \
  target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o program
```

- **Link the shared library** (Linux):

```sh
cc -std=c99 -I capi/include program.c \
  -L target/release -lricemath_materials_optical_capi \
  -Wl,-rpath,"$PWD/target/release" -o program
```

The shared library names itself by its file name (its SONAME on Linux, its install name `@rpath/...` on macOS), not by the build folder. A program finds it through the rpath above, or through a standard folder such as `/usr/lib` after it is installed there.

## Quick start

The first program gets a result. It asks for the refractive index of a test material at a wavelength of 2.0 micrometres.

<!-- program: quick-result -->
```c
#include "ricemath_materialsoptical.h"
#include <stdio.h>

int main(void)
{
    const double terms[1][2] = {{1.25, 1.0}}; /* test coefficients */
    double n;
    int32_t code = rm_materialsoptical_sellmeier(2.0, 0.0, terms, 1, &n, NULL);
    if (code != RM_MATERIALSOPTICAL_OK) {
        return 1;
    }
    printf("n = %.15g\n", n);
    return 0;
}
```

Printed result:

```text
n = 1.63299316185545
```

The second program shows an error. It asks for the photon energy at a wavelength that is below 0. The call returns a non-zero code. The detail record says which input is wrong and why.

<!-- program: quick-error -->
```c
#include "ricemath_materialsoptical.h"
#include <stdio.h>

int main(void)
{
    RmMaterialsopticalErrorDetail detail;
    double energy;
    int32_t code = rm_materialsoptical_photon_energy_ev(-1.0, &energy, &detail);
    if (code != RM_MATERIALSOPTICAL_OK) {
        printf("kind=%s field=%s reason=%s\n",
               rm_materialsoptical_error_kind_name(code), detail.field, detail.reason);
        return 0;
    }
    printf("energy = %.15g eV\n", energy);
    return 0;
}
```

Printed result:

```text
kind=invalid_input field=lambda_um reason=must be finite and greater than 0
```

Build each program as the Install section shows. A larger example, [`capi/examples/example.c`](https://github.com/ricemath/ricemath-materials-optical/blob/main/capi/examples/example.c), is in the section Example program at the end of this page.

## Functions

### Calling rules

C names use `rm_materialsoptical_` followed by the Rust function name. An unsuffixed
numeric function uses `double` (`f64`); its `_f32` twin uses `float` (`f32`).
`size_t` is Rust `usize`, `uint8_t` is `u8`, and return codes are `int32_t`.
The complex structs contain `re` and `im` in that order, at the chosen precision.

A slice is a pointer followed by its element count, with rows represented as C
arrays: `const double (*terms)[2]`, for example. Even an empty slice needs a valid,
aligned, nonnull pointer. Lengths must fit in `isize::MAX` bytes. Fixed arrays use
pointers to arrays, so pass `&c` for `double c[17]`. Derivative outputs similarly
use `&out` for `double out[3]`, containing `[n, dn/dlambda, d2n/dlambda2]`.
Outputs come last, then the optional error detail pointer.

All nonnull pointers must be aligned and valid for the stated lengths. Output and
detail storage must be writable and disjoint from other arguments. The caller
owns buffers; the library provides no allocation or free function. Required
pointers cannot be null, including when a length is zero. `detail` may be `NULL`.
Null checks do not make dangling or undersized pointers safe.

`RmMaterialsopticalFormulaEntry` (and its `_f32` twin) holds a formula number,
a range, 17 zero-padded coefficients, a coefficient count, and borrowed reference
bytes. Keep the input text alive while using those references. A
`RmMaterialsopticalMaterial` holds borrowed name, coefficients and reference
pointers with lengths, plus a formula number and range. Records returned by
`material` and `find` borrow static library storage; do not modify or free it.
Byte strings use UTF-8 with explicit lengths and are not nul-terminated.
`RmMaterialsopticalOptionalMaterial` wraps `value` and `present` (1 or 0);
absence is a successful call with a zero-filled value. The `_f32` lookup twins
still return the same material struct with `double` coefficients.

`parse_tabulated` writes rows into the caller's `out` buffer of `out_len` capacity
and returns a count through `written`; use rows only after success. This parser
can write a prefix of the row buffer before a later parse failure; scalar result
outputs and `written` are written only on success.

Wavelengths use the coefficients' unit, micrometres for built-in materials.
Photon energy is in eV; the named frequency conversion uses THz and the named
wavenumber conversion uses inverse centimetres. Oscillator frequencies use one
common unit per call. Dispersion units and model input rules follow the Rust
module docs in [`src/`](https://github.com/ricemath/ricemath-materials-optical/blob/main/src/).

### Index

The core functions have a section below: [`brendel_bormann`](#brendel_bormann), [`cauchy`](#cauchy), [`conrady`](#conrady), [`herzberger`](#herzberger), [`abbe_number`](#abbe_number), [`dispersion_parameter`](#dispersion_parameter), [`group_index`](#group_index), [`group_velocity_dispersion`](#group_velocity_dispersion), [`exotic`](#exotic), [`gas`](#gas), [`retro`](#retro), [`evaluate`](#evaluate), [`parse_formula`](#parse_formula), [`parse_tabulated`](#parse_tabulated), [`find`](#find), [`material`](#material), [`refractive_index`](#refractive_index), [`absorption_coefficient`](#absorption_coefficient), [`nk_from_permittivity`](#nk_from_permittivity), [`permittivity_from_nk`](#permittivity_from_nk), [`photon_energy_ev`](#photon_energy_ev), [`wavelength_um`](#wavelength_um), [`drude`](#drude), [`drude_lorentz`](#drude_lorentz), [`lorentz`](#lorentz), [`formula4`](#formula4), [`polynomial`](#polynomial), [`sellmeier`](#sellmeier), [`sellmeier_derivatives`](#sellmeier_derivatives), [`sellmeier2`](#sellmeier2), [`interpolate_nk`](#interpolate_nk).

The table lists every exported function with its Rust function. A function that is not in the list above has no separate section. For such a function, use the table and the header. The arguments follow the same rules as the core functions.

| C function (plus `_f32`) | Input arguments | Output arguments | Rust function |
|---|---|---|---|
| `rm_materialsoptical_brendel_bormann` | `double omega, double omega_p, double f0, double gamma0, const double (*oscillators)[4], size_t oscillators_len` | `RmMaterialsopticalComplex *out` | `brendel_bormann::brendel_bormann` |
| `rm_materialsoptical_cauchy` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double *out` | `cauchy::cauchy` |
| `rm_materialsoptical_conrady` | `double lambda, double a, double b, double c` | `double *out` | `cauchy::conrady` |
| `rm_materialsoptical_herzberger` | `double lambda, const double (*c)[6]` | `double *out` | `cauchy::herzberger` |
| `rm_materialsoptical_cauchy_derivatives` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double (*out)[3]` | `cauchy::cauchy_derivatives` |
| `rm_materialsoptical_conrady_derivatives` | `double lambda, double a, double b, double c` | `double (*out)[3]` | `cauchy::conrady_derivatives` |
| `rm_materialsoptical_herzberger_derivatives` | `double lambda, const double (*c)[6]` | `double (*out)[3]` | `cauchy::herzberger_derivatives` |
| `rm_materialsoptical_group_index` | `double lambda, double n, double dn_dlambda` | `double *out` | `derived::group_index` |
| `rm_materialsoptical_group_velocity_dispersion` | `double lambda, double d2n_dlambda2` | `double *out` | `derived::group_velocity_dispersion` |
| `rm_materialsoptical_dispersion_parameter` | `double lambda, double d2n_dlambda2` | `double *out` | `derived::dispersion_parameter` |
| `rm_materialsoptical_abbe_number` | `double n_d, double n_f, double n_c` | `double *out` | `derived::abbe_number` |
| `rm_materialsoptical_gas` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double *out` | `forms::gas` |
| `rm_materialsoptical_retro` | `double lambda, const double (*c)[4]` | `double *out` | `forms::retro` |
| `rm_materialsoptical_exotic` | `double lambda, const double (*c)[6]` | `double *out` | `forms::exotic` |
| `rm_materialsoptical_gas_derivatives` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double (*out)[3]` | `forms::gas_derivatives` |
| `rm_materialsoptical_retro_derivatives` | `double lambda, const double (*c)[4]` | `double (*out)[3]` | `forms::retro_derivatives` |
| `rm_materialsoptical_exotic_derivatives` | `double lambda, const double (*c)[6]` | `double (*out)[3]` | `forms::exotic_derivatives` |
| `rm_materialsoptical_parse_formula` | `const uint8_t *text, size_t text_len` | `RmMaterialsopticalFormulaEntry *out` | `loader::parse_formula` |
| `rm_materialsoptical_parse_tabulated` | `const uint8_t *text, size_t text_len` | `double (*out)[3], size_t out_len, size_t *written` | `loader::parse_tabulated` |
| `rm_materialsoptical_nk_from_permittivity` | `RmMaterialsopticalComplex eps` | `RmMaterialsopticalComplex *out` | `optical::nk_from_permittivity` |
| `rm_materialsoptical_permittivity_from_nk` | `double n, double k` | `RmMaterialsopticalComplex *out` | `optical::permittivity_from_nk` |
| `rm_materialsoptical_absorption_coefficient` | `double k, double lambda` | `double *out` | `optical::absorption_coefficient` |
| `rm_materialsoptical_photon_energy_ev` | `double lambda_um` | `double *out` | `optical::photon_energy_ev` |
| `rm_materialsoptical_wavelength_um` | `double energy_ev` | `double *out` | `optical::wavelength_um` |
| `rm_materialsoptical_extinction_coefficient` | `double alpha, double lambda` | `double *out` | `optical::extinction_coefficient` |
| `rm_materialsoptical_wavenumber_per_cm` | `double lambda_um` | `double *out` | `optical::wavenumber_per_cm` |
| `rm_materialsoptical_wavelength_from_wavenumber_um` | `double wavenumber_per_cm` | `double *out` | `optical::wavelength_from_wavenumber_um` |
| `rm_materialsoptical_frequency_thz` | `double lambda_um` | `double *out` | `optical::frequency_thz` |
| `rm_materialsoptical_wavelength_from_frequency_um` | `double frequency_thz` | `double *out` | `optical::wavelength_from_frequency_um` |
| `rm_materialsoptical_drude` | `double omega, double eps_inf, double omega_p, double gamma` | `RmMaterialsopticalComplex *out` | `oscillator::drude` |
| `rm_materialsoptical_tauc_lorentz` | `double energy, double eps_inf, double a, double e0, double c, double eg` | `RmMaterialsopticalComplex *out` | `oscillator::tauc_lorentz` |
| `rm_materialsoptical_lorentz` | `double omega, double eps_inf, const double (*oscillators)[3], size_t oscillators_len` | `RmMaterialsopticalComplex *out` | `oscillator::lorentz` |
| `rm_materialsoptical_drude_lorentz` | `double omega, double omega_p, double f0, double gamma0, const double (*oscillators)[3], size_t oscillators_len` | `RmMaterialsopticalComplex *out` | `oscillator::drude_lorentz` |
| `rm_materialsoptical_polynomial` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double *out` | `polynomial::polynomial` |
| `rm_materialsoptical_polynomial_derivatives` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double (*out)[3]` | `polynomial::polynomial_derivatives` |
| `rm_materialsoptical_sellmeier` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double *out` | `sellmeier::sellmeier` |
| `rm_materialsoptical_sellmeier2` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double *out` | `sellmeier::sellmeier2` |
| `rm_materialsoptical_sellmeier_derivatives` | `double lambda, double a, const double (*terms)[2], size_t terms_len` | `double (*out)[3]` | `sellmeier::sellmeier_derivatives` |
| `rm_materialsoptical_formula4` | `double lambda, const double (*c)[17]` | `double *out` | `polynomial::formula4` |
| `rm_materialsoptical_formula4_derivatives` | `double lambda, const double (*c)[17]` | `double (*out)[3]` | `polynomial::formula4_derivatives` |
| `rm_materialsoptical_evaluate` | `uint8_t formula, const double *coefficients, size_t coefficients_len, double lambda` | `double *out` | `formula::evaluate` |
| `rm_materialsoptical_material` | `size_t index` | `RmMaterialsopticalOptionalMaterial *out` | `materials::material` |
| `rm_materialsoptical_find` | `const uint8_t *name, size_t name_len` | `RmMaterialsopticalOptionalMaterial *out` | `materials::find` |
| `rm_materialsoptical_refractive_index` | `const RmMaterialsopticalMaterial *material, double lambda_um` | `double *out` | `materials::refractive_index` |
| `rm_materialsoptical_interpolate_nk` | `double lambda, const double (*table)[3], size_t table_len` | `RmMaterialsopticalComplex *out` | `tabulated::interpolate_nk` |
| `rm_materialsoptical_kk_eps1` | `double energy, double eps_inf, const double (*table)[2], size_t table_len` | `double *out` | `tabulated::kk_eps1` |

| C helper | Arguments | Return | Rust boundary function |
|---|---|---|---|
| `rm_materialsoptical_error_kind` | `int32_t code` | `int32_t` kind | `rm_materialsoptical_error_kind` |
| `rm_materialsoptical_error_kind_name` | `int32_t code` | `const char *` static name | `rm_materialsoptical_error_kind_name` |
| `rm_materialsoptical_version` | `void` | `const char *` static version | `rm_materialsoptical_version` |

The examples in the sections below are the body of `main`. They follow the lines `#include "ricemath_materialsoptical.h"`, `#include <stdint.h>`, `#include <stdio.h>` and `#include <string.h>`. Values in the examples are test numbers. A test builds each example, runs it, and compares the printed result with the page.

### `brendel_bormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `int32_t rm_materialsoptical_brendel_bormann(double omega, double omega_p, double f0, double gamma0, const double (*oscillators)[4], size_t oscillators_len, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_brendel_bormann_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `double omega` | - | the frequency. | Finite and greater than 0. |
  | `omega_p` | `double omega_p` | - | the plasma frequency. | Finite, not negative. |
  | `f0` | `double f0` | - | the strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `double gamma0` | - | the damping of that term. | Finite, not negative. |
  | `oscillators` | `const double (*oscillators)[4]` | - | rows of `[strength, resonance frequency, damping, width]`. | The strength is finite. The resonance and the damping are not negative. The width is above 0. |
  | `oscillators_len` | `size_t oscillators_len` | count | Number of elements (rows) that `oscillators` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. The complex relative permittivity. The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or a part of the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: brendel_bormann -->
  ```c
  const double osc[1][4] = {{1.0, 2.0, 0.1, 0.05}};
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_brendel_bormann(1.0, 3.0, 0.5, 0.1, osc, 1, &z, NULL) == 0) {
      printf("%.15g %.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  -0.447939002180092 0.546612757840155
  ```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.


### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `int32_t rm_materialsoptical_cauchy(double lambda, double a, const double (*terms)[2], size_t terms_len, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_cauchy_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | the constant term. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[coefficient, power]` pairs. | Both are finite. |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: cauchy -->
  ```c
  const double terms[1][2] = {{0.01, 2.0}};
  double v;
  if (rm_materialsoptical_cauchy(2.0, 1.5, terms, 1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.54
  ```

- **Method:** It adds each coefficient times the wavelength to its power.


### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `int32_t rm_materialsoptical_conrady(double lambda, double a, double b, double c, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_conrady_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | See the line above for this input. | - |
  | `b` | `double b` | - | See the line above for this input. | - |
  | `c` | `double c` | - | See the line above for this input. | - |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: conrady -->
  ```c
  double v;
  if (rm_materialsoptical_conrady(2.0, 1.5, 0.25, 0.0, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.625
  ```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.


### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `int32_t rm_materialsoptical_herzberger(double lambda, const double (*c)[6], double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_herzberger_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `const double (*c)[6]` | - | 6 coefficients. | Each is finite. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: herzberger -->
  ```c
  const double c[6] = {1.5, 0.01, 0.0, 0.0, 0.0, 0.0};
  double v;
  if (rm_materialsoptical_herzberger(2.0, &c, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.50251762336354
  ```

- **Method:** It adds two rational terms and three power terms.


### `abbe_number`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `int32_t rm_materialsoptical_abbe_number(double n_d, double n_f, double n_c, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_abbe_number_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_d` | `double n_d` | - | the index at the yellow d line. | Finite and greater than 0. |
  | `n_f` | `double n_f` | - | the index at the blue F line. | Finite and greater than 0. |
  | `n_c` | `double n_c` | - | the index at the red C line. | Finite and greater than 0. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The Abbe number, no unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; `n_f` equals `n_c`; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: abbe_number -->
  ```c
  double v;
  if (rm_materialsoptical_abbe_number(1.5168, 1.5224, 1.5143, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  63.8024691358025
  ```

- **Method:** It divides `n_d - 1` by `n_f - n_c`.


### `dispersion_parameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `int32_t rm_materialsoptical_dispersion_parameter(double lambda, double d2n_dlambda2, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_dispersion_parameter_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | - | the wavelength. | Finite and greater than 0. |
  | `d2n_dlambda2` | `double d2n_dlambda2` | - | the second rate of change of `n` with the wavelength. | Finite. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The dispersion parameter.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: dispersion_parameter -->
  ```c
  double v;
  if (rm_materialsoptical_dispersion_parameter(1.0, 0.02, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  -66.7128190396304
  ```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.


### `group_index`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `int32_t rm_materialsoptical_group_index(double lambda, double n, double dn_dlambda, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_group_index_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | - | the wavelength. | Finite and greater than 0. |
  | `n` | `double n` | - | the refractive index. | Finite and greater than 0. |
  | `dn_dlambda` | `double dn_dlambda` | - | the rate of change of `n` with the wavelength. | Finite. It uses the inverse of the wavelength unit. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The group index, no unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: group_index -->
  ```c
  double v;
  if (rm_materialsoptical_group_index(2.0, 1.5, -0.1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.7
  ```

- **Method:** It subtracts the wavelength times the rate of change from the index.


### `group_velocity_dispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `int32_t rm_materialsoptical_group_velocity_dispersion(double lambda, double d2n_dlambda2, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_group_velocity_dispersion_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | - | the wavelength. | Finite and greater than 0. |
  | `d2n_dlambda2` | `double d2n_dlambda2` | - | the second rate of change of `n` with the wavelength. | Finite. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The group velocity dispersion.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: group_velocity_dispersion -->
  ```c
  double v;
  if (rm_materialsoptical_group_velocity_dispersion(1.0, 0.02, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  35.4167512704816
  ```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.


### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `int32_t rm_materialsoptical_exotic(double lambda, const double (*c)[6], double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_exotic_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `const double (*c)[6]` | - | 6 coefficients. | Each is finite. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: exotic -->
  ```c
  const double c[6] = {2.0, 0.1, 0.5, 0.2, 0.1, 0.0};
  double v;
  if (rm_materialsoptical_exotic(1.0, &c, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.5563490039905
  ```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.


### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `int32_t rm_materialsoptical_gas(double lambda, double a, const double (*terms)[2], size_t terms_len, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_gas_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | a constant offset. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[strength, resonance]` pairs. | Both are finite. |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: gas -->
  ```c
  const double terms[1][2] = {{0.0006, 0.01}};
  double v;
  if (rm_materialsoptical_gas(0.6, 1.0, terms, 1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.99978321959053
  ```

- **Method:** It adds one resonance term for each pair to the constant.


### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `int32_t rm_materialsoptical_retro(double lambda, const double (*c)[4], double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_retro_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `const double (*c)[4]` | - | 4 coefficients. | Each is finite. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: retro -->
  ```c
  const double c[4] = {0.2, 0.3, 0.1, 0.01};
  double v;
  if (rm_materialsoptical_retro(1.0, &c, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  2.13760217666745
  ```

- **Method:** It solves the Lorentz-Lorenz form for the index.


### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `int32_t rm_materialsoptical_evaluate(uint8_t formula, const double *coefficients, size_t coefficients_len, double lambda, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_evaluate_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | `uint8_t formula` | - | the formula number, from 1 to 9. | None beyond the type. |
  | `coefficients` | `const double *coefficients` | - | the list `C1`, `C2` and so on. | At most 17 numbers. Missing numbers count as 0. |
  | `coefficients_len` | `size_t coefficients_len` | count | Number of elements (rows) that `coefficients` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: evaluate -->
  ```c
  const double c[3] = {0.0, 1.25, 1.0};
  double v;
  if (rm_materialsoptical_evaluate(1, c, 3, 2.0, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.63299316185545
  ```

- **Method:** It sends the numbers to the function for that formula.


### `parse_formula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `int32_t rm_materialsoptical_parse_formula(const uint8_t *text, size_t text_len, RmMaterialsopticalFormulaEntry *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_parse_formula_f32`. It has the same arguments and gives the same result, because this function uses no `float` value.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `const uint8_t *text` | - | the file text. | It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers. |
  | `text_len` | `size_t text_len` | count | Number of elements (rows) that `text` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalFormulaEntry *out`) when the return code is 0. An entry with the formula number, the range, 17 coefficients, the count and the reference.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The text is not in the expected form; a field is missing; or a number is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: parse_formula -->
  ```c
  const char *text = "DATA:\n  - type: formula 1\n    wavelength_range: 0.3 2.5\n    coefficients: 0 1.25 1.0\n";
  RmMaterialsopticalFormulaEntry e;
  if (rm_materialsoptical_parse_formula((const uint8_t *)text, strlen(text), &e, NULL) == 0) {
      printf("formula=%d count=%d first=%.15g\n", (int)e.formula, (int)e.count, e.coefficients[0]);
  }
  ```

  Printed result:

  ```text
  formula=1 count=3 first=0
  ```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.


### `parse_tabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `int32_t rm_materialsoptical_parse_tabulated(const uint8_t *text, size_t text_len, double (*out)[3], size_t out_len, size_t *written, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_parse_tabulated_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `const uint8_t *text` | - | the file text with rows of three numbers. | None beyond the type. |
  | `text_len` | `size_t text_len` | count | Number of elements (rows) that `text` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `out_len` | `size_t out_len` | count | Number of elements (rows) that `out` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `written` | `size_t *written` | - | See the line above for this input. | - |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double (*out)[3]`) when the return code is 0. The number of rows that it wrote into `out`.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: parse_tabulated -->
  ```c
  const char *text = "DATA:\n  - type: tabulated nk\n    data: |\n        0.4 1.5 0.0\n        0.6 1.4 0.2\n";
  double rows[4][3];
  size_t written = 0;
  if (rm_materialsoptical_parse_tabulated((const uint8_t *)text, strlen(text), rows, 4, &written, NULL) == 0) {
      printf("rows=%d last=%.15g %.15g %.15g\n", (int)written, rows[written - 1][0], rows[written - 1][1], rows[written - 1][2]);
  }
  ```

  Printed result:

  ```text
  rows=2 last=0.6 1.4 0.2
  ```

- **Method:** It reads the rows in order and writes them into the space that you give.


### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `int32_t rm_materialsoptical_find(const uint8_t *name, size_t name_len, RmMaterialsopticalOptionalMaterial *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_find_f32`. It has the same arguments and gives the same result, because this function uses no `float` value.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | `const uint8_t *name` | - | the exact name of the record. | Capital letters and spaces count. |
  | `name_len` | `size_t name_len` | count | Number of elements (rows) that `name` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalOptionalMaterial *out`) when the return code is 0. The record, or nothing when the name is not in the table.
- **Errors:** The return code is 0 on success. This function does not fail for bad values. It gives nothing for an unknown name. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: find -->
  ```c
  const char *name = "no such glass";
  RmMaterialsopticalOptionalMaterial m;
  if (rm_materialsoptical_find((const uint8_t *)name, strlen(name), &m, NULL) == 0) {
      printf("present=%d\n", (int)m.present);
  }
  ```

  Printed result:

  ```text
  present=0
  ```

- **Method:** It compares the name with the name of each record.


### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `int32_t rm_materialsoptical_material(size_t index, RmMaterialsopticalOptionalMaterial *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_material_f32`. It has the same arguments and gives the same result, because this function uses no `float` value.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `size_t index` | the list | the place in the list, from 0 to 12. | None beyond the type. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalOptionalMaterial *out`) when the return code is 0. The record, or nothing when the place does not exist.
- **Errors:** The return code is 0 on success. This function does not fail for bad values. It gives nothing for an index of 13 or more. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: material -->
  ```c
  RmMaterialsopticalOptionalMaterial m;
  if (rm_materialsoptical_material(0, &m, NULL) == 0 && m.present) {
      printf("%.*s formula=%d\n", (int)m.value.name_len, (const char *)m.value.name, (int)m.value.formula);
  }
  ```

  Printed result:

  ```text
  fused_silica formula=1
  ```

- **Method:** It reads one place in the table of records.


### `refractive_index`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `int32_t rm_materialsoptical_refractive_index(const RmMaterialsopticalMaterial *material, double lambda_um, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_refractive_index_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `material` | `const RmMaterialsopticalMaterial *material` | - | a record from `find` or `material`. | None beyond the type. |
  | `lambda_um` | `double lambda_um` | micrometres (um) | the wavelength, in micrometres (um). | Finite and inside the range of the record. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The wavelength is not finite or is outside the range of the record; or the formula of the record fails. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: refractive_index -->
  ```c
  RmMaterialsopticalOptionalMaterial m;
  double v;
  if (rm_materialsoptical_material(0, &m, NULL) == 0 && m.present &&
      rm_materialsoptical_refractive_index(&m.value, 0.55, &v, NULL) == 0) {
      printf("%.*s n=%.6f\n", (int)m.value.name_len, (const char *)m.value.name, v);
  }
  ```

  Printed result:

  ```text
  fused_silica n=1.459911
  ```

- **Method:** It checks the range and then runs the formula of the record.


### `absorption_coefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `int32_t rm_materialsoptical_absorption_coefficient(double k, double lambda, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_absorption_coefficient_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double k` | - | the extinction coefficient, no unit. | Finite, not negative. |
  | `lambda` | `double lambda` | - | the wavelength, in any unit of length. | Finite and greater than 0. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The absorption per unit of length of the wavelength unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: absorption_coefficient -->
  ```c
  double v;
  if (rm_materialsoptical_absorption_coefficient(0.001, 0.5, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  0.0251327412287183
  ```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.


### `nk_from_permittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `int32_t rm_materialsoptical_nk_from_permittivity(RmMaterialsopticalComplex eps, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_nk_from_permittivity_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `eps` | `RmMaterialsopticalComplex eps` | - | the complex relative permittivity. | The real part is finite. The imaginary part is finite and not negative. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. A complex number: `n` (real part) and `k` (imaginary part). The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A part of the input breaks its rule; or a part of the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: nk_from_permittivity -->
  ```c
  RmMaterialsopticalComplex eps = {2.25, 0.0}, z;
  if (rm_materialsoptical_nk_from_permittivity(eps, &z, NULL) == 0) {
      printf("n=%.15g k=%.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  n=1.5 k=0
  ```

- **Method:** It takes the complex square root of the permittivity.


### `permittivity_from_nk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `int32_t rm_materialsoptical_permittivity_from_nk(double n, double k, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_permittivity_from_nk_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `double n` | - | the refractive index. | Finite, not negative. |
  | `k` | `double k` | - | the extinction coefficient, no unit. | Finite, not negative. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. The complex relative permittivity. The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or a part of the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: permittivity_from_nk -->
  ```c
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_permittivity_from_nk(1.5, 0.0, &z, NULL) == 0) {
      printf("%.15g %.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  2.25 0
  ```

- **Method:** It squares the complex index `n + i k`.


### `photon_energy_ev`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `int32_t rm_materialsoptical_photon_energy_ev(double lambda_um, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_photon_energy_ev_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda_um` | `double lambda_um` | micrometres (um) | the vacuum wavelength, in micrometres (um). | Finite and greater than 0. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The energy in eV.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The wavelength breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: photon_energy_ev -->
  ```c
  double v;
  if (rm_materialsoptical_photon_energy_ev(0.5, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  2.47968396866401
  ```

- **Method:** It divides a constant by the wavelength.


### `wavelength_um`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `int32_t rm_materialsoptical_wavelength_um(double energy_ev, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_wavelength_um_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `energy_ev` | `double energy_ev` | - | the photon energy, in eV. | Finite and greater than 0. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The vacuum wavelength in um.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The energy breaks its rule; or the result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: wavelength_um -->
  ```c
  double v;
  if (rm_materialsoptical_wavelength_um(2.0, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  0.619920992166001
  ```

- **Method:** It divides a constant by the energy.


### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `int32_t rm_materialsoptical_drude(double omega, double eps_inf, double omega_p, double gamma, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_drude_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `double omega` | - | the frequency. | Finite and greater than 0. |
  | `eps_inf` | `double eps_inf` | - | the permittivity at very high frequency. | Any finite number. |
  | `omega_p` | `double omega_p` | - | the plasma frequency. | Finite, not negative. |
  | `gamma` | `double gamma` | - | the damping. | Finite, not negative. All frequencies use the same unit. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. The complex relative permittivity. The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; or a result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: drude -->
  ```c
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_drude(1.0, 1.0, 2.0, 1.0, &z, NULL) == 0) {
      printf("%.15g %.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  -1 2
  ```

- **Method:** It subtracts the free-electron term from the high-frequency value.


### `drude_lorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `int32_t rm_materialsoptical_drude_lorentz(double omega, double omega_p, double f0, double gamma0, const double (*oscillators)[3], size_t oscillators_len, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_drude_lorentz_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `double omega` | - | the frequency. | Finite and greater than 0. |
  | `omega_p` | `double omega_p` | - | the plasma frequency. | Finite, not negative. |
  | `f0` | `double f0` | - | the strength of the free-electron term. | Finite, not negative. |
  | `gamma0` | `double gamma0` | - | the damping of that term. | Finite, not negative. |
  | `oscillators` | `const double (*oscillators)[3]` | - | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |
  | `oscillators_len` | `size_t oscillators_len` | count | Number of elements (rows) that `oscillators` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. The complex relative permittivity. The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: drude_lorentz -->
  ```c
  const double osc[1][3] = {{1.0, 2.0, 0.1}};
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_drude_lorentz(1.0, 2.0, 1.0, 0.5, osc, 1, &z, NULL) == 0) {
      printf("%.15g %.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  -0.868146503884573 1.64439511653718
  ```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.


### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `int32_t rm_materialsoptical_lorentz(double omega, double eps_inf, const double (*oscillators)[3], size_t oscillators_len, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_lorentz_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `omega` | `double omega` | - | the frequency. | Finite and greater than 0. |
  | `eps_inf` | `double eps_inf` | - | the permittivity at very high frequency. | Any finite number. |
  | `oscillators` | `const double (*oscillators)[3]` | - | rows of `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |
  | `oscillators_len` | `size_t oscillators_len` | count | Number of elements (rows) that `oscillators` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. The complex relative permittivity. The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: lorentz -->
  ```c
  const double osc[1][3] = {{1.0, 2.0, 0.1}};
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_lorentz(1.0, 1.0, osc, 1, &z, NULL) == 0) {
      printf("%.15g %.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  1.33296337402886 0.0110987791342952
  ```

- **Method:** It adds one resonance term for each row to the high-frequency value.


### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `int32_t rm_materialsoptical_formula4(double lambda, const double (*c)[17], double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_formula4_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `c` | `const double (*c)[17]` | - | 17 coefficients. | Each is finite. The 4th and the 8th are also not negative. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: formula4 -->
  ```c
  const double c[17] = {1.0, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
  double v;
  if (rm_materialsoptical_formula4(2.0, &c, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.15470053837925
  ```

- **Method:** It adds two rational terms and a power series, and takes the square root.


### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `int32_t rm_materialsoptical_polynomial(double lambda, double a, const double (*terms)[2], size_t terms_len, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_polynomial_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | a constant offset. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[coefficient, power]` pairs. | Both are finite. |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: polynomial -->
  ```c
  const double terms[1][2] = {{0.5, 2.0}};
  double v;
  if (rm_materialsoptical_polynomial(2.0, 1.0, terms, 1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.73205080756888
  ```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.


### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `int32_t rm_materialsoptical_sellmeier(double lambda, double a, const double (*terms)[2], size_t terms_len, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_sellmeier_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | a constant offset, no unit. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[b, c]` pairs. | `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative). |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: sellmeier -->
  ```c
  const double terms[1][2] = {{1.25, 1.0}};
  double v;
  if (rm_materialsoptical_sellmeier(2.0, 0.0, terms, 1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.63299316185545
  ```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.


### `sellmeier_derivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `int32_t rm_materialsoptical_sellmeier_derivatives(double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_sellmeier_derivatives_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | a constant offset, no unit. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[b, c]` pairs. | `b` is finite. `c` is finite and not negative. |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double (*out)[3]`) when the return code is 0. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: sellmeier_derivatives -->
  ```c
  const double terms[1][2] = {{1.25, 1.0}};
  double d[3];
  if (rm_materialsoptical_sellmeier_derivatives(2.0, 0.0, terms, 1, &d, NULL) == 0) {
      printf("%.15g %.15g %.15g\n", d[0], d[1], d[2]);
  }
  ```

  Printed result:

  ```text
  1.63299316185545 -0.170103454359943 0.350838374617382
  ```

- **Method:** It differentiates the Sellmeier sum term by term.


### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `int32_t rm_materialsoptical_sellmeier2(double lambda, double a, const double (*terms)[2], size_t terms_len, double *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_sellmeier2_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `a` | `double a` | - | a constant offset, no unit. | Any finite number. |
  | `terms` | `const double (*terms)[2]` | - | a list of `[b, c]` pairs. | Both numbers are finite. A negative `c` is allowed. |
  | `terms_len` | `size_t terms_len` | count | Number of elements (rows) that `terms` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`double *out`) when the return code is 0. The refractive index, a number without a unit.
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: sellmeier2 -->
  ```c
  const double terms[1][2] = {{1.25, 1.0}};
  double v;
  if (rm_materialsoptical_sellmeier2(2.0, 0.0, terms, 1, &v, NULL) == 0) { printf("%.15g\n", v); }
  ```

  Printed result:

  ```text
  1.63299316185545
  ```

- **Method:** It adds one term for each pair and takes the square root.


### `interpolate_nk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `int32_t rm_materialsoptical_interpolate_nk(double lambda, const double (*table)[3], size_t table_len, RmMaterialsopticalComplex *out, RmMaterialsopticalErrorDetail *detail);`
  Single precision: `rm_materialsoptical_interpolate_nk_f32`. It has the same arguments, with `float` in place of `double` (and `RmMaterialsopticalComplex_f32` for the complex struct).
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double lambda` | micrometres (um) | the wavelength of the light, in micrometres (um). | Finite and greater than 0. |
  | `table` | `const double (*table)[3]` | - | rows of `[wavelength, n, k]`. | The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table. |
  | `table_len` | `size_t table_len` | count | Number of elements (rows) that `table` holds. | Must match the real size of the array. May be 0, but the pointer must still be valid. |
  | `detail` | `RmMaterialsopticalErrorDetail *detail` | - | Receives the error record, or `NULL` when you do not need it. | May be `NULL`. |
- **Result:** Written to `out` (`RmMaterialsopticalComplex *out`) when the return code is 0. A complex number: `n` (the real part) and `k` (the imaginary part). The struct `RmMaterialsopticalComplex` has two fields: `re` (the real part) and `im` (the imaginary part).
- **Errors:** The return code is 0 on success. The code is `RM_MATERIALSOPTICAL_INVALID_INPUT` (1) or `RM_MATERIALSOPTICAL_NO_VALUE` (2) when this happens: The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise. Correct the input and call again. The code is `RM_MATERIALSOPTICAL_NULL_POINTER` (3) when a required pointer is `NULL`: pass a valid pointer. Section [Errors](#errors) shows how to read the code and the detail.
- **Example:**

  <!-- example: interpolate_nk -->
  ```c
  const double table[2][3] = {{0.4, 1.5, 0.0}, {0.6, 1.4, 0.2}};
  RmMaterialsopticalComplex z;
  if (rm_materialsoptical_interpolate_nk(0.5, table, 2, &z, NULL) == 0) {
      printf("n=%.15g k=%.15g\n", z.re, z.im);
  }
  ```

  Printed result:

  ```text
  n=1.45 k=0.1
  ```

- **Method:** It draws a straight line between the two rows that surround the wavelength.


## Uncertainty propagation

The optional header `ricemath_materials_optical_uncertain.h` declares one `_propagate` function for each scalar-input function that `docs/uncertainty-scope.md` marks in scope. Each takes `value`, `std_dev` and an optional row-major `corr` (NULL means no correlation). It returns `out_value`, `out_std_dev`, `out_note` and an optional row-major `out_grad`, then the error detail last. A failed call writes no output. Check the note of every output before you use its deviation.

`nk_from_permittivity` has the propagation calls `rm_materials_optical_nk_from_permittivity_propagate`, `rm_materials_optical_nk_from_permittivity_u` and `rm_materials_optical_nk_from_permittivity_f32_u`, declared in `ricemath_materials_optical_uncertain.h`. The inputs are `eps.re` and `eps.im`, the relative permittivity real and imaginary parts. The outputs are `n` and `k`, the real and imaginary parts of the complex index. The `_propagate` call takes `value` as `{eps.re, eps.im}` and `std_dev` as `{sd(eps.re), sd(eps.im)}`, and returns `out_value` as `{n, k}` and `out_std_dev` as `{sd(n), sd(k)}`, each with a note.

  ```c
  double value[2] = {2.25, 0.0}, sd[2] = {0.01, 0.01};
  double out_value[2], out_std_dev[2];
  int32_t out_note[2];
  if (rm_materials_optical_nk_from_permittivity_propagate(value, sd, NULL, out_value, out_std_dev, out_note, NULL, NULL) == 0 && out_note[0] == 0 && out_note[1] == 0) {
      printf("n=%.15g sd(n)=%.15g k=%.15g sd(k)=%.15g\n", out_value[0], out_std_dev[0], out_value[1], out_std_dev[1]);
  }
  ```

## Errors

A successful call returns `RM_MATERIALSOPTICAL_OK` (0). Failure returns
`kind + 256 * (position + 1)` when a parameter is associated with the error,
or just `kind` otherwise. Positions are zero-based in the C signature, including
slice length and output arguments. `rm_materialsoptical_error_kind(code)` extracts
`code & 255`; `rm_materialsoptical_error_kind_name(code)` returns a static,
nul-terminated name. For a positioned error, `code / 256 - 1` is its position;
it is -1 for an unpositioned code. Pass the full code to either helper.

| Kind | Constant suffix after `RM_MATERIALSOPTICAL_` | Name | Meaning |
|---|---|---|---|
| 0 | `OK` | `ok` | Success |
| 1 | `INVALID_INPUT` | `invalid_input` | Core input rule failed |
| 2 | `NO_VALUE` | `no_value` | Core cannot produce a value |
| 3 | `NULL_POINTER` | `null_pointer` | Required C pointer is null |
| 4 | `PANIC` | `panic` | Internal panic caught by the default std boundary |
| 5 | `UNKNOWN_ERROR` | `unknown_error` | Unrecognized core error variant |

An unrecognized kind has name `unknown`. The release build uses the default
`std` feature, which catches unwinding panics; aborting panics cannot be caught.
`rm_materialsoptical_version()` returns a static, nul-terminated package version.
The kind, kind-name and version helpers have no detail argument.

Supply `RmMaterialsopticalErrorDetail *detail` to receive a complete per-call
record. On success it is zero-filled; on failure its `code` equals the return
code, `field[32]` preserves the core field name (the C argument name for a null
pointer), and `reason[128]` gives the reason. These text arrays are nul-terminated;
long text is truncated at a UTF-8 boundary. Output values are written on success,
then detail. On failure only detail is committed, except for the parser buffer
prefix described above. Do not use an output from a failed call.

The struct also has `uint32_t set`, `uint64_t expected`, `found`, `index`, and
`double expected_value`, `found_value`. Test presence bits before using numeric
fields; unused fields and bits are zero. The current boundary leaves these
numeric fields and presence bits zero.

| Presence constant after `RM_MATERIALSOPTICAL_DETAIL_` | Bit | Field |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

### Threads

There is no stored error state, last-error slot, or mutable library state. Calls
can run on separate threads with separate output and detail storage. Sharing
read-only input is permitted; callers must prevent concurrent writes to borrowed
input or output storage. Returned static names and version strings remain valid
while the library is loaded.

## Number types

- A function that has a number input comes as a pair. The name without a suffix uses `double`. The name that ends in `_f32` uses `float`.
- `size_t` holds a count or an index. `uint8_t` holds a formula number or a byte of text. `int32_t` holds a return code.
- A complex number is a struct with `re` and `im`, in that order. `RmMaterialsopticalComplex` holds `double` fields. `RmMaterialsopticalComplex_f32` holds `float` fields.
- A material record always holds `double` values, also for the `_f32` functions.
- Single precision gives about 7 significant digits. Double precision gives about 15. The examples print `float` values with `%.6g` and `double` values with `%.15g`.

## Accuracy

The library was compared with reference values that were computed with 200-bit arithmetic, and for some functions with a second method. The comparison covered every function, in single and in double precision. The report is [`docs/validation-report.json`](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json).

- The error is scaled: it is the difference from the reference, divided by the rounding step of the type, with a scale for the function.
- The largest scaled error is 4.258 for double precision and 2.439 for single precision.
- The C interface adds no formulas. A successful result has the same bits as the core library result at the same precision. A test compares them.
- A good match to the formulas does not prove that a material fit agrees with an experiment. The comparison gives no guarantee outside the tested inputs.

## Prebuilt archives

Prebuilt archives are on the release page: <https://github.com/ricemath/ricemath-materials-optical/releases>.

The name of a normal archive is `ricemath-materials-optical-capi-<version>-<target>.tar.gz`. On Windows the name ends in `.zip`. An archive for a fixed processor level has the level before the extension: `ricemath-materials-optical-capi-<version>-<target>-<level>`.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-materials-optical-capi-<version>-<target>` (normal, recommended) | Linux, macOS and Windows on x86-64 and ARM64 | baseline | Runs on every processor of its target. |
| `ricemath-materials-optical-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | `x86-64-v3` | Needs AVX2, BMI2, FMA and related features. |
| `ricemath-materials-optical-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | `x86-64-v4` | Also needs AVX-512 (F, BW, CD, DQ, VL). |
| `ricemath-materials-optical-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | `x86-64-v3` | As for Linux. |
| `ricemath-materials-optical-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | `x86-64-v4` | As for Linux. |

The level builds use no fused multiply-add, so the results have the same bits as the normal archive. A release text lists a level build that was built and not run, because the build machine had no such processor.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.

A program stops on a processor below the level of its archive. Use the normal archive when you do not know the processor.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each archive has the C99 header in `include/`, the shared and static libraries in `lib/`, and the license files.

To verify the files, download `SHA256SUMS.txt` to the same folder. Then run `sha256sum -c SHA256SUMS.txt`.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel

### Measured coefficient forms

- `cauchy_u`: not exported, the C form comes with its own task.
- `herzberger_u`: not exported, the C form comes with its own task.
- `gas_u`: not exported, the C form comes with its own task.
- `retro_u`: not exported, the C form comes with its own task.
- `exotic_u`: not exported, the C form comes with its own task.
- `formula4_u`: not exported, the C form comes with its own task.

## Release notes

Newest first. Only changes that a C user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

- **Unreleased:** The C interface has 95 documented functions in `capi/`, with a C99 example. This page has a section for each core function, with examples. The C library is in this repository and in no package registry. Build it from a checkout.
- **Rust 0.1.1 and 0.1.0 (2026-12-08):** The core crate is on crates.io. The C library wraps this crate and gives the same results.

## Help

To report a problem or ask a question, open an issue: <https://github.com/ricemath/ricemath-materials-optical/issues>.

## Example program

[`capi/examples/example.c`](https://github.com/ricemath/ricemath-materials-optical/blob/main/capi/examples/example.c) uses test coefficients,
calls five modules, and reports one failed call. It checks return codes before
reading outputs and demonstrates a nullable detail pointer. Double results use
`%.15g`; the `_f32` result uses `%.6g` after the C promotion to `double`.
Expected output:

<!-- expected output of capi/examples/example.c -->
```text
Sellmeier n=1.63299316185545
Conrady n=1.625
Drude eps=-1 + i 2
Group index=1.7
Photon energy f32=0.619921 eV
Failure code=257 kind=1 name=invalid_input position=0 field=lambda_um reason=must be finite and greater than 0
```

## Numbers with an uncertainty

The functions above take plain numbers. When an input has a known standard deviation (its
uncertainty), include `ricemath_materials_optical_uncertain.h` and call the `_u` form. It has the
same name as the plain function with `_u` added (`_f32_u` for `float`), the same parameter order,
and every real input is a pair `RmMeasured` (`value`, `std_dev`). The result is `RmMeasuredOut`
(`value`, `std_dev`, `note`), or a struct of such fields for a complex or derivative result. The
error detail stays last. The plain header and the plain functions do not change.

Side by side, with an absorption coefficient of `k = 0.1` at `lambda = 0.8 um`:

| Plain | With an uncertainty |
|---|---|
| `rm_materialsoptical_absorption_coefficient(0.1, 0.8, &alpha, &detail)` | `rm_materials_optical_absorption_coefficient_u(k, lambda, &alpha, &detail)` |
| `double alpha;` | `RmMeasuredOut alpha;` with `k = {0.1, 0.001}` and `lambda = {0.8, 0.002}` |
| `float` form `..._f32` | `float` form `..._f32_u`, with `RmMeasured_f32` and `RmMeasuredOut_f32` |

```c
#include <stdio.h>
#include "ricemath_materials_optical_uncertain.h"

int main(void)
{
    RmMeasured k = {0.1, 0.001};
    RmMeasured lambda = {0.8, 0.002};
    RmMeasuredOut alpha;
    RmMaterialsopticalErrorDetail detail;
    if (rm_materials_optical_absorption_coefficient_u(k, lambda, &alpha, &detail) != 0) {
        printf("error: %s\n", detail.reason);
        return 1;
    }
    printf("alpha=%.6g +/- %.3g\n", alpha.value, alpha.std_dev);
    if (alpha.note != RM_MATERIALS_OPTICAL_NOTE_NONE) {
        printf("note: %s\n", rm_materials_optical_note_text(alpha.note));
    }
    return 0;
}
```

### Read the note first

A caller must read `note` of every output before it uses `std_dev`. `note` is 0 when there is no
warning. Otherwise it is `kind + 256 * (zero-based input position + 1)`: kind 1 (`near_limit`)
means the two-standard-deviation interval of that input crosses a limit or seam, so the
`std_dev` is only a rough guide; kind 2 (`unavailable`) means this one output has no finite single
linear uncertainty, and its `value` and `std_dev` are NaN while the other outputs stay valid.
`rm_materials_optical_note_text(note)` returns static text; do not free it. If the only output
is unavailable, the call returns an error and the output memory is not changed. A failed call
never changes its output.

### Units and temperature differences

`std_dev` has the unit of its input: micrometres for a wavelength, electronvolts for an energy,
and so on, as in the plain function. It is a standard deviation, not a range, and it must be finite
and not negative; `0` means an exact input. A bad `std_dev` returns an `invalid_input` status and the
detail field is `std_dev`. A temperature difference is the same kind of number: give the
uncertainty of a difference in the unit of the temperature (a difference of kelvin is a difference
of degrees Celsius), not the temperature itself. Nominal values that the plain function rejects
return the same status and message as the plain function.

### Lower-level form

For correlated inputs or the gradient, call the `_propagate` form described in
[Uncertainty propagation](#uncertainty-propagation). It takes `value[]`, `std_dev[]` and an optional
correlation matrix and gives `out_value[]`, `out_std_dev[]`, `out_note[]` and optional `out_grad[]`.
It is the lower-level form of the `_u` calls and is in double precision only.

## Technical notes

The header comes from the export declarations in [`capi/src/lib.rs`](https://github.com/ricemath/ricemath-materials-optical/blob/main/capi/src/lib.rs).
Regenerate it with `python3 -I tools/gen_capi.py`; check it without writing with
`python3 -I tools/gen_capi.py --check`. Do not edit the generated header by hand.

The library has no formulas of its own. It is a thin C boundary around the Rust crate. The gate checks the exported symbols against the header, compiles the header as C99 and as C++11, runs the example with the static and the shared library, and runs a test that compares each page example with its printed result.

The gate builds and runs the C99 example.
The gate compiles both static and shared versions and compares their output with
the block in Example program under the C locale.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
