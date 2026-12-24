### Measured inputs

The members `conrady`, `conradyDerivatives`, `groupIndex`, `groupVelocityDispersion`, `dispersionParameter`, `abbeNumber`, `permittivityFromNk`, `absorptionCoefficient`, `photonEnergyEv`, `wavelengthUm`, `extinctionCoefficient`, `wavenumberPerCm`, `wavelengthFromWavenumberUm`, `frequencyThz`, `wavelengthFromFrequencyUm`, `drude`, `taucLorentz` and `refractiveIndex` also take measured inputs. The module exports `rm_materialsoptical_wasm_call_u(function)` and `rm_materialsoptical_wasm_call_f32_u(function)`. The argument list holds the nominal values, then the standard deviations (for `refractive_index`: the material index, the wavelength, its standard deviation). The result list holds, for each output, `value`, `std_dev`, a note and the gradient. The note is 0, or `1 + 256 (p + 1)` for a warning about input `p`, or `2 + 256 (p + 1)` for an unavailable output.

A plain call and a measured call, side by side:

```js
const plain = m.f64.photonEnergyEv(0.5);
const measured = m.f64.photonEnergyEv({ value: 0.5, stdDev: 0.005 });
console.log(plain, measured.value, measured.stdDev, measured.gradient[0]);
```

Plain calls do not change. Record inputs are independent: the wrapper uses the identity correlation matrix. For correlated inputs, take `gradient` and combine it with your own correlation matrix: the variance is `g^T C g`, with `C` the covariance matrix. Mixed numbers and records keep the plain argument order. A negative, infinite or NaN `stdDev` throws an error with `input` equal to `std_dev`. `node --test wasm/tests/measured.mjs` checks the calls against `tests/data/uncertain_reference.tsv`.

