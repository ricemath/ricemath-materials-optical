# Python

## Status

The `pyrmathmaterialsoptical` package in `python/` is built as platform wheels
(`py3-none-<platform>`) that hold the C library of `capi/` in `pyrmathmaterialsoptical/_lib/`.
It uses the Python standard library only at run time; the tests use pytest. From a
checkout, the native C library must be built separately.

## Install

```sh
pip install pyrmathmaterialsoptical
```

```python
import pyrmathmaterialsoptical
```

- Python: 3.11 and later (one `cp311-abi3` wheel for each platform).
- Platforms: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows x64.
- The wheel has no runtime dependency.

The wheel finds its own library: no environment variable is needed. maturin builds the wheel
(`python/pyproject.toml`). The wheel uses the compiled pyo3 module `pyrmathmaterialsoptical._native_pyo3`
(stable ABI, one `cp311-abi3` wheel per platform for Python 3.11 and later). The wheel also holds the
ctypes layer and its C library in `_lib/`. The package uses the pyo3 module only when the module has
every function of the ctypes layer. Otherwise it uses the ctypes layer (`pyrmathmaterialsoptical.BACKEND`
names the layer).

### Build from source

To build a wheel from a checkout (Rust, cargo and maturin required), copy the C library into the
package first:

```sh
cargo build --release --locked -p ricemath-materials-optical-capi
mkdir -p python/pyrmathmaterialsoptical/_lib
cp target/release/libricemath_materials_optical_capi.so python/pyrmathmaterialsoptical/_lib/
python3 -m pip wheel --no-deps -w target/wheels python
```

### Call overhead: ctypes and pyo3

A ctypes call converts each argument in Python and goes through libffi. A pyo3 call converts the
arguments in compiled code and calls the Rust core directly. For short scalar functions most of the
time is call overhead, so the pyo3 call is faster. For long coefficient lists the core computation
takes most of the time. The measured numbers are in the commit message of the maturin switch.

## Why ctypes

The package uses `ctypes.CDLL` to call the existing C ABI. It contains no optical
formulas and needs no Python extension compiler or additional runtime package.
Both precisions use the same Rust implementation as the C library.

## Setup

From the repository root, build the shared C library and run the example:

```sh
cargo build --release -p ricemath-materials-optical-capi
PYTHONPATH=python python3 python/examples/example.py
```

The library is searched in this order: the path in `RICEMATH_MATERIALS_OPTICAL_LIB`,
then `_lib/` next to `_native.py` (the installed wheel), then the repository build
`target/release/libricemath_materials_optical_capi.so` on Linux, with `.dylib` on macOS
and `ricemath_materials_optical_capi.dll` on Windows. To use another build, set
`RICEMATH_MATERIALS_OPTICAL_LIB` to its shared library path before importing the
package. An explicit path takes precedence over every other location:

```sh
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
PYTHONPATH=python python3 python/examples/example.py
```

Keep `PYTHONPATH=python` when running from this checkout, or put the absolute
`python/` directory on `PYTHONPATH` when running elsewhere. Import failure raises
`LibraryNotFoundError` if the selected file is missing; loading an incompatible
native library can raise `OSError` or `AttributeError`.

## API

Import the package as `import pyrmathmaterialsoptical as api`. The table lists
every name in `api.__all__`. Calls accept positional or keyword arguments;
`lambda_` is the Python spelling of the C argument `lambda`. The native library
version is available as `api.__version__`.

Unsuffixed calls use f64; `_f32` calls round numeric inputs to f32 and return
Python floats representing the f32 results exactly. Lookup records use f64
coefficients in both variants. Rows such as `terms`, `oscillators` and `table`
are Python sequences of rows, and fixed coefficient arrays require their exact
length. Text is a Python `str`, encoded as UTF-8 for the call.

Wavelengths use the coefficients' unit (micrometres for built-in records).
Photon energies use eV, named frequency conversions use THz and wavenumber
conversions use inverse centimetres. Oscillator frequencies share one unit per
call. See [the C API](c-api.md) for input rules, units and status encoding.

