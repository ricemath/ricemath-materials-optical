# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI: no import, no
wasm-bindgen. It has no formula of its own. It calls the Rust core, and it uses the error codes and
the detail record of the C library `capi/`.

## Install from npm

```sh
npm install @ricemath/materials-optical@0.1.2
```

If the registry does not have this version, build it from the source:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
```

The package needs Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/materials-optical.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module, call exports, calls of 19 functions (function numbers 0 to 18), this document | done |
| 2 | The other calls (function numbers 19 to 45) | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | Final document and example | done |

## Module ABI

All lists are `f64` values in the linear memory of the module. The `f32` call rounds each float
argument to `f32` and gives the result in `f64` slots. An integer wider than 53 bits travels as its
bit pattern in an `f64` slot (`f64::from_bits`); the wrapper gives a `BigInt` for it.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_materialsoptical_wasm_args(count) -> u32` | Make room for `count` argument values, return their address (0 above 16777216 values). |
| `rm_materialsoptical_wasm_call(function) -> i32` | Call function number `function` in `f64`. Return the status. |
| `rm_materialsoptical_wasm_call_f32(function) -> i32` | The same, with float arguments rounded to `f32`. |
| `rm_materialsoptical_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_materialsoptical_wasm_result_len() -> u32` | Number of result values. |
| `rm_materialsoptical_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_materialsoptical_wasm_function_count() -> u32` | Number of function numbers (46). |
| `rm_materialsoptical_wasm_function_name(function) -> u32` | Address of the nul-terminated name, 0 if unknown. |
| `rm_materialsoptical_wasm_status_name(status) -> u32` | Address of the nul-terminated status name. |
| `rm_materialsoptical_wasm_version() -> u32` | Address of the nul-terminated version text. |

### Call order

1. Call `args(count)`, and write the `count` argument values at the returned address.
2. Call `call` or `call_f32` with the function number.
3. Read the status. At status 0, read `result_len` values at `result_ptr`. At another status the
   result list is empty and `error_ptr` gives the detail record.

The addresses are valid until the next call of `args`, `call` or `call_f32`. Writing to the memory
can move it: read `memory.buffer` again after each call.

### Record layout

The detail record is `RmMaterialsopticalErrorDetail` of the C library (`docs/c-api.md`): `code`
(`i32`), `set` (`u32`), `expected`, `found`, `index` (`u64`), `expected_value`, `found_value`
(`f64`), `field` (32 bytes), `reason` (128 bytes). For status 100 only `code` and `reason` are set.

### Status codes

| Status | Name | Meaning |
| --- | --- | --- |
| 0 | `ok` | The call gave a result. |
| 1, 2, 5 and the codes with a position in the upper bits | `invalid_input`, `no_value`, `unknown_error` | The code of the core error, as in the C library. |
| 100 | `bad_call` | Wrong argument count, unknown function number, or a list above 16777216 values. |

### Function numbers

