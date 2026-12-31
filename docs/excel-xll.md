# Excel XLL

An Excel add-in for optical material calculations.

## Install

The XLL is an Excel add-in for 64-bit Excel for Windows only. It is not signed and it is not published. It has no 32-bit build, no Mac build and no web build.

### Build

Build the C library for the Rust target `x86_64-pc-windows-gnu`, then use `x86_64-w64-mingw32-gcc` with `-shared`. The output is `target/xll/ricemath_materialsoptical.xll`, a PE DLL with an `.xll` suffix. It exports `xlAutoOpen` and every UDF.

### Install and unblock

Do these steps by hand on your computer.

1. Copy `ricemath_materialsoptical.xll` to a trusted folder.
2. The add-in is never signed. If Windows marks the downloaded file, right-click it, choose Properties, tick Unblock and choose OK.
3. In Excel choose File > Options > Add-ins. In Manage choose Excel Add-ins, then Go, then Browse, and select the file.

Windows SmartScreen or Excel can show a warning for an unsigned add-in. The warning is expected. The build has no signing step and no certificate placeholder.

## Which route

- Office.js add-in (the main page, with every function in plain words: [docs/excel.md](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md)): runs in Excel on the web, on Mac and on Windows.
- XLL (this document): Windows desktop only. It needs no web server and it is faster on large sheets.

Both routes use the same names, `MATOPTICAL.<ID>`. Load only one of them in one Excel session.

## Functions

Each row is one user-defined function (UDF). The first column is the Excel name. The second column gives the arguments with their units. The third column is the C function of `capi/include/ricemath_materialsoptical.h` that the UDF calls. Arguments named `terms`, `c`, `table`, `oscillators` and `coefficients` are ranges, read row by row. A result with more than one value is one row of cells.

Enum numbers: the `formula` argument of `MATOPTICAL.EVALUATE` is a whole number from 1 to 9 (the formula number of the database layout). The `index` argument of `MATOPTICAL.MATERIAL` and `material` of `MATOPTICAL.REFRACTIVE_INDEX` are zero-based indexes of the 13 built-in records.