| `NearLimitWarning` | (none: Python only) | `UserWarning` subclass |
| `UnavailableError` | (none: Python only) | `ArithmeticError` subclass |
| Python function | C function | Result |
|---|---|---|
| `brendel_bormann`(omega, omega_p, f0, gamma0, oscillators) | `rm_materialsoptical_brendel_bormann` | `Complex` |
| `brendel_bormann_f32`(omega, omega_p, f0, gamma0, oscillators) | `rm_materialsoptical_brendel_bormann_f32` | `Complex` |
| `cauchy`(lambda_, a, terms) | `rm_materialsoptical_cauchy` | `float` |
| `cauchy_f32`(lambda_, a, terms) | `rm_materialsoptical_cauchy_f32` | `float` |
| `conrady`(lambda_, a, b, c) | `rm_materialsoptical_conrady` | `float` |
| `conrady_f32`(lambda_, a, b, c) | `rm_materialsoptical_conrady_f32` | `float` |
| `herzberger`(lambda_, c) | `rm_materialsoptical_herzberger` | `float` |
| `herzberger_f32`(lambda_, c) | `rm_materialsoptical_herzberger_f32` | `float` |
| `cauchy_derivatives`(lambda_, a, terms) | `rm_materialsoptical_cauchy_derivatives` | `tuple[float, float, float]` |
| `cauchy_derivatives_f32`(lambda_, a, terms) | `rm_materialsoptical_cauchy_derivatives_f32` | `tuple[float, float, float]` |
| `conrady_derivatives`(lambda_, a, b, c) | `rm_materialsoptical_conrady_derivatives` | `tuple[float, float, float]` |
| `conrady_derivatives_f32`(lambda_, a, b, c) | `rm_materialsoptical_conrady_derivatives_f32` | `tuple[float, float, float]` |
| `herzberger_derivatives`(lambda_, c) | `rm_materialsoptical_herzberger_derivatives` | `tuple[float, float, float]` |
| `herzberger_derivatives_f32`(lambda_, c) | `rm_materialsoptical_herzberger_derivatives_f32` | `tuple[float, float, float]` |
| `group_index`(lambda_, n, dn_dlambda) | `rm_materialsoptical_group_index` | `float` |
| `group_index_f32`(lambda_, n, dn_dlambda) | `rm_materialsoptical_group_index_f32` | `float` |
| `group_velocity_dispersion`(lambda_, d2n_dlambda2) | `rm_materialsoptical_group_velocity_dispersion` | `float` |
| `group_velocity_dispersion_f32`(lambda_, d2n_dlambda2) | `rm_materialsoptical_group_velocity_dispersion_f32` | `float` |
| `dispersion_parameter`(lambda_, d2n_dlambda2) | `rm_materialsoptical_dispersion_parameter` | `float` |
| `dispersion_parameter_f32`(lambda_, d2n_dlambda2) | `rm_materialsoptical_dispersion_parameter_f32` | `float` |
| `abbe_number`(n_d, n_f, n_c) | `rm_materialsoptical_abbe_number` | `float` |
| `abbe_number_f32`(n_d, n_f, n_c) | `rm_materialsoptical_abbe_number_f32` | `float` |
| `gas`(lambda_, a, terms) | `rm_materialsoptical_gas` | `float` |
| `gas_f32`(lambda_, a, terms) | `rm_materialsoptical_gas_f32` | `float` |
| `retro`(lambda_, c) | `rm_materialsoptical_retro` | `float` |
| `retro_f32`(lambda_, c) | `rm_materialsoptical_retro_f32` | `float` |
| `exotic`(lambda_, c) | `rm_materialsoptical_exotic` | `float` |
| `exotic_f32`(lambda_, c) | `rm_materialsoptical_exotic_f32` | `float` |
| `gas_derivatives`(lambda_, a, terms) | `rm_materialsoptical_gas_derivatives` | `tuple[float, float, float]` |
| `gas_derivatives_f32`(lambda_, a, terms) | `rm_materialsoptical_gas_derivatives_f32` | `tuple[float, float, float]` |
| `retro_derivatives`(lambda_, c) | `rm_materialsoptical_retro_derivatives` | `tuple[float, float, float]` |
| `retro_derivatives_f32`(lambda_, c) | `rm_materialsoptical_retro_derivatives_f32` | `tuple[float, float, float]` |
| `exotic_derivatives`(lambda_, c) | `rm_materialsoptical_exotic_derivatives` | `tuple[float, float, float]` |
| `exotic_derivatives_f32`(lambda_, c) | `rm_materialsoptical_exotic_derivatives_f32` | `tuple[float, float, float]` |
| `parse_formula`(text) | `rm_materialsoptical_parse_formula` | `FormulaEntry` |
| `parse_formula_f32`(text) | `rm_materialsoptical_parse_formula_f32` | `FormulaEntry` |
| `parse_tabulated`(text, out) | `rm_materialsoptical_parse_tabulated` | `int (rows written)` |
| `parse_tabulated_f32`(text, out) | `rm_materialsoptical_parse_tabulated_f32` | `int (rows written)` |
| `nk_from_permittivity`(eps) | `rm_materialsoptical_nk_from_permittivity` | `Complex` |
| `nk_from_permittivity_f32`(eps) | `rm_materialsoptical_nk_from_permittivity_f32` | `Complex` |
| `permittivity_from_nk`(n, k) | `rm_materialsoptical_permittivity_from_nk` | `Complex` |
| `permittivity_from_nk_f32`(n, k) | `rm_materialsoptical_permittivity_from_nk_f32` | `Complex` |
| `absorption_coefficient`(k, lambda_) | `rm_materialsoptical_absorption_coefficient` | `float` |
| `absorption_coefficient_f32`(k, lambda_) | `rm_materialsoptical_absorption_coefficient_f32` | `float` |
| `photon_energy_ev`(lambda_um) | `rm_materialsoptical_photon_energy_ev` | `float` |
| `photon_energy_ev_f32`(lambda_um) | `rm_materialsoptical_photon_energy_ev_f32` | `float` |
| `wavelength_um`(energy_ev) | `rm_materialsoptical_wavelength_um` | `float` |
| `wavelength_um_f32`(energy_ev) | `rm_materialsoptical_wavelength_um_f32` | `float` |
| `extinction_coefficient`(alpha, lambda_) | `rm_materialsoptical_extinction_coefficient` | `float` |
| `extinction_coefficient_f32`(alpha, lambda_) | `rm_materialsoptical_extinction_coefficient_f32` | `float` |
| `wavenumber_per_cm`(lambda_um) | `rm_materialsoptical_wavenumber_per_cm` | `float` |
| `wavenumber_per_cm_f32`(lambda_um) | `rm_materialsoptical_wavenumber_per_cm_f32` | `float` |
| `wavelength_from_wavenumber_um`(wavenumber_per_cm) | `rm_materialsoptical_wavelength_from_wavenumber_um` | `float` |
| `wavelength_from_wavenumber_um_f32`(wavenumber_per_cm) | `rm_materialsoptical_wavelength_from_wavenumber_um_f32` | `float` |
| `frequency_thz`(lambda_um) | `rm_materialsoptical_frequency_thz` | `float` |
| `frequency_thz_f32`(lambda_um) | `rm_materialsoptical_frequency_thz_f32` | `float` |
| `wavelength_from_frequency_um`(frequency_thz) | `rm_materialsoptical_wavelength_from_frequency_um` | `float` |
| `wavelength_from_frequency_um_f32`(frequency_thz) | `rm_materialsoptical_wavelength_from_frequency_um_f32` | `float` |
| `drude`(omega, eps_inf, omega_p, gamma) | `rm_materialsoptical_drude` | `Complex` |
| `drude_f32`(omega, eps_inf, omega_p, gamma) | `rm_materialsoptical_drude_f32` | `Complex` |
| `tauc_lorentz`(energy, eps_inf, a, e0, c, eg) | `rm_materialsoptical_tauc_lorentz` | `Complex` |
| `tauc_lorentz_f32`(energy, eps_inf, a, e0, c, eg) | `rm_materialsoptical_tauc_lorentz_f32` | `Complex` |
| `lorentz`(omega, eps_inf, oscillators) | `rm_materialsoptical_lorentz` | `Complex` |
| `lorentz_f32`(omega, eps_inf, oscillators) | `rm_materialsoptical_lorentz_f32` | `Complex` |
| `drude_lorentz`(omega, omega_p, f0, gamma0, oscillators) | `rm_materialsoptical_drude_lorentz` | `Complex` |
| `drude_lorentz_f32`(omega, omega_p, f0, gamma0, oscillators) | `rm_materialsoptical_drude_lorentz_f32` | `Complex` |
| `polynomial`(lambda_, a, terms) | `rm_materialsoptical_polynomial` | `float` |
| `polynomial_f32`(lambda_, a, terms) | `rm_materialsoptical_polynomial_f32` | `float` |
| `polynomial_derivatives`(lambda_, a, terms) | `rm_materialsoptical_polynomial_derivatives` | `tuple[float, float, float]` |
| `polynomial_derivatives_f32`(lambda_, a, terms) | `rm_materialsoptical_polynomial_derivatives_f32` | `tuple[float, float, float]` |
| `sellmeier`(lambda_, a, terms) | `rm_materialsoptical_sellmeier` | `float` |
| `sellmeier_f32`(lambda_, a, terms) | `rm_materialsoptical_sellmeier_f32` | `float` |
| `sellmeier2`(lambda_, a, terms) | `rm_materialsoptical_sellmeier2` | `float` |
| `sellmeier2_f32`(lambda_, a, terms) | `rm_materialsoptical_sellmeier2_f32` | `float` |
| `sellmeier_derivatives`(lambda_, a, terms) | `rm_materialsoptical_sellmeier_derivatives` | `tuple[float, float, float]` |
| `sellmeier_derivatives_f32`(lambda_, a, terms) | `rm_materialsoptical_sellmeier_derivatives_f32` | `tuple[float, float, float]` |
| `formula4`(lambda_, c) | `rm_materialsoptical_formula4` | `float` |
| `formula4_f32`(lambda_, c) | `rm_materialsoptical_formula4_f32` | `float` |
| `formula4_derivatives`(lambda_, c) | `rm_materialsoptical_formula4_derivatives` | `tuple[float, float, float]` |
| `formula4_derivatives_f32`(lambda_, c) | `rm_materialsoptical_formula4_derivatives_f32` | `tuple[float, float, float]` |
| `evaluate`(formula, coefficients, lambda_) | `rm_materialsoptical_evaluate` | `float` |
| `evaluate_f32`(formula, coefficients, lambda_) | `rm_materialsoptical_evaluate_f32` | `float` |
| `material`(index) | `rm_materialsoptical_material` | `MaterialRecord or None` |
| `material_f32`(index) | `rm_materialsoptical_material_f32` | `MaterialRecord or None` |
| `find`(name) | `rm_materialsoptical_find` | `MaterialRecord or None` |
| `find_f32`(name) | `rm_materialsoptical_find_f32` | `MaterialRecord or None` |
| `refractive_index`(material, lambda_um) | `rm_materialsoptical_refractive_index` | `float` |
| `refractive_index_f32`(material, lambda_um) | `rm_materialsoptical_refractive_index_f32` | `float` |
| `interpolate_nk`(lambda_, table) | `rm_materialsoptical_interpolate_nk` | `Complex` |
| `interpolate_nk_f32`(lambda_, table) | `rm_materialsoptical_interpolate_nk_f32` | `Complex` |
| `kk_eps1`(energy, eps_inf, table) | `rm_materialsoptical_kk_eps1` | `float` |
| `kk_eps1_f32`(energy, eps_inf, table) | `rm_materialsoptical_kk_eps1_f32` | `float` |

