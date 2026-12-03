# C library

`ricemath-materials-optical-capi` is a thin C boundary around the Rust crate.
It has no formulas of its own: successful numeric outputs retain the bits of the
corresponding Rust result at the same precision. There are 95 exported C functions:
46 pairs of numeric/lookup entry points and three error/version helpers.
The library is not published.

## Build and link

From the repository root, with Rust and a C99 compiler installed:

```sh
cargo build --release -p ricemath-materials-optical-capi
```

This produces `target/release/libricemath_materials_optical_capi.a` and, on Linux,
`target/release/libricemath_materials_optical_capi.so`. Include
[`ricemath_materialsoptical.h`](../capi/include/ricemath_materialsoptical.h).
The following Linux commands build and run the same example two ways. The static
command names the archive explicitly; the shared command uses the library search
path and a runtime search path. Other platforms use their native shared library
suffix and linker options.

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm \
  -o target/example-static
target/example-static
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_materials_optical_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/example-shared
target/example-shared
```

The header comes from the export declarations in [`capi/src/lib.rs`](../capi/src/lib.rs).
Regenerate it with `python3 -I tools/gen_capi.py`; check it without writing with
`python3 -I tools/gen_capi.py --check`. Do not edit the generated header by hand.

## Names, arguments and ownership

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
module docs in [`src/`](../src/).

## Return codes and details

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

## Threads

There is no stored error state, last-error slot, or mutable library state. Calls
can run on separate threads with separate output and detail storage. Sharing
read-only input is permitted; callers must prevent concurrent writes to borrowed
input or output storage. Returned static names and version strings remain valid
while the library is loaded.

## Function table

Each paired row below names the unsuffixed C function. The same name with `_f32`
is a second exported function; replace `double` with `float` and use `_f32`
complex/formula structs. Material structs remain unchanged in both variants.
Arguments are listed in C order, with output arguments in their own column;
each paired function has a final `RmMaterialsopticalErrorDetail *detail`.
The Rust column uses paths within `ricemath_materials_optical`; Rust numeric
functions use the corresponding float type.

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

## Example

[`capi/examples/example.c`](../capi/examples/example.c) uses test coefficients,
calls five modules, and reports one failed call. It checks return codes before
reading outputs and demonstrates a nullable detail pointer. Double results use
`%.15g`; the `_f32` result uses `%.6g` after the C promotion to `double`.
The gate compiles both static and shared versions and compares their output with
the following block under the C locale.

<!-- expected output of capi/examples/example.c -->
```text
Sellmeier n=1.63299316185545
Conrady n=1.625
Drude eps=-1 + i 2
Group index=1.7
Photon energy f32=0.619921 eV
Failure code=257 kind=1 name=invalid_input position=0 field=lambda_um reason=must be finite and greater than 0
```