| Excel name | Arguments | C function |
| --- | --- | --- |
| `MATOPTICAL.VERSION` | No arguments; returns the loaded library version as text. | `rm_materialsoptical_version` |
| `MATOPTICAL.BRENDEL_BORMANN` | `omega`: Frequency, finite and greater than zero; all frequencies use one unit.; `omega_p`: Plasma frequency in that unit, finite and nonnegative.; `f0`: Dimensionless Drude strength, finite and nonnegative.; `gamma0`: Damping frequency in that unit, finite and nonnegative.; `oscillators`: Rows [f, wj, g, s]: finite strength; nonnegative resonance and damping; positive broadening, in the same unit. | `rm_materialsoptical_brendel_bormann` |
| `MATOPTICAL.CAUCHY` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; coefficient units match lambda. | `rm_materialsoptical_cauchy` |
| `MATOPTICAL.CONRADY` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `b`: Coefficient in wavelength units, finite.; `c`: Coefficient in wavelength units to power 3.5, finite. | `rm_materialsoptical_conrady` |
| `MATOPTICAL.HERZBERGER` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Six finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_herzberger` |
| `MATOPTICAL.CAUCHY_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; coefficient units match lambda. | `rm_materialsoptical_cauchy_derivatives` |
| `MATOPTICAL.CONRADY_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `b`: Coefficient in wavelength units, finite.; `c`: Coefficient in wavelength units to power 3.5, finite. | `rm_materialsoptical_conrady_derivatives` |
| `MATOPTICAL.HERZBERGER_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Six finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_herzberger_derivatives` |
| `MATOPTICAL.GROUP_INDEX` | `lambda`: Wavelength, finite and greater than zero.; `n`: Refractive index, dimensionless and finite.; `dn_dlambda`: Derivative dn/dlambda per wavelength unit, finite. | `rm_materialsoptical_group_index` |
| `MATOPTICAL.GROUP_VELOCITY_DISPERSION` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `d2n_dlambda2`: Second derivative d2n/dlambda2 per square micrometre, finite. | `rm_materialsoptical_group_velocity_dispersion` |
| `MATOPTICAL.DISPERSION_PARAMETER` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `d2n_dlambda2`: Second derivative d2n/dlambda2 per square micrometre, finite. | `rm_materialsoptical_dispersion_parameter` |
| `MATOPTICAL.ABBE_NUMBER` | `n_d`: Refractive index at the d line, dimensionless and finite.; `n_f`: Refractive index at the F line, dimensionless and finite.; `n_c`: Refractive index at the C line, dimensionless and finite; n_f must differ from n_c. | `rm_materialsoptical_abbe_number` |
| `MATOPTICAL.GAS` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, resonance], both finite; units match lambda. | `rm_materialsoptical_gas` |
| `MATOPTICAL.RETRO` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Four finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_retro` |
| `MATOPTICAL.EXOTIC` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Six finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_exotic` |
| `MATOPTICAL.GAS_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, resonance], both finite; units match lambda. | `rm_materialsoptical_gas_derivatives` |
| `MATOPTICAL.RETRO_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Four finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_retro_derivatives` |
| `MATOPTICAL.EXOTIC_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Six finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_exotic_derivatives` |
| `MATOPTICAL.PARSE_FORMULA` | `text`: Text of the entry, ASCII, up to 4096 characters. | `rm_materialsoptical_parse_formula` |
| `MATOPTICAL.PARSE_TABULATED` | `text`: Text of the table, ASCII, up to 4096 characters.; `out`: Row capacity, a whole number from 0 to 341. | `rm_materialsoptical_parse_tabulated` |
| `MATOPTICAL.NK_FROM_PERMITTIVITY` | `eps`: Two cells [re, im] of the relative permittivity, dimensionless and finite. | `rm_materialsoptical_nk_from_permittivity` |
| `MATOPTICAL.PERMITTIVITY_FROM_NK` | `n`: Refractive index, dimensionless and finite.; `k`: Extinction coefficient, dimensionless and finite. | `rm_materialsoptical_permittivity_from_nk` |
| `MATOPTICAL.ABSORPTION_COEFFICIENT` | `k`: Extinction coefficient, dimensionless and finite.; `lambda`: Wavelength, finite and greater than zero. | `rm_materialsoptical_absorption_coefficient` |
| `MATOPTICAL.PHOTON_ENERGY_EV` | `lambda_um`: Wavelength in micrometres, finite and greater than zero. | `rm_materialsoptical_photon_energy_ev` |
| `MATOPTICAL.WAVELENGTH_UM` | `energy_ev`: Photon energy in electronvolts, finite and greater than zero. | `rm_materialsoptical_wavelength_um` |
| `MATOPTICAL.EXTINCTION_COEFFICIENT` | `alpha`: Absorption coefficient per wavelength unit, finite.; `lambda`: Wavelength, finite and greater than zero. | `rm_materialsoptical_extinction_coefficient` |
| `MATOPTICAL.WAVENUMBER_PER_CM` | `lambda_um`: Wavelength in micrometres, finite and greater than zero. | `rm_materialsoptical_wavenumber_per_cm` |
| `MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM` | `wavenumber_per_cm`: Wavenumber in 1/cm, finite and greater than zero. | `rm_materialsoptical_wavelength_from_wavenumber_um` |
| `MATOPTICAL.FREQUENCY_THZ` | `lambda_um`: Wavelength in micrometres, finite and greater than zero. | `rm_materialsoptical_frequency_thz` |
| `MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM` | `frequency_thz`: Frequency in terahertz, finite and greater than zero. | `rm_materialsoptical_wavelength_from_frequency_um` |
| `MATOPTICAL.DRUDE` | `omega`: Frequency, finite and greater than zero; all frequencies use one unit.; `eps_inf`: High-frequency permittivity, dimensionless and finite.; `omega_p`: Plasma frequency in that unit, finite and nonnegative.; `gamma`: Damping frequency in that unit, finite and nonnegative. | `rm_materialsoptical_drude` |
| `MATOPTICAL.LORENTZ` | `omega`: Frequency, finite and greater than zero; all frequencies use one unit.; `eps_inf`: High-frequency permittivity, dimensionless and finite.; `oscillators`: Rows [strength, resonance, damping]: finite strength; nonnegative resonance and damping, in the same unit. | `rm_materialsoptical_lorentz` |
| `MATOPTICAL.DRUDE_LORENTZ` | `omega`: Frequency, finite and greater than zero; all frequencies use one unit.; `omega_p`: Plasma frequency in that unit, finite and nonnegative.; `f0`: Dimensionless Drude strength, finite and nonnegative.; `gamma0`: Damping frequency in that unit, finite and nonnegative.; `oscillators`: Rows [strength, resonance, damping]: finite strength; nonnegative resonance and damping, in the same unit. | `rm_materialsoptical_drude_lorentz` |
| `MATOPTICAL.TAUC_LORENTZ` | `energy`: Photon energy in electronvolts, finite and greater than zero.; `eps_inf`: High-frequency permittivity, dimensionless and finite.; `a`: Amplitude in electronvolts, finite and positive.; `e0`: Peak energy in electronvolts, finite and positive.; `c`: Broadening in electronvolts, finite and positive.; `eg`: Band gap in electronvolts, finite and nonnegative. | `rm_materialsoptical_tauc_lorentz` |
| `MATOPTICAL.POLYNOMIAL` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; coefficient units match lambda. | `rm_materialsoptical_polynomial` |
| `MATOPTICAL.FORMULA4` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Seventeen finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_formula4` |
| `MATOPTICAL.POLYNOMIAL_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [coefficient, exponent], both finite; coefficient units match lambda. | `rm_materialsoptical_polynomial_derivatives` |
| `MATOPTICAL.FORMULA4_DERIVATIVES` | `lambda`: Wavelength in micrometres, finite and greater than zero.; `c`: Seventeen finite coefficients, row by row, with units matching lambda in micrometres. | `rm_materialsoptical_formula4_derivatives` |
| `MATOPTICAL.SELLMEIER` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [strength, resonance squared], both finite; units match lambda squared. | `rm_materialsoptical_sellmeier` |
| `MATOPTICAL.SELLMEIER2` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [strength, resonance], both finite; units match lambda. | `rm_materialsoptical_sellmeier2` |
| `MATOPTICAL.SELLMEIER_DERIVATIVES` | `lambda`: Wavelength in the coefficient unit, finite and greater than zero.; `a`: Dimensionless constant coefficient, finite.; `terms`: Rows [strength, resonance squared], both finite; units match lambda squared. | `rm_materialsoptical_sellmeier_derivatives` |
| `MATOPTICAL.EVALUATE` | `formula`: Formula number, a whole number from 0 to 255.; `coefficients`: Finite coefficients, one per cell, row by row; units match lambda.; `lambda`: Wavelength in micrometres, finite and greater than zero. | `rm_materialsoptical_evaluate` |
| `MATOPTICAL.MATERIAL` | `index`: Zero-based material index, a whole number. | `rm_materialsoptical_material` |
| `MATOPTICAL.FIND` | `name`: Material name, ASCII. | `rm_materialsoptical_find` |
| `MATOPTICAL.REFRACTIVE_INDEX` | `material`: Zero-based material index, a whole number.; `lambda_um`: Wavelength in micrometres, finite and greater than zero. | `rm_materialsoptical_refractive_index` |
| `MATOPTICAL.INTERPOLATE_NK` | `lambda`: Wavelength in the table unit, finite and greater than zero.; `table`: Rows [wavelength, n, k], finite, with wavelength increasing. | `rm_materialsoptical_interpolate_nk` |
| `MATOPTICAL.KK_EPS1` | `energy`: Photon energy in electronvolts, finite and greater than zero.; `eps_inf`: High-frequency permittivity, dimensionless and finite.; `table`: Rows [energy in electronvolts, eps2], finite, with energy increasing. | `rm_materialsoptical_kk_eps1` |