`parse_tabulated(text, out)` uses the length of the mutable list `out` as capacity.
On success it replaces the first returned-count entries with `(lambda, n, k)`
tuples; entries after that prefix stay unchanged. On failure Python leaves the
list unchanged. Unknown indices or names in `material` and `find` return `None`.
`refractive_index` takes a `MaterialRecord`, rather than a material index.

| Public type | C counterpart | Fields or meaning |
|---|---|---|
| `Complex` | `RmMaterialsopticalComplex` / `_f32` | Frozen `re`, `im` floats; also accepted by `nk_from_permittivity` |
| `FormulaEntry` | `RmMaterialsopticalFormulaEntry` / `_f32` | Frozen `formula`, `range_um`, 17 `coefficients`, `count`, `references` |
| `MaterialRecord` | `RmMaterialsopticalMaterial` | Frozen `name`, `formula`, `coefficients`, `range_um`, `references` |
| `ErrorKind` | Error kind constants | IntEnum: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` |

Records copy native strings and coefficients into Python values. No borrowed
native pointer is exposed; callers do not free native memory.

| Public exception | C kind / origin | Python base in addition to `MaterialsOpticalError` |
|---|---|---|
| `MaterialsOpticalError` | All nonzero C statuses | `Exception` |
| `InvalidInputError` | `INVALID_INPUT` (1) | `ValueError` |
| `NoValueError` | `NO_VALUE` (2) | `ArithmeticError` |
| `NullPointerError` | `NULL_POINTER` (3) | `Exception` |
| `PanicError` | `PANIC` (4) | `Exception` |
| `UnknownError` | `UNKNOWN_ERROR` (5) | `Exception` |
| `LibraryNotFoundError` | Selected library file missing at import | `OSError`; independent of `MaterialsOpticalError` |

A C failure has `status` (the full code), `kind` (`ErrorKind`), `kind_name`,
`name` (the C detail's field name), `reason`, and `position` (zero-based C argument
position, or `None` when unpositioned). `expected`, `found`, `index`,
`expected_value` and `found_value` exist only when the corresponding C presence
bit is set. Catch `MaterialsOpticalError` for all C failures, or a specific class
as in the example. Python argument binding and sequence conversion can also
raise ordinary Python exceptions before a C call.

## Threads

The C library has no state, and each Python call creates its own output buffers
and error detail struct. `ctypes.CDLL` releases the Python lock during native
calls. Independent calls may therefore run concurrently. Give each call its own
mutable output list, and do not mutate argument sequences while a call uses them.
`python/tests/test_threads.py` uses eight workers to replay every Rust result row
four times, comparing result bits and error class, status and name with serial
calls. Its time limit is 20 seconds.

## Equal bits

The wrappers copy inputs and outputs without recomputing formulas. At matching
precision, numeric results retain the Rust core's bits, including signed zero.
`python/tests/test_replay.py` replays every `R` row from the file named by
`RICEMATH_MATERIALS_OPTICAL_RESULTS`, comparing packed float bits and error
statuses and names. The gate creates that file by running the Rust
`fixture_results` example over the generated fixtures. The thread test uses
those same arguments with fresh buffers. These checks cover fixture inputs;
they do not claim that f32 results equal f64 results.

## Uncertain values

Plain calls are as described above and do not change. A caller class with `nominal`
and `std_dev` attributes is read by `_uncertain.py` after the plain path rejects an
argument. The R package does the same in `r/R/uncertain.R`.

| Plain call | Call with a measured input |
|---|---|
| `group_index(0.8, 1.5, -0.1)` | `group_index(wavelength, 1.5, -0.1)` |

The plain call does not change. The second form gives `value + sum(g * (x - x.nominal))`
in the caller's own types, where `g` are the slopes from C.

## Example

[`python/examples/example.py`](../python/examples/example.py) uses test
coefficients and prints the same calculations and failed call as
[`capi/examples/example.c`](../capi/examples/example.c). It uses `.15g` for f64
and `.6g` for f32, matching the C example's formats.
`python/tests/test_example.py` runs it in a subprocess, compares its stdout with
the nonempty block below, and compares that block with the C document's block.
It also checks that the API tables name every export and required sections exist.
The gate runs these tests with the rest of `python/tests/`.

<!-- expected output of python/examples/example.py -->
```text
Sellmeier n=1.63299316185545
Conrady n=1.625
Drude eps=-1 + i 2
Group index=1.7
Photon energy f32=0.619921 eV
Failure code=257 kind=1 name=invalid_input position=0 field=lambda_um reason=must be finite and greater than 0
```
