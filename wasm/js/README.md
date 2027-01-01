# @ricemath/materials-optical, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare a new material with a known one. You give the library a wavelength, which is the colour of the light, and the data of a material. The library gives back the refractive index, the number that tells how much the material bends light. For example, you can ask for the index of a built-in glass at 0.55 micrometres, which is green light. The library has 13 built-in materials, and it reads data files from the open refractiveindex.info database.

This package is the JavaScript and TypeScript form of the library. It runs in Node and in a browser. It has type declarations for TypeScript.
Every number comes from a packaged `.wasm` file (WebAssembly, a small program that Node and browsers run). Floating calculations run in WebAssembly; exact ratio forms use BigInt arithmetic.

## Install

```sh
npm install @ricemath/materials-optical
```

- Node 22 or later. Any platform that Node 22 supports works, because the package holds no native code.
- A browser that runs ES modules and WebAssembly. Current Chrome, Firefox, Safari and Edge do.
- The package is an ES module only. Use `import`, not `require`.
- The package has type declarations: `materials-optical.d.ts`. TypeScript finds them by itself.
- Import line:

```js
import { load, MaterialsOpticalError, STATUS } from '@ricemath/materials-optical';
```

## Quick start

Run this in Node. Save it as `index.mjs` and run `node index.mjs`.
`load()` reads the `.wasm` file and gives back an object. Its members `f64` and `f32` hold the functions.

```js
import { load } from '@ricemath/materials-optical';

const m = await load();
console.log(m.f64.photonEnergyEv(0.55));
console.log(m.f64.conrady(0.55, 1.5, 0.004, 0.0001));
console.log(JSON.stringify(m.f64.nkFromPermittivity(2.25, 0.1)));
```

```text
2.2542581533309134
1.5080831854094223
{"n":1.5003701419834776,"k":0.033325109985127}
```

The numbers `1.5`, `0.004` and `0.0001` are test numbers.

A bad input throws `MaterialsOpticalError`. This program shows it:

```js
import { load, MaterialsOpticalError } from '@ricemath/materials-optical';

const m = await load();
try {
  m.f64.photonEnergyEv(-1);
} catch (error) {
  if (error instanceof MaterialsOpticalError) console.log(error.code, error.status, error.input, error.reason);
}
```

```text
invalid_input 257 lambda_um must be finite and greater than 0
```

In a browser, call `load()` with no argument.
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

`load` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members. `f64` uses 64-bit floats. `f32` uses 32-bit floats.
`call(name, args)` calls a function by its C-style name, for example `call('conrady', [0.55, 1.5, 0.004, 0.0001])`.
Each example below uses `m`, the result of `await load()`, and prints its result.
A wavelength is in micrometres (um). An energy is in electron volts (eV).
The functions that use `[b, c]` pairs or other rows take each row as an array. They also accept the numbers in one flat list.

