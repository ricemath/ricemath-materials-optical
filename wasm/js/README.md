# @ricemath/materials-optical

This package calculates optical material values: refractive index formulas and their derivatives, dispersion, complex permittivity models, and unit conversions between wavelength, energy, wavenumber and frequency.
Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/materials-optical
```

The package needs Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/materials-optical';

const m = await load();
console.log(m.f64.photonEnergyEv(0.55));
console.log(m.f64.conrady(0.55, 1.5, 0.004, 0.0001));
console.log(JSON.stringify(m.f64.nkFromPermittivity(2.25, 0.1)));
// > 2.2542581533309134
// > 1.5080831854094223
// > {"n":1.5003701419834776,"k":0.033325109985127}
```

The inputs are test numbers. The lines that start with `// >` give the expected output.

## Example (browser)

Call `load()` with no argument.
The function finds the `materials-optical.wasm` file next to `materials-optical.js`.
Node reads the file. A browser fetches it.

A bundler can move the `.wasm` file.
In that case, give the bytes to `load`.
The bytes can be an `ArrayBuffer` or a typed array.
You can also give a `WebAssembly.Module`.

```js
import { load } from '@ricemath/materials-optical';

const bytes = await (await fetch('/assets/materials-optical.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

The `load` function returns `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members. They use 64-bit and 32-bit numbers.
`call(name, args)` calls a function by its name.

| Function or group | Use |
| --- | --- |
| `cauchy`, `conrady`, `herzberger`, `sellmeier`, `sellmeier2`, `polynomial`, `formula4`, `gas`, `retro`, `exotic`, `evaluate` | Refractive index from a dispersion formula. |
| `cauchyDerivatives`, `conradyDerivatives`, `herzbergerDerivatives`, `sellmeierDerivatives`, `polynomialDerivatives`, `formula4Derivatives`, `gasDerivatives`, `retroDerivatives`, `exoticDerivatives` | Index, first and second derivative: `{n, dn, d2n}`. |
| `groupIndex`, `groupVelocityDispersion`, `dispersionParameter`, `abbeNumber` | Dispersion values. |
| `drude`, `lorentz`, `drudeLorentz`, `brendelBormann`, `taucLorentz` | Complex permittivity models: `{re, im}`. |
| `nkFromPermittivity`, `permittivityFromNk`, `absorptionCoefficient`, `extinctionCoefficient` | Conversions between permittivity, index, and absorption. |
| `photonEnergyEv`, `wavelengthUm`, `wavenumberPerCm`, `wavelengthFromWavenumberUm`, `frequencyThz`, `wavelengthFromFrequencyUm` | Unit conversions. |
| `parseFormula`, `parseTabulated` | Read formula text or table text. |
| `material`, `find`, `refractiveIndex` | Built-in material records. |
| `interpolateNk`, `kkEps1` | Tabulated data and Kramers-Kronig real permittivity. |

## Errors

A failed call throws `MaterialsOpticalError`.
The error has `status`, `code`, `input` and `reason`.
`status` is the numeric code. `code` is the name of the status kind, for example `invalid_input` or `bad_call`.
`input` is the name of the input field. It is empty for status 100.
`STATUS` holds the codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
`call` with an unknown name throws status 100.

```js
import { load, MaterialsOpticalError } from '@ricemath/materials-optical';

const m = await load();
try {
  m.f64.photonEnergyEv(-1);
} catch (error) {
  if (error instanceof MaterialsOpticalError) console.error(error.code, error.reason);
}
```

## Numbers and accuracy

A single value is a JavaScript number.
A list result is a frozen object, for example `{re, im}` or `{n, k}`.
Wavelengths are in micrometres. Energies are in electron volts.
`f64` uses 64-bit floats. `f32` uses 32-bit floats and returns the value as a JavaScript number.
The tests compare the WebAssembly results with the native build on the fixture inputs.
They show equal bits on those inputs only.
They do not extend the accuracy claims of the oracle to other inputs.

## Documentation

The full text is in the [WebAssembly document](https://github.com/ricemath/ricemath-materials-optical/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