## Errors

- `#NUM!`: the C function rejects an input or has no value (status kind 1 or 2 of the C library), or a range has the wrong number of cells.
- `#VALUE!`: any other error, for example a text where a number is needed.

## Uncertain functions

Beside each function that takes plain numbers, the XLL has a function with `_U` at the end of the name. The plain functions and their registration do not change: existing formulas keep working. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is a row of three cells for each output: value, std_dev, note. The note is empty, or has the text near_limit and the name of the input. An output that is not available has #N/A in the first two cells and the reason in the note cell. A refused call shows #NUM!, the error of the plain function for bad input. Each `_U` UDF calls the `_propagate` export of `capi/include/ricemath_materials_optical_uncertain.h` with no correlation matrix. The harness compares the rows with `tests/data/uncertain_reference.tsv`.

| Excel name | Arguments | C function |
| --- | --- | --- |
| `MATOPTICAL.CONRADY_U` | `lambda`, `a`, `b`, `c`, `lambda_sd`, `a_sd`, `b_sd`, `c_sd` | `rm_materials_optical_conrady_propagate` |
| `MATOPTICAL.CONRADY_DERIVATIVES_U` | `lambda`, `a`, `b`, `c`, `lambda_sd`, `a_sd`, `b_sd`, `c_sd` | `rm_materials_optical_conrady_derivatives_propagate` |
| `MATOPTICAL.GROUP_INDEX_U` | `lambda`, `n`, `dn_dlambda`, `lambda_sd`, `n_sd`, `dn_dlambda_sd` | `rm_materials_optical_group_index_propagate` |
| `MATOPTICAL.GROUP_VELOCITY_DISPERSION_U` | `lambda`, `d2n_dlambda2`, `lambda_sd`, `d2n_dlambda2_sd` | `rm_materials_optical_group_velocity_dispersion_propagate` |
| `MATOPTICAL.DISPERSION_PARAMETER_U` | `lambda`, `d2n_dlambda2`, `lambda_sd`, `d2n_dlambda2_sd` | `rm_materials_optical_dispersion_parameter_propagate` |
| `MATOPTICAL.ABBE_NUMBER_U` | `n_d`, `n_f`, `n_c`, `n_d_sd`, `n_f_sd`, `n_c_sd` | `rm_materials_optical_abbe_number_propagate` |
| `MATOPTICAL.PERMITTIVITY_FROM_NK_U` | `n`, `k`, `n_sd`, `k_sd` | `rm_materials_optical_permittivity_from_nk_propagate` |
| `MATOPTICAL.ABSORPTION_COEFFICIENT_U` | `k`, `lambda`, `k_sd`, `lambda_sd` | `rm_materials_optical_absorption_coefficient_propagate` |
| `MATOPTICAL.PHOTON_ENERGY_EV_U` | `lambda_um`, `lambda_um_sd` | `rm_materials_optical_photon_energy_ev_propagate` |
| `MATOPTICAL.WAVELENGTH_UM_U` | `energy_ev`, `energy_ev_sd` | `rm_materials_optical_wavelength_um_propagate` |
| `MATOPTICAL.EXTINCTION_COEFFICIENT_U` | `alpha`, `lambda`, `alpha_sd`, `lambda_sd` | `rm_materials_optical_extinction_coefficient_propagate` |
| `MATOPTICAL.WAVENUMBER_PER_CM_U` | `lambda_um`, `lambda_um_sd` | `rm_materials_optical_wavenumber_per_cm_propagate` |
| `MATOPTICAL.WAVELENGTH_FROM_WAVENUMBER_UM_U` | `wavenumber_per_cm`, `wavenumber_per_cm_sd` | `rm_materials_optical_wavelength_from_wavenumber_um_propagate` |
| `MATOPTICAL.FREQUENCY_THZ_U` | `lambda_um`, `lambda_um_sd` | `rm_materials_optical_frequency_thz_propagate` |
| `MATOPTICAL.WAVELENGTH_FROM_FREQUENCY_UM_U` | `frequency_thz`, `frequency_thz_sd` | `rm_materials_optical_wavelength_from_frequency_um_propagate` |
| `MATOPTICAL.DRUDE_U` | `omega`, `eps_inf`, `omega_p`, `gamma`, `omega_sd`, `eps_inf_sd`, `omega_p_sd`, `gamma_sd` | `rm_materials_optical_drude_propagate` |
| `MATOPTICAL.TAUC_LORENTZ_U` | `energy`, `eps_inf`, `a`, `e0`, `c`, `eg`, `energy_sd`, `eps_inf_sd`, `a_sd`, `e0_sd`, `c_sd`, `eg_sd` | `rm_materials_optical_tauc_lorentz_propagate` |
| `MATOPTICAL.REFRACTIVE_INDEX_U` | `material`, `lambda_um`, `lambda_um_sd` | `rm_materials_optical_refractive_index_propagate` |