| Function | Use |
| --- | --- |
| [`sellmeier`](#sellmeier), [`sellmeier2`](#sellmeier2), [`polynomial`](#polynomial), [`formula4`](#formula4), [`cauchy`](#cauchy), [`conrady`](#conrady), [`herzberger`](#herzberger), [`gas`](#gas), [`retro`](#retro), [`exotic`](#exotic), [`evaluate`](#evaluate) | Refractive index from a dispersion formula. |
| [`sellmeierDerivatives`](#sellmeierderivatives), [`polynomialDerivatives`](#polynomialderivatives), [`formula4Derivatives`](#formula4derivatives), [`cauchyDerivatives`](#cauchyderivatives), [`conradyDerivatives`](#conradyderivatives), [`herzbergerDerivatives`](#herzbergerderivatives), [`gasDerivatives`](#gasderivatives), [`retroDerivatives`](#retroderivatives), [`exoticDerivatives`](#exoticderivatives) | Index, first and second derivative: `{n, dn, d2n}`. |
| [`material`](#material), [`find`](#find), [`refractiveIndex`](#refractiveindex), [`interpolateNk`](#interpolatenk), [`parseFormula`](#parseformula), [`parseTabulated`](#parsetabulated), [`kkEps1`](#kkeps1) | Built-in materials, data files and tables. |
| [`drude`](#drude), [`lorentz`](#lorentz), [`drudeLorentz`](#drudelorentz), [`brendelBormann`](#brendelbormann), [`taucLorentz`](#tauclorentz) | Complex permittivity models: `{re, im}`. |
| [`nkFromPermittivity`](#nkfrompermittivity), [`permittivityFromNk`](#permittivityfromnk), [`absorptionCoefficient`](#absorptioncoefficient), [`extinctionCoefficient`](#extinctioncoefficient), [`photonEnergyEv`](#photonenergyev), [`wavelengthUm`](#wavelengthum), [`wavenumberPerCm`](#wavenumberpercm), [`wavelengthFromWavenumberUm`](#wavelengthfromwavenumberum), [`frequencyThz`](#frequencythz), [`wavelengthFromFrequencyUm`](#wavelengthfromfrequencyum) | Conversions of optical numbers. |
| [`groupIndex`](#groupindex), [`groupVelocityDispersion`](#groupvelocitydispersion), [`dispersionParameter`](#dispersionparameter), [`abbeNumber`](#abbenumber) | Derived dispersion numbers. |

### Refractive index from a dispersion formula

A refractive index tells you how much a material slows down light. It changes with the colour (wavelength) of the light. These functions give that index from a set of fitted numbers.

### `sellmeier`

- **In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

- **Call:** `m.f64.sellmeier(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | `b` none, `c` um squared | Pairs `[b, c]`. `b` is the strength. `c` is the resonance. | `b` finite. `c` finite, not negative. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, a coefficient is not finite, a `c` is negative, or the wavelength equals the root of a `c`: correct that input. Code `no_value` when the sum has no real square root: change the coefficients.
- **Example:**

```js
console.log(m.f64.sellmeier(0.55, 1, [0.5, 0.01], [0.4, 100]));
```

```text
1.5811872892068504
```

- **Method:** It adds one strength-over-resonance term for each pair and takes the square root.
- **Single precision:** `m.f32.sellmeier` takes the same arguments and gives the same result in 32-bit floats.

### `sellmeier2`

- **In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

- **Call:** `m.f64.sellmeier2(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | um squared for `c` | Pairs `[b, c]`. | Both finite. A negative `c` is allowed. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, a coefficient is not finite, or a term has a zero denominator: correct that input. Code `no_value` when the sum has no real square root.
- **Example:**

```js
console.log(m.f64.sellmeier2(0.55, 1, [0.5, 0.01], [0.4, 100]));
```

```text
1.5861526867669977
```

- **Method:** It adds one term for each pair and takes the square root.
- **Single precision:** `m.f32.sellmeier2` takes the same arguments and gives the same result in 32-bit floats.

### `sellmeierDerivatives`

- **In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

- **Call:** `m.f64.sellmeierDerivatives(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | `c` um squared | Pairs `[b, c]`. | `b` finite. `c` finite, not negative. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, a coefficient is not finite, a `c` is negative, or the wavelength equals the root of a `c`: correct that input. Code `no_value` when the sum has no real square root or a derivative is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.sellmeierDerivatives(0.55, 1, [0.5, 0.01], [0.4, 100])));
```

```text
{"n":1.5811872892068504,"dn":-0.00020410361695741657,"d2n":0.0010125245479950273}
```

- **Method:** It differentiates the Sellmeier sum term by term.
- **Single precision:** `m.f32.sellmeierDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `polynomial`

- **In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

- **Call:** `m.f64.polynomial(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[coefficient, power]`. | Both finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when the sum is not above 0.
- **Example:**

```js
console.log(m.f64.polynomial(0.55, 2.2, [0.1, 2], [0.01, -2]));
```

```text
1.504429410520703
```

- **Method:** It adds each coefficient times the wavelength to its power, and takes the square root.
- **Single precision:** `m.f32.polynomial` takes the same arguments and gives the same result in 32-bit floats.

### `polynomialDerivatives`

- **In plain words:** Tells you the refractive index of a power-series material and its first and second derivative, in one call.

- **Call:** `m.f64.polynomialDerivatives(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[coefficient, power]`. | Both finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` for a wavelength that is not finite or not above 0, or a coefficient that is not finite: correct that input. Code `no_value` when the sum is not above 0 or a derivative is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.polynomialDerivatives(0.55, 2.2, [0.1, 2], [0.01, -2])));
```

```text
{"n":1.504429410520703,"dn":-0.0033934354356707423,"d2n":0.2843835278539911}
```

- **Method:** It differentiates the power series term by term.
- **Single precision:** `m.f32.polynomialDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `formula4`

- **In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

- **Call:** `m.f64.formula4(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 17 coefficients, as separate arguments. | Each finite. The 4th and the 8th are also not negative. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `bad_call` when you give too few arguments: give all 17 coefficients. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient breaks its rule: correct that input. Code `no_value` when a term is at a pole or the sum is not above 0.
- **Example:**

```js
console.log(m.f64.formula4(0.55, 2.2, 0.01, 0.2, 1.5, 0.1, 0.3, 2, 0.02, 0.1, 0.01, 0.001, 2, 0.002, 1, 0.0001, 3, 0.5));
```

```text
2.6791008564464365
```

- **Method:** It adds two rational terms and a power series, and takes the square root.
- **Single precision:** `m.f32.formula4` takes the same arguments and gives the same result in 32-bit floats.

### `formula4Derivatives`

- **In plain words:** Tells you the refractive index of formula 4 and its first and second derivative, in one call.

- **Call:** `m.f64.formula4Derivatives(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 17 coefficients, as separate arguments. | Each finite. The 4th and the 8th are also not negative. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when a term is at a pole, the sum is not above 0 or a derivative is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.formula4Derivatives(0.55, 2.2, 0.01, 0.2, 1.5, 0.1, 0.3, 2, 0.02, 0.1, 0.01, 0.001, 2, 0.002, 1, 0.0001, 3, 0.5)));
```

```text
{"n":2.6791008564464365,"dn":0.07655769751036663,"d2n":-2.662323120650457}
```

- **Method:** It differentiates the two rational terms and the power series term by term.
- **Single precision:** `m.f32.formula4Derivatives` takes the same arguments and gives the same result in 32-bit floats.

### `cauchy`

- **In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

- **Call:** `m.f64.cauchy(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | The constant term. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[coefficient, power]`. | Both finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when the index is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.cauchy(0.55, 1.5, [0.004, -2], [0.0001, -4]));
```

```text
1.514315962024452
```

- **Method:** It adds each coefficient times the wavelength to its power.
- **Single precision:** `m.f32.cauchy` takes the same arguments and gives the same result in 32-bit floats.

### `cauchyDerivatives`

- **In plain words:** Tells you the Cauchy refractive index and its first and second derivative, in one call.

- **Call:** `m.f64.cauchyDerivatives(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | The constant term. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[coefficient, power]`. | Both finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when the index or a derivative is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.cauchyDerivatives(0.55, 1.5, [0.004, -2], [0.0001, -4])));
```

```text
{"n":1.514315962024452,"dn":-0.05603194019285815,"d2n":0.33452982990707053}
```

- **Method:** It differentiates each power term.
- **Single precision:** `m.f32.cauchyDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `conrady`

- **In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

- **Call:** `m.f64.conrady(lambda, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a`, `b`, `c` | `number` | none | The three Conrady numbers. | Each finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, or a number is not finite: correct that input. Code `no_value` when the index is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.conrady(0.55, 1.5, 0.004, 0.0001));
```

```text
1.5080831854094223
```

- **Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.
- **Single precision:** `m.f32.conrady` takes the same arguments and gives the same result in 32-bit floats.

### `conradyDerivatives`

- **In plain words:** Tells you the Conrady refractive index and its first and second derivative, in one call.

- **Call:** `m.f64.conradyDerivatives(lambda, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a`, `b`, `c` | `number` | none | The three Conrady numbers. | Each finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` for a bad wavelength or number: correct that input. Code `no_value` when the index or a derivative is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.conradyDerivatives(0.55, 1.5, 0.004, 0.0001)));
```

```text
{"n":1.5080831854094223,"dn":-0.01838060136574572,"d2n":0.0902815543748842}
```

- **Method:** It differentiates the three Conrady terms.
- **Single precision:** `m.f32.conradyDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `herzberger`

- **In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

- **Call:** `m.f64.herzberger(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 6 coefficients, as separate arguments. | Each finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments: give all 6. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when the denominator is 0 or the index is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.herzberger(0.55, 1.5, 0.004, 0.0001, 0.001, -0.0002, 0.00003));
```

```text
1.516184113777432
```

- **Method:** It adds two rational terms and three power terms.
- **Single precision:** `m.f32.herzberger` takes the same arguments and gives the same result in 32-bit floats.

### `herzbergerDerivatives`

- **In plain words:** Tells you the Herzberger refractive index and its first and second derivative, in one call.

- **Call:** `m.f64.herzbergerDerivatives(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 6 coefficients, as separate arguments. | Each finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when the denominator is 0 or a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.herzbergerDerivatives(0.55, 1.5, 0.004, 0.0001, 0.001, -0.0002, 0.00003)));
```

```text
{"n":1.516184113777432,"dn":-0.06805443155546566,"d2n":0.4717187791687096}
```

- **Method:** It differentiates the two rational terms and the three power terms.
- **Single precision:** `m.f32.herzbergerDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `gas`

- **In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

- **Call:** `m.f64.gas(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[strength, resonance]`. | Both finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when a denominator is 0 or the index is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.gas(0.55, 0.0003, [0.0002, 0.01], [0.0001, 0.02]));
```

```text
1.0002088823057422
```

- **Method:** It adds one resonance term for each pair to the constant.
- **Single precision:** `m.f32.gas` takes the same arguments and gives the same result in 32-bit floats.

### `gasDerivatives`

- **In plain words:** Tells you the refractive index of a gas and its first and second derivative, in one call.

- **Call:** `m.f64.gasDerivatives(lambda, a, ...terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `a` | `number` | none | A constant offset. | Any finite number. |
| `terms` | `[number, number][]` | none | Pairs `[strength, resonance]`. | Both finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when a denominator is 0 or a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.gasDerivatives(0.55, 0.0003, [0.0002, 0.01], [0.0001, 0.02])));
```

```text
{"n":1.0002088823057422,"dn":-0.0003326802408670079,"d2n":-0.0006146862750453794}
```

- **Method:** It differentiates each resonance term.
- **Single precision:** `m.f32.gasDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `retro`

- **In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

- **Call:** `m.f64.retro(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 4 coefficients, as separate arguments. | Each finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments: give all 4. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when a denominator is 0, the right-hand side is 1 or more, or the result is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.retro(0.55, 0.1, 0.2, 0.01, 0.3));
```

```text
1.7262610545074737
```

- **Method:** It solves the Lorentz-Lorenz form for the index.
- **Single precision:** `m.f32.retro` takes the same arguments and gives the same result in 32-bit floats.

### `retroDerivatives`

- **In plain words:** Tells you the refractive index of formula 8 and its first and second derivative, in one call.

- **Call:** `m.f64.retroDerivatives(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 4 coefficients, as separate arguments. | Each finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when the right-hand side is 1 or more or a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.retroDerivatives(0.55, 0.1, 0.2, 0.01, 0.3)));
```

```text
{"n":1.7262610545074737,"dn":0.7285826952836821,"d2n":2.216312971530784}
```

- **Method:** It differentiates the Lorentz-Lorenz form.
- **Single precision:** `m.f32.retroDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `exotic`

- **In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

- **Call:** `m.f64.exotic(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 6 coefficients, as separate arguments. | Each finite. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments: give all 6. Code `invalid_input` when `lambda` is not finite or not above 0, or a coefficient is not finite: correct that input. Code `no_value` when a denominator is 0 or the result is not finite or not above 0.
- **Example:**

```js
console.log(m.f64.exotic(0.55, 2.2, 0.01, 0.1, 0.2, 0.3, 0.1));
```

```text
1.5990856836772978
```

- **Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.
- **Single precision:** `m.f32.exotic` takes the same arguments and gives the same result in 32-bit floats.

### `exoticDerivatives`

- **In plain words:** Tells you the refractive index of formula 9 and its first and second derivative, in one call.

- **Call:** `m.f64.exoticDerivatives(lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The 6 coefficients, as separate arguments. | Each finite. |

- **Result:** `{n, dn, d2n}`: the index (no unit), its first derivative (1/um) and its second derivative (1/um squared).
- **Errors:** `MaterialsOpticalError`. Code `bad_call` for too few arguments. Code `invalid_input` for a bad wavelength or coefficient: correct that input. Code `no_value` when a denominator is 0 or a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.exoticDerivatives(0.55, 2.2, 0.01, 0.1, 0.2, 0.3, 0.1)));
```

```text
{"n":1.5990856836772978,"dn":0.004931529909406712,"d2n":-0.9718862990810295}
```

- **Method:** It differentiates the constant, resonance and ratio terms.
- **Single precision:** `m.f32.exoticDerivatives` takes the same arguments and gives the same result in 32-bit floats.

### `evaluate`

- **In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

- **Call:** `m.f64.evaluate(formula, lambda, ...coefficients)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `formula` | `number` | none | The formula number. | 1 to 9. |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0. |
| `coefficients` | `number[]` | none | The list `C1`, `C2` and so on, as separate arguments. | At most 17 numbers. Missing numbers count as 0. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` with `input` `formula` when the number is not 1 to 9: use 1 to 9. The same code when you give more than 17 coefficients, or when the chosen formula rejects an input: correct that input. Code `no_value` when the chosen formula has no value.
- **Example:**

```js
console.log(m.f64.evaluate(5, 0.55, 1.5, 0.004, -2, 0.0001, -4));
```

```text
1.514315962024452
```

- **Method:** It sends the numbers to the function for that formula.
- **Single precision:** `m.f32.evaluate` takes the same arguments and gives the same result in 32-bit floats.

### Built-in materials, data files and tables

These functions work with the 13 built-in material records, with text files that you load, and with tables.

### `material`

- **In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

- **Call:** `m.f64.material(index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `number` | none | The place in the list. | 0 to 12. |

- **Result:** `Material | null`. The record has `formula` (1 to 9), `range` (`[min, max]` wavelength, um), `coefficients` (list), `name` and `reference` (text). It is `null` when the place does not exist.
- **Errors:** It never throws. It gives `null` for an index of 13 or more.
- **Example:**

```js
const record = m.f64.material(0);
console.log(record.name, record.formula, JSON.stringify(record.range), m.f64.material(13));
```

```text
fused_silica 1 [0.21,6.7] null
```

- **Method:** It reads one place in the table of records.
- **Single precision:** `m.f32.material` gives the same record. The record holds 64-bit numbers.

### `find`

- **In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

- **Call:** `m.f64.find(name)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | `string` | none | The exact name of the record. | Capital letters and spaces count. |

- **Result:** `Material | null`: the record (fields as for `material`), or `null` when the name is not in the table.
- **Errors:** It never throws. It gives `null` for an unknown name.
- **Example:**

```js
console.log(m.f64.find('fused_silica').formula, m.f64.find('nothing'));
```

```text
1 null
```

- **Method:** It compares the name with the name of each record.
- **Single precision:** `m.f32.find` gives the same record. The record holds 64-bit numbers.

### `refractiveIndex`

- **In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

- **Call:** `m.f64.refractiveIndex(material, lambdaUm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `material` | `number` | none | The place of the record in the list, as for `material`. | 0 to 12. |
| `lambdaUm` | `number` | um | The wavelength. | Finite and inside the range of the record. |

- **Result:** `number`. The refractive index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` with `input` `lambda_um` when the wavelength is not finite or is outside the range of the record: give a wavelength inside `range`. Other codes come from the formula of the record.
- **Example:**

```js
console.log(m.f64.refractiveIndex(0, 0.55));
```

```text
1.4599108864687285
```

- **Method:** It checks the range and then runs the formula of the record.
- **Single precision:** `m.f32.refractiveIndex` takes the same arguments and gives the same result in 32-bit floats.

### `interpolateNk`

- **In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

- **Call:** `m.f64.interpolateNk(lambda, ...table)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength of the light. | Finite, greater than 0, in the range of the table. |
| `table` | `[number, number, number][]` | um, none, none | Rows `[wavelength, n, k]`. | At least 2 rows. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. |

- **Result:** `{n, k}`: the refractive index and the extinction coefficient, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the wavelength is outside the table, a row breaks its rule, the table has fewer than 2 rows, or the wavelengths do not rise: correct the wavelength or the table.
- **Example:**

```js
console.log(JSON.stringify(m.f64.interpolateNk(0.55, [0.5, 1.5, 0.01], [0.6, 1.4, 0.02])));
```

```text
{"n":1.45,"k":0.015000000000000006}
```

- **Method:** It draws a straight line between the two rows that surround the wavelength.
- **Single precision:** `m.f32.interpolateNk` takes the same arguments and gives the same result in 32-bit floats.

### `parseFormula`

- **In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

- **Call:** `m.f64.parseFormula(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | `string` | none | The file text. | It holds a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers. |

- **Result:** `{formula, range, coefficients, count, reference}`: the formula number, the range in um (`[min, max]`), the coefficients that the file lists, their count and the reference text.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` with `input` `text` when the text is not in the expected form, a field is missing or a number is not finite: correct the file text.
- **Example:**

```js
const text = 'DATA:\n  - type: formula 5\n    wavelength_range: 0.4 0.8\n    coefficients: 1.5 0.004 -2 0.0001 -4\n';
console.log(JSON.stringify(m.f64.parseFormula(text)));
```

```text
{"formula":5,"range":[0.4,0.8],"coefficients":[1.5,0.004,-2,0.0001,-4],"count":5,"reference":""}
```

- **Method:** It reads the first formula entry with a small reader for the YAML subset of the database.
- **Single precision:** `m.f32.parseFormula` gives the same result. The result holds 64-bit numbers.

### `parseTabulated`

- **In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

- **Call:** `m.f64.parseTabulated(capacity, text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `capacity` | `number` | rows | The most rows that you accept. | A whole number, large enough for the table. |
| `text` | `string` | none | The file text with rows of three numbers. | In the expected form. |

- **Result:** `{count, rows}`: the number of rows and the list of rows. Each row is `{lambda, n, k}`. Pass the rows as `[lambda, n, k]` arrays to `interpolateNk`.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the text is not in the expected form, rows are missing, the wavelengths do not rise, or `capacity` is too small: correct the text or raise `capacity`.
- **Example:**

```js
const text = 'DATA:\n  - type: tabulated nk\n    data: |\n      0.5 1.5 0.01\n      0.6 1.4 0.02\n';
console.log(JSON.stringify(m.f64.parseTabulated(8, text)));
```

```text
{"count":2,"rows":[{"lambda":0.5,"n":1.5,"k":0.01},{"lambda":0.6,"n":1.4,"k":0.02}]}
```

- **Method:** It reads the rows in order and keeps them up to `capacity`.
- **Single precision:** `m.f32.parseTabulated` gives the same result. The result holds 64-bit numbers.

### `kkEps1`

- **In plain words:** Gives the real part of the relative permittivity from a table of the imaginary part. It uses the Kramers-Kronig relation, which links the two parts.

- **Call:** `m.f64.kkEps1(energy, epsInf, ...table)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | `number` | eV | The photon energy. | Finite, greater than 0. |
| `epsInf` | `number` | none | The permittivity at very high energy. | Any finite number. |
| `table` | `[number, number][]` | eV, none | Rows `[energy, eps2]`: the imaginary part of the permittivity at each energy. | Finite numbers. A row has exactly two numbers. |

- **Result:** `number`. The real part of the relative permittivity, no unit.
- **Errors:** `MaterialsOpticalError`. Code `bad_call` when the list does not hold whole rows. Code `invalid_input` when an input or a row breaks its rule: correct that input.
- **Example:**

```js
console.log(m.f64.kkEps1(2, 1, [1, 0.1], [2, 0.5], [3, 0.2]));
```

```text
1.0836816820400943
```

- **Method:** It integrates the table with the Kramers-Kronig relation.
- **Single precision:** `m.f32.kkEps1` takes the same arguments and gives the same result in 32-bit floats.

### Models of light and electrons

These functions give the relative permittivity of a material. The relative permittivity says how the material answers an electric field. It is a complex number: the real part tells how much light bends, and the imaginary part tells how much light the material absorbs.

### `drude`

- **In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

- **Call:** `m.f64.drude(omega, epsInf, omegaP, gamma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `number` | frequency unit of your choice | The frequency. | Finite, greater than 0. |
| `epsInf` | `number` | none | The permittivity at very high frequency. | Any finite number. |
| `omegaP` | `number` | same as `omega` | The plasma frequency. | Finite, not negative. |
| `gamma` | `number` | same as `omega` | The damping. | Finite, not negative. |

- **Result:** `{re, im}`: the complex relative permittivity.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.drude(2, 1, 5, 0.1)));
```

```text
{"re":-5.234413965087282,"im":0.3117206982543641}
```

- **Method:** It subtracts the free-electron term from the high-frequency value.
- **Single precision:** `m.f32.drude` takes the same arguments and gives the same result in 32-bit floats.

### `lorentz`

- **In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

- **Call:** `m.f64.lorentz(omega, epsInf, ...oscillators)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `number` | frequency unit of your choice | The frequency. | Finite, greater than 0. |
| `epsInf` | `number` | none | The permittivity at very high frequency. | Any finite number. |
| `oscillators` | `[number, number, number][]` | none, same as `omega`, same as `omega` | Rows `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** `{re, im}`: the complex relative permittivity.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the frequency is at an undamped resonance or a result is not finite: move the frequency or add damping.
- **Example:**

```js
console.log(JSON.stringify(m.f64.lorentz(2, 1, [0.5, 3, 0.1])));
```

```text
{"re":1.0998402555910542,"im":0.003993610223642172}
```

- **Method:** It adds one resonance term for each row to the high-frequency value.
- **Single precision:** `m.f32.lorentz` takes the same arguments and gives the same result in 32-bit floats.

### `drudeLorentz`

- **In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

- **Call:** `m.f64.drudeLorentz(omega, omegaP, f0, gamma0, ...oscillators)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `number` | frequency unit of your choice | The frequency. | Finite, greater than 0. |
| `omegaP` | `number` | same as `omega` | The plasma frequency. | Finite, not negative. |
| `f0` | `number` | none | The strength of the free-electron term. | Finite, not negative. |
| `gamma0` | `number` | same as `omega` | The damping of that term. | Finite, not negative. |
| `oscillators` | `[number, number, number][]` | none, same as `omega`, same as `omega` | Rows `[strength, resonance frequency, damping]`. | The strength is finite. The other two are finite and not negative. |

- **Result:** `{re, im}`: the complex relative permittivity.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the frequency is at an undamped resonance or a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.drudeLorentz(2, 5, 0.8, 0.1, [0.5, 3, 0.1])));
```

```text
{"re":-1.4915247822934679,"im":0.3492168141945456}
```

- **Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.
- **Single precision:** `m.f32.drudeLorentz` takes the same arguments and gives the same result in 32-bit floats.

### `brendelBormann`

- **In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

- **Call:** `m.f64.brendelBormann(omega, omegaP, f0, gamma0, ...oscillators)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | `number` | frequency unit of your choice | The frequency. | Finite, greater than 0. |
| `omegaP` | `number` | same as `omega` | The plasma frequency. | Finite, not negative. |
| `f0` | `number` | none | The strength of the free-electron term. | Finite, not negative. |
| `gamma0` | `number` | same as `omega` | The damping of that term. | Finite, not negative. |
| `oscillators` | `[number, number, number, number][]` | none, same as `omega`, same as `omega`, same as `omega` | Rows `[strength, resonance frequency, damping, width]`. | The strength is finite. The resonance and the damping are not negative. The width is above 0. |

- **Result:** `{re, im}`: the complex relative permittivity.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when a part of the result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.brendelBormann(2, 5, 0.8, 0.1, [0.5, 3, 0.1, 0.2])));
```

```text
{"re":-1.3502204931342723,"im":0.36982800568536045}
```

- **Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.
- **Single precision:** `m.f32.brendelBormann` takes the same arguments and gives the same result in 32-bit floats.

### `taucLorentz`

- **In plain words:** Tells you how an amorphous semiconductor or insulator answers light of one photon energy, in the Tauc-Lorentz model. Use it for thin films that have a band gap.

- **Call:** `m.f64.taucLorentz(energy, epsInf, a, e0, c, eg)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | `number` | eV | The photon energy. | Finite, greater than 0. |
| `epsInf` | `number` | none | The permittivity at very high energy. | Any finite number. |
| `a` | `number` | eV | The strength of the oscillator. | Finite, not negative. |
| `e0` | `number` | eV | The resonance energy. | Finite, greater than 0. |
| `c` | `number` | eV | The broadening. | Finite, greater than 0, less than twice `e0`. |
| `eg` | `number` | eV | The band gap. | Finite, not negative. |

- **Result:** `{re, im}`: the complex relative permittivity. The imaginary part is 0 at and below `eg`.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule (the first bad input is named in `input`): correct that input. Code `no_value` when a result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.taucLorentz(2, 1, 50, 3, 1, 1.5)));
```

```text
{"re":7.315031857541713,"im":0.6465517241379308}
```

- **Method:** It uses the closed partial-fraction form of the Jellison-Modine Kramers-Kronig integral for the Tauc-Lorentz model.
- **Single precision:** `m.f32.taucLorentz` takes the same arguments and gives the same result in 32-bit floats.

### Conversions of optical numbers

These functions change one optical quantity into another.

### `nkFromPermittivity`

- **In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

- **Call:** `m.f64.nkFromPermittivity(epsRe, epsIm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `epsRe` | `number` | none | The real part of the permittivity. | Finite. |
| `epsIm` | `number` | none | The imaginary part of the permittivity. | Finite, not negative. |

- **Result:** `{n, k}`: the refractive index and the extinction coefficient, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when a part of the input breaks its rule: correct that input. Code `no_value` when a part of the result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.nkFromPermittivity(2.25, 0.1)));
```

```text
{"n":1.5003701419834776,"k":0.033325109985127}
```

- **Method:** It takes the complex square root of the permittivity.
- **Single precision:** `m.f32.nkFromPermittivity` takes the same arguments and gives the same result in 32-bit floats.

### `permittivityFromNk`

- **In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

- **Call:** `m.f64.permittivityFromNk(n, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | none | The refractive index. | Finite, not negative. |
| `k` | `number` | none | The extinction coefficient. | Finite, not negative. |

- **Result:** `{re, im}`: the complex relative permittivity.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when a part of the result is not finite.
- **Example:**

```js
console.log(JSON.stringify(m.f64.permittivityFromNk(1.5, 0.03)));
```

```text
{"re":2.2491,"im":0.09}
```

- **Method:** It squares the complex index `n + i k`.
- **Single precision:** `m.f32.permittivityFromNk` takes the same arguments and gives the same result in 32-bit floats.

### `absorptionCoefficient`

- **In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

- **Call:** `m.f64.absorptionCoefficient(k, lambda)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `number` | none | The extinction coefficient. | Finite, not negative. |
| `lambda` | `number` | any unit of length | The wavelength. | Finite, greater than 0. |

- **Result:** `number`. The absorption per unit of length of the wavelength unit. With `lambda` in um, the unit is 1/um.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.absorptionCoefficient(0.03, 0.55));
```

```text
0.6854383971468638
```

- **Method:** It multiplies `k` by 4 pi and divides by the wavelength.
- **Single precision:** `m.f32.absorptionCoefficient` takes the same arguments and gives the same result in 32-bit floats.

### `extinctionCoefficient`

- **In plain words:** Tells you the extinction coefficient `k` of a material, when you know how fast light fades in it and the wavelength. It is the reverse of `absorptionCoefficient`.

- **Call:** `m.f64.extinctionCoefficient(alpha, lambda)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `number` | 1 / (unit of `lambda`) | The absorption coefficient. | Finite, not negative. |
| `lambda` | `number` | any unit of length | The wavelength. | Finite, greater than 0. |

- **Result:** `number`. The extinction coefficient `k`, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.extinctionCoefficient(0.685, 0.55));
```

```text
0.029980812404935792
```

- **Method:** It multiplies `alpha` by the wavelength and divides by 4 pi.
- **Single precision:** `m.f32.extinctionCoefficient` takes the same arguments and gives the same result in 32-bit floats.

### `photonEnergyEv`

- **In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

- **Call:** `m.f64.photonEnergyEv(lambdaUm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambdaUm` | `number` | um | The vacuum wavelength. | Finite, greater than 0. |

- **Result:** `number`. The energy in eV.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` with `input` `lambda_um` when the wavelength is not finite or not above 0: give a wavelength above 0. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.photonEnergyEv(0.55));
```

```text
2.2542581533309134
```

- **Method:** It divides a constant by the wavelength.
- **Single precision:** `m.f32.photonEnergyEv` takes the same argument. `m.f32.photonEnergyEv(0.55)` gives 2.254257917404175.

### `wavelengthUm`

- **In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

- **Call:** `m.f64.wavelengthUm(energyEv)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energyEv` | `number` | eV | The photon energy. | Finite, greater than 0. |

- **Result:** `number`. The vacuum wavelength in um.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the energy is not finite or not above 0: correct it. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.wavelengthUm(2.5));
```

```text
0.49593679373280103
```

- **Method:** It divides a constant by the energy.
- **Single precision:** `m.f32.wavelengthUm` takes the same argument and gives the result in 32-bit floats.

### `wavenumberPerCm`

- **In plain words:** Tells you the wavenumber of light, which is how many waves fit in one centimetre, when you know the wavelength. Spectroscopists use this unit.

- **Call:** `m.f64.wavenumberPerCm(lambdaUm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambdaUm` | `number` | um | The vacuum wavelength. | Finite, greater than 0. |

- **Result:** `number`. The wavenumber in 1/cm.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the wavelength is not finite or not above 0: correct it. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.wavenumberPerCm(0.55));
```

```text
18181.81818181818
```

- **Method:** It divides 10000 by the wavelength in um.
- **Single precision:** `m.f32.wavenumberPerCm` takes the same argument and gives the result in 32-bit floats.

### `wavelengthFromWavenumberUm`

- **In plain words:** Tells you the wavelength in micrometres (um), when you know the wavenumber in 1/cm. It is the reverse of `wavenumberPerCm`.

- **Call:** `m.f64.wavelengthFromWavenumberUm(wavenumberPerCm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `wavenumberPerCm` | `number` | 1/cm | The wavenumber. | Finite, greater than 0. |

- **Result:** `number`. The vacuum wavelength in um.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the wavenumber is not finite or not above 0: correct it. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.wavelengthFromWavenumberUm(18181.8));
```

```text
0.55000055000055
```

- **Method:** It divides 10000 by the wavenumber.
- **Single precision:** `m.f32.wavelengthFromWavenumberUm` takes the same argument and gives the result in 32-bit floats.

### `frequencyThz`

- **In plain words:** Tells you the frequency of light in terahertz (THz), when you know the wavelength in vacuum.

- **Call:** `m.f64.frequencyThz(lambdaUm)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambdaUm` | `number` | um | The vacuum wavelength. | Finite, greater than 0. |

- **Result:** `number`. The frequency in THz.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the wavelength is not finite or not above 0: correct it. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.frequencyThz(0.55));
```

```text
545.0771963636363
```

- **Method:** It divides the speed of light by the wavelength.
- **Single precision:** `m.f32.frequencyThz` takes the same argument and gives the result in 32-bit floats.

### `wavelengthFromFrequencyUm`

- **In plain words:** Tells you the wavelength in micrometres (um), when you know the frequency in THz. It is the reverse of `frequencyThz`.

- **Call:** `m.f64.wavelengthFromFrequencyUm(frequencyThz)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequencyThz` | `number` | THz | The frequency. | Finite, greater than 0. |

- **Result:** `number`. The vacuum wavelength in um.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when the frequency is not finite or not above 0: correct it. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.wavelengthFromFrequencyUm(545));
```

```text
0.550077904587156
```

- **Method:** It divides the speed of light by the frequency.
- **Single precision:** `m.f32.wavelengthFromFrequencyUm` takes the same argument and gives the result in 32-bit floats.

### Derived numbers

These functions give numbers that describe how the index changes with the colour of the light. You give them the index and its derivatives (rates of change) from the same model.

### `groupIndex`

- **In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

- **Call:** `m.f64.groupIndex(lambda, n, dnDlambda)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | any unit of length | The wavelength. | Finite, greater than 0. |
| `n` | `number` | none | The refractive index. | Finite, greater than 0. |
| `dnDlambda` | `number` | 1 / (unit of `lambda`) | The rate of change of `n` with the wavelength. | Finite. |

