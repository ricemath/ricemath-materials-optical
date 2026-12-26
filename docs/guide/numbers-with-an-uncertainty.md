# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

## When to use it

Use this page when you measured an input and you know how far off it can be. You then get the result and
how far off the result can be. If you do not have such a number, use the plain call. You do not need
anything on this page to use the library.

## Without uncertainty nothing changes

The plain call does not change. It has the same arguments, the same type, the same error messages and the
same result bits as before. It is no slower. It has no new argument, and there is nothing more to install.
To add an uncertainty later, you change the call in one small way: for each input, you give one measured
number (a value and its `std_dev`), in the same order as in the plain call.

## What std_dev means

`std_dev` is the standard deviation of an input: a typical size of its error. It has the unit of the
input. A `std_dev` of 0 means that the input is exact. If all inputs are exact, the `std_dev` of the
result is 0. The `value` of the result has the same bits as the result of the plain call.

A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`.

## One example in each language

The function is `absorption_coefficient`. The wavelength is in micrometres (um). Here `k` is 0.1 with a
`std_dev` of 0.002, and the wavelength is 1.0 with a `std_dev` of 0.01.

### Rust

| Plain | Uncertain |
|---|---|
| `optical::absorption_coefficient(0.1_f64, 1.0)?` | `optical::absorption_coefficient_u(k, lambda)?` |

```rust
use ricemath_materials_optical::{optical, uncertain::Measured};
let plain = optical::absorption_coefficient(0.1_f64, 1.0)?;
let k = Measured::new(0.1_f64, 0.002)?;
let lambda = Measured::new(1.0_f64, 0.01)?;
let measured = optical::absorption_coefficient_u(k, lambda)?;
println!("{plain}");
println!("{} {}", measured.value, measured.std_dev);
```

```text
1.2566370614359172
1.2566370614359172 0.028099258924162908
```

### JavaScript

The inputs count as independent: there is no way to say that two inputs are linked in this call.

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

### Python

| Plain | Uncertain |
|---|---|
| `om.group_index(0.8, 1.5, -0.1)` | `om.group_index(wavelength, 1.5, -0.1)` |

Here `wavelength` is your own object with the attributes `nominal` and `std_dev`.

### Java

| Plain | Uncertain |
|---|---|
| `MaterialsOptical.groupIndex(0.8, 1.5, -0.1)` | `MaterialsOptical.groupIndex(new Measured(0.8, 0.0001), new Measured(1.5, 0.0001), new Measured(-0.1, 0.0001)).output(0)` |

### C#

| Plain | Uncertain |
|---|---|
| `Optical.AbsorptionCoefficient(0.1, 1.0)` | `Optical.AbsorptionCoefficient(new Measured(0.1, 0.002), new Measured(1.0, 0.01))` |

The result has `Value`, `StdDev`, `Gradient` and `Warnings`. See the [C# page](../../csharp/README.md).

### Perl and MATLAB

The inputs count as independent. A call of the same name takes a value and a `std_dev` for each input. See
the [Perl page](../perl.md) and the [MATLAB page](../matlab.md) in the same words as the JavaScript page.

For every other language, see the section on uncertain inputs of its page, which is the last section of
the functions.

## A warning

An input can be close to the edge of its range: its value plus or minus 2 `std_dev` leaves the range. You
then get the whole result and a warning that names the input. It is not an error, and it is never silent.
A value that is outside its range is an error, as in the plain call.

### A warning in Rust

The wavelength is fine here. The `k` of 0.003 is close to 0, and its `std_dev` is 0.002.

```text
0.03769911184307752 +/- 0.02513556850308134 (warning: near_limit: k)
```

In JavaScript the warning is a name in `warnings` and a call of `console.warn`. In Python it is a
`NearLimitWarning`. In Java it is the result of `warning()`. In C# it is a text in `Warnings`.

Near a place where the formula changes (a corner), the larger `+/-` of the two sides is given, with the
same warning.

## An output that is unavailable

Some functions give more than one output. When one output has no usable `+/-` (a jump in the formula, or
a slope that is not finite), that output is unavailable and it comes with a reason. The other outputs are
normal. In Rust the field is `Unavailable`; in Python it is `None`, and a dict gives the reason; in
MATLAB it is NaN. If the function has only one output, or none is left, you get an error.

What to do then: use the nominal value from the plain call, move the input away from the point, or
lower its `std_dev`.

## Correlated inputs

Without more information, inputs count as independent. If two inputs are linked (for example, the same
measured number used twice), the result follows from the full gradient and a correlation matrix. In Rust
use the `_propagate` form: it takes arrays and an optional correlation matrix. In Python and R, use the
same object for the two inputs; the correlation stays. For JavaScript, Perl and MATLAB, use the gradient
and your own correlation.

## The method is first order

The `std_dev` of a result follows from the slope of the function at the nominal point. This is a first
order estimate. It is good when the `std_dev` of the inputs is small. Near a place where the slope is 0,
the real spread can be larger. Then compare with a direct test of a set of sample inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`, alias `num_core`), so a measured value goes from one library into another with no conversion.