The number is the order of the export lines of `capi/src/lib.rs`. A "terms list" is the rest of the
argument list as rows of two values; a text is one byte per value.

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `brendel_bormann` | omega, omega_p, f0, gamma0, then rows of four oscillator values | re, im |
| 1 | `cauchy` | lambda, a, terms list | n |
| 2 | `conrady` | lambda, a, b, c | n |
| 3 | `herzberger` | lambda, six coefficients | n |
| 4 | `cauchy_derivatives` | lambda, a, terms list | n, dn, d2n |
| 5 | `conrady_derivatives` | lambda, a, b, c | n, dn, d2n |
| 6 | `herzberger_derivatives` | lambda, six coefficients | n, dn, d2n |
| 7 | `group_index` | lambda, n, dn_dlambda | group index |
| 8 | `group_velocity_dispersion` | lambda, d2n_dlambda2 | value |
| 9 | `dispersion_parameter` | lambda, d2n_dlambda2 | value |
| 10 | `abbe_number` | n_d, n_f, n_c | value |
| 11 | `gas` | lambda, a, terms list `[b, c]` | n |
| 12 | `retro` | lambda, four coefficients | n |
| 13 | `exotic` | lambda, six coefficients | n |
| 14 | `gas_derivatives` | lambda, a, terms list | n, dn, d2n |
| 15 | `retro_derivatives` | lambda, four coefficients | n, dn, d2n |
| 16 | `exotic_derivatives` | lambda, six coefficients | n, dn, d2n |
| 17 | `parse_formula` | text bytes | formula, range (2), coefficients (17), count, reference bytes |
| 18 | `parse_tabulated` | row capacity, then text bytes | count, then count rows of three values |
| 19 | `nk_from_permittivity` | eps.re, eps.im | n, k |
| 20 | `permittivity_from_nk` | n, k | re, im |
| 21 | `absorption_coefficient` | k, lambda | alpha |
| 22 | `photon_energy_ev` | lambda_um | energy_ev |
| 23 | `wavelength_um` | energy_ev | lambda_um |
| 24 | `extinction_coefficient` | alpha, lambda | k |
| 25 | `wavenumber_per_cm` | lambda_um | wavenumber_per_cm |
| 26 | `wavelength_from_wavenumber_um` | wavenumber_per_cm | lambda_um |
| 27 | `frequency_thz` | lambda_um | frequency_thz |
| 28 | `wavelength_from_frequency_um` | frequency_thz | lambda_um |
| 29 | `drude` | omega, eps_inf, omega_p, gamma | re, im |
| 30 | `tauc_lorentz` | energy, eps_inf, a, e0, c, eg | re, im |
| 31 | `lorentz` | omega, eps_inf, then oscillator triples `[a, omega, gamma]` | re, im |
| 32 | `drude_lorentz` | omega, omega_p, f0, gamma0, then oscillator triples `[f, omega, gamma]` | re, im |
| 33 | `polynomial` | lambda, a, terms list `[b, power]` | n |
| 34 | `polynomial_derivatives` | lambda, a, terms list `[b, power]` | n, dn, d2n |
| 35 | `sellmeier` | lambda, a, terms list `[b, c]` | n |
| 36 | `sellmeier2` | lambda, a, terms list `[b, c]` | n |
| 37 | `sellmeier_derivatives` | lambda, a, terms list `[b, c]` | n, dn, d2n |
| 38 | `formula4` | lambda, 17 coefficients | n |
| 39 | `formula4_derivatives` | lambda, 17 coefficients | n, dn, d2n |
| 40 | `evaluate` | formula number, lambda, then coefficients | n |
| 41 | `material` | index | optional material record (below) |
| 42 | `find` | name bytes | optional material record (below) |
| 43 | `refractive_index` | material index, lambda_um | n |
| 44 | `interpolate_nk` | lambda, then table triples `[lambda, n, k]` | n, k |
| 45 | `kk_eps1` | energy, eps_inf, then table pairs `[energy, eps2]` | eps1 |

Material results are `[0]` when absent; otherwise: `1`, formula, range (2), coefficient count, coefficients, name byte count, name bytes, then reference bytes to the result end. Metadata remains `f64` in both modes.
Function 43 uses a built-in index (absent: invalid `material`). Indices are exact integers in [0, 2^25), formula numbers are bytes; malformed integers or rows give 100. Invalid UTF-8 gives invalid `name`. The core rejects more than 17 coefficients.

## JavaScript wrapper

The files are in `wasm/js/`: `materials-optical.js` (ES module for Node 22 and browsers, JSDoc types, no static import), `materials-optical.d.ts` (hand-written declarations), `README.md` and `package.json` (npm package `@ricemath/materials-optical`, no dependency). The wrapper computes nothing: every number comes from the module.

`wasm/build-npm.sh` builds the module for `wasm32-unknown-unknown` and copies it as `wasm/js/materials-optical.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`; the copied files are git-ignored. `node --test wasm/tests/package.mjs` packs the package with `npm pack`, installs the tarball offline into a temporary folder and checks `load()` and `load(bytes)` against the recorded fixture results. `.github/workflows/npm.yml` publishes the package on a `npm-v*` tag with npm trusted publishing (OIDC, no token).