## Example

These results use 12 significant digits. The last line is an error case.

<!-- expected output of the XLL harness example -->
```text
=MATOPTICAL.CONRADY(0.55,1.5,0.01,0.001) -> 1.52628639955
=MATOPTICAL.PHOTON_ENERGY_EV(0.55) -> 2.25425815333
=MATOPTICAL.GROUP_INDEX(0.55,1.5,-0.1) -> 1.555
=MATOPTICAL.CONRADY(-1,1.5,0.01,0.001) -> #NUM!
```

## Technical notes

### Build checks

The gate builds the XLL with the commands of `tools/gate.sh` (steps "XLL: ..."): the C library for the Rust target `x86_64-pc-windows-gnu`, then `x86_64-w64-mingw32-gcc` with `-shared`. The output is `target/xll/ricemath_materialsoptical.xll`. It needs mingw-w64, the Rust windows-gnu target and, for the harness, wine.

### The declarations

The XLL does not use a Microsoft SDK file. `excel-xll/src/xll_abi.h` holds our own declarations of the few Excel C API facts that the XLL needs. The text is written from the public reference. No SDK file is in the tree or fetched. This choice keeps the licence of the declarations clear: they are our own text under the licence of this repository. Static assertions pin the layout of `XLOPER12` (32 bytes, `xltype` at offset 24), so a wrong declaration fails the build.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow` and more, as in `XLL_FLAGS` of `tools/gate.sh`.
- `clang-tidy` with `excel-xll/.clang-tidy`, and `cppcheck` with `--platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. It loads the XLL, checks the registration, calls UDFs, replays the fixture rows and checks this document.
- The wine prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`, which disables the Mono and Gecko prompts.
- The exception syntax of the lint tools is a line comment `// NOLINT(<check>): <reason>`. There is no `#[allow]` and no `# noqa`.
- The harness compares the example above and the list of ids in this document with the XLL. It prints the first line that differs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.
