## Uncertain inputs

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