### Exports

`STATUS` is a frozen object: the C kinds (`OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5) and `BAD_CALL` 100. `MaterialsOpticalError` is the error class. `load(source)` is async; `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. With no argument, `load()` loads the `materials-optical.wasm` file next to the `.js` file (`new URL(..., import.meta.url)`: Node reads the file, a browser fetches it). `load` returns exactly `version`, `exports` (the raw module exports), `functionNames` (the names of the module, in function-number order), `f64` and `f32`. The wrapper finds a function number by its name in `functionNames`; it has no table of numbers.

### Precision objects

`f64` and `f32` each have `call(name, args)` and one camelCase member per function, all made from one table of (member, function name, argument names). The members take the arguments of the table of function numbers above, in that order; a rest list (terms, oscillators, table rows, coefficients) is given as more arguments, or as arrays of rows. A text is a JavaScript string. The views of the memory are made again after each export call, because the memory can grow. `call` with an unknown name throws status 100 and makes no call to the module.

A single value comes back as a number. A result list comes back as a frozen object: `{re, im}`, `{n, k}`, `{n, dn, d2n}`, `parseFormula` gives `{formula, range, coefficients, count, reference}`, `parseTabulated` gives `{count, rows}` with rows `{lambda, n, k}`, and `material` and `find` give `{formula, range, coefficients, name, reference}` or `null`.

Members: `brendelBormann`, `cauchy`, `conrady`, `herzberger`, `cauchyDerivatives`, `conradyDerivatives`, `herzbergerDerivatives`, `groupIndex`, `groupVelocityDispersion`, `dispersionParameter`, `abbeNumber`, `gas`, `retro`, `exotic`, `gasDerivatives`, `retroDerivatives`, `exoticDerivatives`, `parseFormula`, `parseTabulated`, `nkFromPermittivity`, `permittivityFromNk`, `absorptionCoefficient`, `photonEnergyEv`, `wavelengthUm`, `extinctionCoefficient`, `wavenumberPerCm`, `wavelengthFromWavenumberUm`, `frequencyThz`, `wavelengthFromFrequencyUm`, `drude`, `taucLorentz`, `lorentz`, `drudeLorentz`, `polynomial`, `polynomialDerivatives`, `sellmeier`, `sellmeier2`, `sellmeierDerivatives`, `formula4`, `formula4Derivatives`, `evaluate`, `material`, `find`, `refractiveIndex`, `interpolateNk`, `kkEps1`. The member name is the function name of the table of function numbers in camelCase.

### Measured inputs

The members `conrady`, `conradyDerivatives`, `groupIndex`, `groupVelocityDispersion`, `dispersionParameter`, `abbeNumber`, `permittivityFromNk`, `absorptionCoefficient`, `photonEnergyEv`, `wavelengthUm`, `extinctionCoefficient`, `wavenumberPerCm`, `wavelengthFromWavenumberUm`, `frequencyThz`, `wavelengthFromFrequencyUm`, `drude`, `taucLorentz` and `refractiveIndex` also take measured inputs. The module exports `rm_materialsoptical_wasm_call_u(function)` and `rm_materialsoptical_wasm_call_f32_u(function)`. The argument list holds the nominal values, then the standard deviations (for `refractive_index`: the material index, the wavelength, its standard deviation). The result list holds, for each output, `value`, `std_dev`, a note and the gradient. The note is 0, or `1 + 256 (p + 1)` for a warning about input `p`, or `2 + 256 (p + 1)` for an unavailable output.

A plain call and a measured call, side by side:

```js
const plain = m.f64.photonEnergyEv(0.5);
const measured = m.f64.photonEnergyEv({ value: 0.5, stdDev: 0.005 });
console.log(plain, measured.value, measured.stdDev, measured.gradient[0]);
```

Plain calls do not change. Record inputs are independent: the wrapper uses the identity correlation matrix. For correlated inputs, take `gradient` and combine it with your own correlation matrix: the variance is `g^T C g`, with `C` the covariance matrix. Mixed numbers and records keep the plain argument order. A negative, infinite or NaN `stdDev` throws an error with `input` equal to `std_dev`. `node --test wasm/tests/measured.mjs` checks the calls against `tests/data/uncertain_reference.tsv`.

### Error class

`MaterialsOpticalError extends Error` has `status` (the C code, or 100), `code` (the name of the status kind, for example `invalid_input` or `bad_call`), `input` (the `field` of the detail record, empty for status 100) and `reason`.

### Example

```js
import { readFile } from 'node:fs/promises';
import { load, MaterialsOpticalError } from './materials-optical.js';

const m = await load(await readFile('ricemath_materials_optical_wasm.wasm'));
console.log(m.f64.photonEnergyEv(0.5));
try {
  m.f64.call('unknown', []);
} catch (e) {
  if (e instanceof MaterialsOpticalError) console.log(e.status, e.code); // 100 bad_call
}
```

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then:

```sh
cargo build --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
```

The module is `target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm`.

## Use from Node

Import `load` from `wasm/js/materials-optical.js`, read the `.wasm` file, and pass its bytes to
`load`. Then call the members of `f64` or `f32`, for example `m.f64.photonEnergyEv(0.55)`. A failed
call throws `MaterialsOpticalError`.

## Rules

- Use one module instance per thread; the instance keeps one argument area and one result list.
- The module has no import: instantiate it with an empty import object.
- `f32` calls round each float argument to `f32`; results are widened to `f64`.
- A list is limited to 16777216 values; above it the status is 100 (`bad_call`).
- A panic in the module is a `WebAssembly.RuntimeError`, not a `MaterialsOpticalError`.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. Its WebAssembly step builds the release module without imports,
copies it to `target/wasm/`, runs `wasm/tests/check-types.mjs`, and exports the native results with
`wasm/examples/fixture_results.rs`. `wasm/tests/replay.mjs` replays them under Node through the
wrapper's `call` path. Node and the installed `wasm32-unknown-unknown` target are required for this
step; otherwise it prints `SKIPPED:` and the remaining gate result is unchanged.

The exporter emits 1,900 rows from all 15 generated fixture files: the three files in `tests/fixtures/` and both
precisions of cauchy, forms and polynomial derivatives, optical units, Tauc-Lorentz and KK tables
in `tests/data/`. It checks each row's expected success or core error before emitting results;
a `BadCall` or an unexpected error fails the process.

Each tab-separated record is `R`, precision (`f64` or `f32`), function number, unique case number,
argument bits, result bits, numeric status, and detail field. Lists use comma-separated 16-digit
hexadecimal `f64::to_bits` values (including widened `f32` results); empty lists and fields use
`-`. The last line is `END <count>`. This format is also available to other language replays.

The replay compares every raw result slot, including NaN bits, status and detail field. It rejects
missing function coverage, duplicate cases and an incorrect final count, prints at most 20 row
differences, and checks three named members against `call` in both precisions. These checks prove
equal native and WebAssembly bits on the fixture inputs. They do not extend the oracle accuracy
claims beyond those inputs. The types check compares runtime value exports with declarations,
checks every `Functions` member against the loaded precision object, and verifies the package has
no `private` key and no dependencies.

## Example

Run the example from the repository root with Node 22 or later:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm
```

The inputs are test numbers. Every result and error field comes from the module.

<!-- expected output of wasm/js/example.mjs -->
```text
version: "0.1.2"
photonEnergyEv(0.55): 2.2542581533309134
conrady(0.55, 1.5, 0.004, 0.0001): 1.5080831854094223
nkFromPermittivity(2.25, 0.1): {"n":1.5003701419834776,"k":0.033325109985127}
drude(2, 1, 9, 0.1): {"re":-19.199501246882793,"im":1.0099750623441397}
f32 photonEnergyEv(0.55): 2.254257917404175
error: status=257 code=invalid_input input=lambda_um reason=must be finite and greater than 0
```