- **Result:** `number`. The group index, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.groupIndex(0.55, 1.5, -0.04));
```

```text
1.522
```

- **Method:** It subtracts the wavelength times the rate of change from the index.
- **Single precision:** `m.f32.groupIndex` takes the same arguments and gives the result in 32-bit floats.

### `groupVelocityDispersion`

- **In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

- **Call:** `m.f64.groupVelocityDispersion(lambda, d2nDlambda2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength. | Finite, greater than 0. |
| `d2nDlambda2` | `number` | 1/um squared | The second rate of change of `n` with the wavelength. | Finite. |

- **Result:** `number`. The group velocity dispersion.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.groupVelocityDispersion(0.55, 0.1));
```

```text
29.462309963131858
```

- **Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.
- **Single precision:** `m.f32.groupVelocityDispersion` takes the same arguments and gives the result in 32-bit floats.

### `dispersionParameter`

- **In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

- **Call:** `m.f64.dispersionParameter(lambda, d2nDlambda2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `number` | um | The wavelength. | Finite, greater than 0. |
| `d2nDlambda2` | `number` | 1/um squared | The second rate of change of `n` with the wavelength. | Finite. |

- **Result:** `number`. The dispersion parameter.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when the result is not finite.
- **Example:**

```js
console.log(m.f64.dispersionParameter(0.55, 0.1));
```

```text
-183.46025235898367
```

- **Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.
- **Single precision:** `m.f32.dispersionParameter` takes the same arguments and gives the result in 32-bit floats.

### `abbeNumber`

- **In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

- **Call:** `m.f64.abbeNumber(nD, nF, nC)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nD` | `number` | none | The index at the yellow d line. | Finite, greater than 0. |
| `nF` | `number` | none | The index at the blue F line. | Finite, greater than 0. |
| `nC` | `number` | none | The index at the red C line. | Finite, greater than 0. |

- **Result:** `number`. The Abbe number, no unit.
- **Errors:** `MaterialsOpticalError`. Code `invalid_input` when an input breaks its rule: correct that input. Code `no_value` when `nF` equals `nC`: the Abbe number has no value for a glass that does not spread colours.
- **Example:**

```js
console.log(m.f64.abbeNumber(1.5168, 1.5224, 1.5143));
```

```text
63.80246913580249
```

- **Method:** It divides `nD - 1` by `nF - nC`.
- **Single precision:** `m.f32.abbeNumber` takes the same arguments and gives the result in 32-bit floats.

## Uncertain inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

Some functions accept measured inputs. A measured input is a record `{ value, stdDev }`. A number and a record can be mixed, in the plain argument order. The result has the nominal `value`, the `stdDev` and the `gradient`: the partial derivative with respect to each input.

The functions with a measured call are `conrady`, `conradyDerivatives`, `groupIndex`, `groupVelocityDispersion`, `dispersionParameter`, `abbeNumber`, `permittivityFromNk`, `absorptionCoefficient`, `photonEnergyEv`, `wavelengthUm`, `extinctionCoefficient`, `wavenumberPerCm`, `wavelengthFromWavenumberUm`, `frequencyThz`, `wavelengthFromFrequencyUm`, `drude`, `taucLorentz` and `refractiveIndex`.

The plain call and the measured call side by side:

```js
const plain = m.f64.absorptionCoefficient(0.1, 1.0);
const k = { value: 0.1, stdDev: 0.002 };
const lambda = { value: 1.0, stdDev: 0.01 };
const measured = m.f64.absorptionCoefficient(k, lambda);
console.log(plain);
console.log(measured.value, measured.stdDev);
console.log(measured.gradient.join(' '));
```

```text
1.2566370614359172
1.2566370614359172 0.028099258924162908
12.566370614359172 -1.2566370614359172
```

Plain calls do not change. Record inputs are independent: `stdDev` uses the identity correlation matrix, with no correlation between inputs. A standard deviation of 0 means the input is exact. Numbers are exact inputs.

When the inputs are correlated, use the gradient with your own correlation. For two inputs with correlation `rho`, the variance is `(gk sk)^2 + (gl sl)^2 + 2 rho gk gl sk sl`:

```js
const r = m.f64.absorptionCoefficient(
  { value: 0.1, stdDev: 0.002 },
  { value: 1.0, stdDev: 0.01 },
);
const rho = 0.5;
const [gk, gl] = r.gradient;
const variance = (gk * 0.002) ** 2 + (gl * 0.01) ** 2 + 2 * rho * gk * gl * 0.002 * 0.01;
console.log(Math.sqrt(variance));
```

```text
0.021765592370810615
```

A negative, infinite or NaN `stdDev` throws a `MaterialsOpticalError` with `input` `std_dev`. A RiceMath `Uncertain` object is refused, because it carries correlations that this call would lose. An input within two standard deviations of a limit gives the full result, a name in `warnings` (for example `near_limit: lambdaUm`) and a call of `console.warn`. When a jump in the formula makes one output unavailable, that output is `null` and `unavailable` gives the reason; the other outputs stay usable. When no output remains, the call throws an error.

## Errors

A failed call throws `MaterialsOpticalError`. It extends `Error`.
The error has these members:

- `status`: a number. The low byte is the kind of error. The next byte is the place of the bad input in the argument list, counted from 1. For example, a bad first argument gives 257 (kind 1, place 1).
- `code`: the name of the kind, for example `invalid_input`, `no_value` or `bad_call`.
- `input`: the name of the input field. It is empty for `bad_call` (100) and `no_value` (2) when no field is to blame.
- `reason`: a short sentence that says what is wrong.

`STATUS` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.

- `invalid_input`: an input is outside its limits. Correct the input that `input` names.
- `no_value`: the inputs are valid, but the formula has no value for them. Change the inputs.
- `bad_call`: the call itself is wrong, for example an unknown name or too few arguments.

`call` with an unknown name throws status 100:

```js
try {
  m.f64.call('nope');
} catch (error) {
  console.log(error.status, error.code, error.reason);
}
```

```text
100 bad_call unknown function nope
```

## Number types

- A single value is a JavaScript number.
- A result with several values is a frozen object, for example `{re, im}`, `{n, k}` or `{n, dn, d2n}`.
- Wavelengths are in micrometres. Energies are in electron volts.
- `f64` uses 64-bit floats. `f32` uses 32-bit floats and gives the value as a JavaScript number.
- In TypeScript, `Complex`, `NK`, `Derivatives`, `Material`, `ParsedFormula`, `ParsedTable` and `Rows` describe these shapes.

```js
console.log(m.f32.conrady(0.55, 1.5, 0.004, 0.0001));
```

```text
1.5080832242965698
```

The endings `F32`, `I64` and `Ratio` are available on both precision objects.
`F32` rounds each real input with `Math.fround` and runs the native single precision calculation.
Its numeric outputs are single precision numbers, including fields of result objects.
`I64` takes signed 64-bit `bigint` integers. `Ratio` also takes `{ num, den }` records
with signed 64-bit `bigint` parts; integers and ratios may be mixed, including in rows.
A zero denominator or an out-of-range integer throws `MaterialsOpticalError`.
Rounded forms reject an integer that cannot be represented exactly as a JavaScript number,
including `9007199254740993n` (2^53 + 1). Other ratios are rounded to floating point.
Exact forms return a reduced, frozen `{ num, den }` record with a positive denominator.
Their intermediate and output integers have arbitrary precision.
An index or formula number stays a JavaScript number.
`RatioInput`, `Ratio`, `RatioRows` and `IntegerRows` describe these inputs in TypeScript.

```js
console.log(m.f64.photonEnergyEvF32(2));
console.log(m.f64.wavenumberPerCmI64(2n));
console.log(m.f64.wavenumberPerCmRatio({ num: 3n, den: 2n }));
```

```text
0.6199209690093994
{ num: 5000n, den: 1n }
{ num: 20000n, den: 3n }
```

Forms follow the shared number-form list. `groupIndexRatio`, `groupIndexI64`,
`nkFromPermittivityRatio` and `nkFromPermittivityI64` are absent because that list marks
them unavailable. Text parsing has only plain and F32 forms; lookup by name or index
has no real-number forms. No array form needs allocation by the core library:
the wrapper copies numbers to its existing caller-owned WebAssembly buffer.
`absorptionCoefficientBatchF32`, `absorptionCoefficientBatchRatio`,
`absorptionCoefficientBatchI64`, `photonEnergyEvBatchF32`, `photonEnergyEvBatchRatio`
and `photonEnergyEvBatchI64` are unavailable because this binding has no batch output
slice or nested batch-error transport. Use the scalar functions for each value.

## Accuracy

The tests ran the WebAssembly module and the native build of the library on the same test inputs. They compared the two results bit by bit.
The largest difference is 0: every result has the same bits.
This shows that the WebAssembly build and the JavaScript code add no error on those inputs.
It does not extend the accuracy of the library to other inputs.

The batch functions are in the Rust library only.
Not in this language: absorption_coefficient_batch, photon_energy_ev_batch, batch_kernel
## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-materials-optical/blob/main/CHANGELOG.md).

### Unreleased

- This page now has a section for each function, with inputs, result, errors and a checked example.

### JavaScript 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/materials-optical`.
- It has a WebAssembly module and a JavaScript wrapper. A Node example is checked by the tests.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-materials-optical/issues).

## Technical notes

This part is for people who build or check the package.

- The JavaScript wrapper in `materials-optical.js` has a table of members. Each member has a function name, argument names and a result shape. The wrapper writes the arguments as numbers into the memory of the module, calls it and reads the result list back.
- The module has no imports. The replay test checks this.
- The test `wasm/tests/replay.mjs` replays the native fixture results through the wrapper and compares every bit and every error field.
- The test `wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it.
- The full text is in the [WebAssembly document](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
