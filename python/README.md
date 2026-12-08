# pyrmathmaterialsoptical

This package calculates the refractive index and the complex permittivity of optical materials.
It is for Python users in optics, photonics and thin-film work.
It has dispersion models (Sellmeier, Cauchy, Conrady, Herzberger, gas, polynomial and formula 4).
It also has permittivity models (Drude, Lorentz, Drude-Lorentz, Tauc-Lorentz and Brendel-Bormann).
The formulas follow the refractiveindex.info formula set and are checked against 200-bit mpmath values.

## Install

```sh
pip install pyrmathmaterialsoptical
```

- Python: 3.11 and later (one `cp311-abi3` wheel for each platform).
- Platforms: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows x64.
- The wheel has no runtime dependency. It holds the compiled library, so you need no compiler.

For more information, read the [install guide](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathmaterialsoptical as optical

silica = optical.find("fused_silica")
print(silica.name, silica.range_um)
print(f"n(0.5876 um) = {optical.refractive_index(silica, 0.5876):.6f}")
print(f"photon energy = {optical.photon_energy_ev(0.5876):.4f} eV")
try:
    optical.refractive_index(silica, -1.0)
except optical.InvalidInputError as error:
    print("InvalidInputError:", error.name, error.reason)
```

Output:

```text
fused_silica (0.21, 6.7)
n(0.5876 um) = 1.458462
photon energy = 2.1100 eV
InvalidInputError: lambda_um must be inside the material wavelength range
```

## What you can calculate

Each function below also has an `_f32` form that calculates in 32-bit floats.

- Refractive index models: `sellmeier`, `sellmeier2`, `cauchy`, `conrady`, `herzberger`, `gas`,
  `retro`, `exotic`, `polynomial`, `formula4`.
- Derivatives (n, dn/dλ, d²n/dλ²): `sellmeier_derivatives`, `cauchy_derivatives`,
  `conrady_derivatives`, `herzberger_derivatives`, `gas_derivatives`, `retro_derivatives`,
  `exotic_derivatives`, `polynomial_derivatives`, `formula4_derivatives`.
- Dispersion quantities: `group_index`, `group_velocity_dispersion`, `dispersion_parameter`,
  `abbe_number`.
- Complex permittivity models: `drude`, `lorentz`, `drude_lorentz`, `tauc_lorentz`,
  `brendel_bormann`.
- Conversions: `nk_from_permittivity`, `permittivity_from_nk`, `absorption_coefficient`,
  `extinction_coefficient`, `photon_energy_ev`, `wavelength_um`, `wavenumber_per_cm`,
  `wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um`.
- Built-in materials (13 records): `material`, `find`, `refractive_index`.
- Data files and tables: `parse_formula`, `parse_tabulated`, `evaluate`, `interpolate_nk`,
  `kk_eps1`.

Wavelengths use the unit of the coefficients (micrometres for the built-in records).
Photon energies use eV. Frequencies use THz. Wavenumbers use inverse centimetres.
The full table is in the
[Python document](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/python.md).

## Errors and number types

All calculation errors are subclasses of `MaterialsOpticalError`:

| Exception | Error kind | Also a subclass of |
|---|---|---|
| `InvalidInputError` | `INVALID_INPUT` (1) | `ValueError` |
| `NoValueError` | `NO_VALUE` (2) | `ArithmeticError` |
| `NullPointerError` | `NULL_POINTER` (3) | `Exception` |
| `PanicError` | `PANIC` (4) | `Exception` |
| `UnknownError` | `UNKNOWN_ERROR` (5) | `Exception` |

`LibraryNotFoundError` is a subclass of `OSError`.
The package raises it at import when the native library file is missing.
An error has the attributes `status`, `kind` (`ErrorKind`), `kind_name`, `name`, `reason` and `position`.

Functions without a suffix calculate in f64 and return Python `float` values.
Functions with `_f32` round the numeric inputs to f32.
They return Python floats that hold the f32 results exactly.
Coefficient rows (`terms`, `oscillators`, `table`) are Python sequences of rows.
Text arguments are Python `str` values.
Results are `float`, `tuple[float, float, float]`, or the frozen types `Complex`, `FormulaEntry` and `MaterialRecord`.

## Accuracy

Each function is checked against fixtures with 200-bit mpmath values, a second form, and NumPy and SciPy calculations.
A float result passes when `|y - o| <= k * (eps * scale + tiny)`, with a scale and a bound for each row.
At the same precision, the Python results have the same bits as the Rust core.
The [validation report](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/validation-report.json)
gives the worst error for each function and type.
These checks compare the code with the formulas.
They do not show the experimental accuracy of a material fit.

## Rust core

The package calls the Rust crate
[`ricemath-materials-optical`](https://crates.io/crates/ricemath-materials-optical).
It contains no optical formulas of its own.

## Licence

`MIT OR Apache-2.0`
