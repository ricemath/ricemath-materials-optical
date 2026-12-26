# ricemath-materials-optical

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you how light moves through glass, crystal, gas and metal. You give it a wavelength (the colour of the light) and a material, and it gives back the [refractive index](https://en.wikipedia.org/wiki/Refractive_index): the number that tells how much the material bends light.

**What you can do with it:**

- Get the refractive index of a glass or crystal at one wavelength from its fitted numbers, with [sellmeier](#sellmeier), [cauchy](#cauchy) or [evaluate](#evaluate).
- Look up one of the 13 built-in materials, such as fused silica or sapphire, and get its index with [find](#find) and [refractive_index](#refractive_index).
- Load a data file from the <abbr title="An open online database of the optical data of many materials. Its files use YAML text.">refractiveindex.info</abbr> database with [parse_formula](#parse_formula) or [parse_tabulated](#parse_tabulated), then use the data with [evaluate](#evaluate) or [interpolate_nk](#interpolate_nk).
- Get the slope of the index curve with [sellmeier_derivatives](#sellmeier_derivatives), then the [group index](https://en.wikipedia.org/wiki/Group_velocity) with [group_index](#group_index) and the pulse spreading with [group_velocity_dispersion](#group_velocity_dispersion).
- Model how a metal answers light with [drude](#drude), [lorentz](#lorentz), [drude_lorentz](#drude_lorentz) or [brendel_bormann](#brendel_bormann), then turn the result into `n` and `k` with [nk_from_permittivity](#nk_from_permittivity).
- Convert between `n` and `k` and the [permittivity](https://en.wikipedia.org/wiki/Permittivity), the absorption coefficient, the photon energy and the wavelength with [permittivity_from_nk](#permittivity_from_nk), [absorption_coefficient](#absorption_coefficient), [photon_energy_ev](#photon_energy_ev) and [wavelength_um](#wavelength_um).
- Sort glasses by how much they spread colours with [abbe_number](#abbe_number).
- Convert many values at once in Rust with [absorption_coefficient_batch](#absorption_coefficient_batch) and [photon_energy_ev_batch](#photon_energy_ev_batch).

**Who uses it:**

- Optical engineers who design a [lens](https://en.wikipedia.org/wiki/Lens). They need the index of each glass at each colour to predict how the lens bends and spreads light.
- Fibre-optic engineers. They need the group index and the dispersion to estimate how fast and how much a pulse spreads in an [optical fibre](https://en.wikipedia.org/wiki/Optical_fiber).
- Designers of [optical coatings](https://en.wikipedia.org/wiki/Optical_coating). They need `n` and `k` of each layer.
- Materials scientists. They compare a new material, or a metal model, with measured data.
- Students who check a hand calculation of dispersion.

**Main topics:**

- [Refractive index](https://en.wikipedia.org/wiki/Refractive_index): how much a material slows down and bends light. The functions give it for a given wavelength.
- [Dispersion](https://en.wikipedia.org/wiki/Dispersion_%28optics%29): the index changes with the colour. This is why a prism makes a rainbow.
- [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation): the main fit of the index of a glass. The library also has the other eight formulas of the database, for example [Cauchy's equation](https://en.wikipedia.org/wiki/Cauchy%27s_equation).
- [Permittivity](https://en.wikipedia.org/wiki/Permittivity): how a material answers an electric field. Its real part tells how much light bends. Its imaginary part tells how much light the material absorbs.
- [Drude model](https://en.wikipedia.org/wiki/Drude_model) and [Lorentz oscillator model](https://en.wikipedia.org/wiki/Lorentz_oscillator_model): simple pictures of free and bound electrons that give the permittivity of a metal or a glass.
- [Group velocity](https://en.wikipedia.org/wiki/Group_velocity) and [group velocity dispersion](https://en.wikipedia.org/wiki/Group_velocity_dispersion): how fast a pulse of light travels and how much it spreads.
- [Abbe number](https://en.wikipedia.org/wiki/Abbe_number): one number that tells how much a glass spreads colours.
- [Linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation): a straight line between two measured points. The library uses it for tables of measured `n` and `k`.

**A small example.** This call gives the index of a model material that has one resonance, at a wavelength of 2 micrometres. The sum is `n^2 = 1 + 1.25 * 4 / (4 - 1)`. The result is the square root of 8/3, which is about 1.633. This is a test number from the library, not a real material.

```rust
use ricemath_materials_optical::sellmeier;
let n = sellmeier(2.0_f64, 0.0, &[[1.25, 1.0]]).unwrap();
assert!((n - (1.0_f64 + 5.0 / 3.0).sqrt()).abs() <= 4.0 * f64::EPSILON); // n = 1.633...
```

The library has 13 built-in materials. It reads data files from the open refractiveindex.info database. The wavelength is in micrometres unless a function says otherwise.

## Words to know

- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** A number that tells how much a material slows down light. Air is close to 1. Glass is about 1.5.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** The length of one wave of light. It sets the colour. This library mostly uses [micrometres](https://en.wikipedia.org/wiki/Micrometre) (um). One um is one millionth of a metre.
- **[Dispersion](https://en.wikipedia.org/wiki/Dispersion_%28optics%29):** The change of the refractive index with the colour of the light. It is why a prism makes a rainbow.
- **[Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation):** A well-known fit that gives the refractive index of a glass from a few fitted numbers.
- **[Cauchy's equation](https://en.wikipedia.org/wiki/Cauchy%27s_equation), Conrady and Herzberger formulas:** Other fits that give the refractive index from a few fitted numbers. Conrady and Herzberger have no Wikipedia article; each is explained at its function.
- **[Relative permittivity](https://en.wikipedia.org/wiki/Permittivity):** A complex number that tells how a material answers an electric field. Its real part tells how much light bends. Its imaginary part tells how much light the material absorbs.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** A number with two parts, a real part and an imaginary part.
- **[Extinction coefficient](https://en.wikipedia.org/wiki/Attenuation_coefficient) (`k`):** A number that tells how strongly a material absorbs light. It has no unit.
- **[Absorption coefficient](https://en.wikipedia.org/wiki/Attenuation_coefficient):** How fast light fades inside a material, per unit of length.
- **[Drude model](https://en.wikipedia.org/wiki/Drude_model):** A model of the free electrons in a metal.
- **[Lorentz model](https://en.wikipedia.org/wiki/Lorentz_oscillator_model):** A model of bound electrons, which behave like small springs with a resonance.
- **[Resonance](https://en.wikipedia.org/wiki/Resonance):** A frequency at which a material absorbs much light.
- **[Plasma frequency](https://en.wikipedia.org/wiki/Plasma_frequency):** The frequency below which a metal reflects light.
- **[Damping](https://en.wikipedia.org/wiki/Damping):** How fast a resonance loses energy. More damping gives a wider absorption band.
- **<abbr title="A model of a metal that spreads each resonance with a Gaussian curve. It gives wide, smooth absorption bands.">Brendel-Bormann model</abbr>:** A model of a metal that spreads each resonance with a [Gaussian curve](https://en.wikipedia.org/wiki/Gaussian_function).
- **[Faddeeva function](https://en.wikipedia.org/wiki/Faddeeva_function):** A special function of a complex number. The Brendel-Bormann model uses it.
- **[Group index](https://en.wikipedia.org/wiki/Group_velocity):** The index that sets the speed of a pulse of light, not of one wave.
- **[Group velocity dispersion](https://en.wikipedia.org/wiki/Group_velocity_dispersion):** How much a pulse spreads out as it travels.
- **[Abbe number](https://en.wikipedia.org/wiki/Abbe_number):** A number that tells how much a glass spreads colours. A high number means a small spread.
- **[Photon](https://en.wikipedia.org/wiki/Photon) and [electron volt](https://en.wikipedia.org/wiki/Electronvolt) (eV):** A photon is one particle of light. An electron volt is a small unit of energy.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** The rate of change of a value. Here it is the change of the index for a small change of the wavelength.
- **[Power series](https://en.wikipedia.org/wiki/Power_series):** A sum of terms like `c lambda^p`. Some formulas of the database are power series.
- **[Pole](https://en.wikipedia.org/wiki/Pole_%28complex_analysis%29):** A wavelength at which a fraction has a zero denominator. The function then has no value and gives an error.
- **<abbr title="An open online database of the optical data of many materials. Its files use YAML text.">refractiveindex.info</abbr>:** An open database of material data. This library uses its nine formula types and its file layout.
- **[YAML](https://en.wikipedia.org/wiki/YAML):** A plain text file layout. The database files use it.

## How the parts fit together

The functions come in groups. Most calls follow one of these paths:

- **Index from a formula.** Start with the coefficients of a material. Call a formula function ([sellmeier](#sellmeier), [sellmeier2](#sellmeier2), [polynomial](#polynomial), [formula4](#formula4), [cauchy](#cauchy), [conrady](#conrady), [herzberger](#herzberger), [gas](#gas), [retro](#retro), [exotic](#exotic)). Or call [evaluate](#evaluate) with the formula number and let it choose.
- **Index of a built-in material.** [find](#find) or [material](#material) gives a record. [refractive_index](#refractive_index) gives `n` at a wavelength inside the range of the record.
- **Index from a data file.** [parse_formula](#parse_formula) reads a formula entry, and [evaluate](#evaluate) uses it. [parse_tabulated](#parse_tabulated) reads a table, and [interpolate_nk](#interpolate_nk) gives `n` and `k`.
- **Models of light and electrons.** [drude](#drude), [lorentz](#lorentz), [drude_lorentz](#drude_lorentz) and [brendel_bormann](#brendel_bormann) give the permittivity. [nk_from_permittivity](#nk_from_permittivity) turns it into `n` and `k`. [permittivity_from_nk](#permittivity_from_nk) goes the other way.
- **Numbers that describe the dispersion.** [sellmeier_derivatives](#sellmeier_derivatives) gives `n` and two derivatives. [group_index](#group_index), [group_velocity_dispersion](#group_velocity_dispersion) and [dispersion_parameter](#dispersion_parameter) use them. [abbe_number](#abbe_number) needs the index at three colours.
- **Absorption and energy.** [absorption_coefficient](#absorption_coefficient) needs `k` and the wavelength. [photon_energy_ev](#photon_energy_ev) and [wavelength_um](#wavelength_um) convert between wavelength and energy. The batch functions do the same for many values.

![A map of the usual order of calls: data to formula functions to the index, a table to interpolate_nk, a model to the permittivity and then to n and k, and n and k to the absorption coefficient.](../images/call-map.svg)

The next drawing shows the idea of dispersion. The index changes with the wavelength, and the slope of that curve is the first derivative that [sellmeier_derivatives](#sellmeier_derivatives) gives.

![A graph of refractive index against wavelength. The curve falls from blue on the left to red on the right, and a tangent line shows the negative slope. Illustration, not to scale.](../images/dispersion-curve.svg)

The last drawing shows how `n` and `k` relate to the permittivity, which [nk_from_permittivity](#nk_from_permittivity) and [permittivity_from_nk](#permittivity_from_nk) convert.

![The complex index n plus i k as an arrow in the complex plane, and its square, the permittivity, with real part n squared minus k squared and imaginary part 2 n k. Illustration, not to scale.](../images/nk-permittivity.svg)

## Refractive index from a dispersion formula

A refractive index tells you how much a material slows down light. It changes with the colour (wavelength) of the light. These functions give that index from a set of fitted numbers.

### sellmeier

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

**Method:** It adds one strength-over-resonance term for each pair and takes the square root.

**More detail:** The result is the refractive index `n` of a glass or crystal at your wavelength. The [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation) models the material as a set of resonances. Each pair `[b, c]` adds one resonance: `n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c^2)`. Here `c` is the wavelength of the resonance, in the unit of `lambda` (micrometres for refractiveindex.info data). The code writes each fraction in a stable form, so that it keeps its accuracy close to a resonance. At a resonance itself the function gives an error.

**How it fits:** Use [sellmeier2](#sellmeier2) when the database lists formula 2, which has squared resonances. Use [sellmeier_derivatives](#sellmeier_derivatives) when you also need the slope. [evaluate](#evaluate) calls this function for formula 1.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### sellmeier2

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

**Method:** It adds one term for each pair and takes the square root.

**More detail:** Formula 2 has the same shape as formula 1, but `c` is the square of the resonance wavelength: `n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c)`. For refractiveindex.info data, `c` is in micrometres squared. A negative `c` is allowed. The code finds each denominator with a [fused multiply-add](https://en.wikipedia.org/wiki/Multiply–accumulate_operation), which rounds only once. A term with a zero denominator gives an error. The idea is the [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation) of the first form.

**How it fits:** Use [sellmeier](#sellmeier) when `c` is the resonance wavelength itself. [evaluate](#evaluate) picks this function for formula 2.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### sellmeier_derivatives

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

**Method:** It differentiates the Sellmeier sum term by term.

**More detail:** The function gives three numbers: the index `n`, its first [derivative](https://en.wikipedia.org/wiki/Derivative) `dn/dlambda` (the slope of the index curve) and its second derivative `d2n/dlambda2` (how fast that slope changes). The index equals the result of [sellmeier](#sellmeier). The first derivative uses the inverse of the wavelength unit. The second uses the inverse square. The code differentiates each term of the [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation) by hand, so no step size is needed. In the library test for a silica-like glass at 1.55 um, `n` is between 1.44 and 1.45, and both derivatives are below 0.

**How it fits:** Pass `n` and `dn/dlambda` to [group_index](#group_index). Pass `d2n/dlambda2` to [group_velocity_dispersion](#group_velocity_dispersion) or [dispersion_parameter](#dispersion_parameter).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### polynomial

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

**Method:** It adds each coefficient times the wavelength to its power, and takes the square root.

**More detail:** Formula 3 gives the square of the index as a [power series](https://en.wikipedia.org/wiki/Power_series) in the wavelength: `n^2 = a + sum c lambda^p`. Each pair is a coefficient `c` and a power `p`, which may be negative or not whole. A zero coefficient skips its term. The function then takes the square root. When the sum is not above 0 there is no real index, and the function gives an error. Test numbers: `a = 1` and one term `[2, 2]` at `lambda = 2` give `n^2 = 9` and `n = 3`.

**How it fits:** [formula4](#formula4) is the longer form of the same idea. [evaluate](#evaluate) calls this function for formula 3.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### formula4

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

**Method:** It adds two rational terms and a power series, and takes the square root.

**More detail:** Formula 4 is the general form of the database. It adds two [rational](https://en.wikipedia.org/wiki/Rational_function) terms and four power terms to `C1`, and the sum is `n^2`: `C1 + C2 lambda^C3 / (lambda^2 - C4^C5) + C6 lambda^C7 / (lambda^2 - C8^C9) + C10 lambda^C11 + C12 lambda^C13 + C14 lambda^C15 + C16 lambda^C17`. The array `c` holds `C1` to `C17` in order. A term with a zero coefficient is skipped, so a zero numerator never meets a zero denominator. Then the function takes the square root. Test numbers: when only `C1 = 2.25` is not zero, `n = 1.5`.

**How it fits:** [polynomial](#polynomial) is the short form (formula 3). [evaluate](#evaluate) calls this function for formula 4 and fills missing coefficients with 0.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### cauchy

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

**Method:** It adds each coefficient times the wavelength to its power.

**More detail:** [Cauchy equation](https://en.wikipedia.org/wiki/Cauchy%27s_equation) is an old and simple fit for glass: `n = a + sum c lambda^p`. Here the sum is `n` itself, not `n^2` (compare [polynomial](#polynomial)). Each pair is a coefficient and a power. With no terms, `n = a`. Test numbers: `a = 1.5` and one term `[0.25, -2]` at 2 um give `n = 1.5 + 0.25 / 4 = 1.5625`. A result that is not above 0 gives an error.

**How it fits:** [conrady](#conrady) and [herzberger](#herzberger) are other fits for glass. [evaluate](#evaluate) calls this function for formula 5.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### conrady

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

**Method:** It adds a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.

**More detail:** The <abbr title="A fit for the index of a glass with three numbers: a constant, a term in 1/lambda and a term in 1/lambda to the power 3.5.">Conrady formula</abbr> is `n = a + b / lambda + c / lambda^3.5`, with `lambda` in micrometres. The number `a` is the index at a very long wavelength. The numbers `b` and `c` set how the index changes with the colour. Test numbers: when `b = c = 0`, `n = a`. A result that is not above 0 gives an error.

**How it fits:** [cauchy](#cauchy) is the general power series. [herzberger](#herzberger) is another fit, with six numbers.

**Sources:** no work in the register. Not complete: the Conrady source is named by title only in the spec and is not in the register; not read.

### herzberger

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

**Method:** It adds two rational terms and three power terms.

**More detail:** The <abbr title="A fit for the index of a glass with six numbers. It uses a helper L = 1 / (lambda^2 - 0.028) and powers of lambda^2.">Herzberger formula</abbr> uses a helper `L = 1 / (lambda^2 - 0.028)`, with `lambda` in micrometres. The index is `n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6`. The constant 0.028 is part of the formula. At `lambda^2 = 0.028` the helper has no value, so the function gives an error. Test numbers: when only `C1` is not zero, `n = C1`.

**How it fits:** [cauchy](#cauchy) and [conrady](#conrady) are simpler fits. [evaluate](#evaluate) calls this function for formula 7.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### gas

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

**Method:** It adds one resonance term for each pair to the constant.

**More detail:** Formula 6 is made for gases, where the index is close to 1. It gives `n = 1 + a + sum b / (c - lambda^-2)`. Each pair `[b, c]` is a strength and a resonance, written with the inverse square of the wavelength. A zero denominator gives an error. The built-in records `air_ciddor` and `air_peck_reeder` use this formula. Test numbers: with no terms, `a = 0.25` gives `n = 1.25`.

**How it fits:** [retro](#retro) and [exotic](#exotic) are the two other special forms. [refractive_index](#refractive_index) uses this formula for the two air records.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### retro

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

**Method:** It solves the Lorentz-Lorenz form for the index.

**More detail:** Formula 8 uses the form of the [Lorentz–Lorenz equation](https://en.wikipedia.org/wiki/Lorentz–Lorenz_equation): `(n^2 - 1) / (n^2 + 2) = r`, with `r = C1 + C2 lambda^2 / (lambda^2 - C3) + C4 lambda^2`. The function finds `r` first. Then it solves for `n^2 = (1 + 2 r) / (1 - r)` and takes the square root. When `r` is 1 or more, there is no real answer, so the function gives an error. Test numbers: with four zeros, `r = 0` and `n = 1`.

**How it fits:** [gas](#gas) and [exotic](#exotic) are the other special forms. [evaluate](#evaluate) calls this function for formula 8.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### exotic

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

**Method:** It adds a constant, a resonance term and a ratio term, and takes the square root.

**More detail:** Formula 9 gives `n^2 = C1 + C2 / (lambda^2 - C3) + C4 (lambda - C5) / ((lambda - C5)^2 + C6)`. The first fraction is a resonance term. The second is a ratio term. The function takes the square root of the sum. A zero denominator, or a sum that is not above 0, gives an error. Test numbers: when `C2 = C4 = 0` and `C1 = 2.25`, `n = 1.5`.

**How it fits:** [gas](#gas) and [retro](#retro) are the other special forms. [evaluate](#evaluate) calls this function for formula 9.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### evaluate

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

**Method:** It sends the numbers to the function for that formula.

**More detail:** The database names its nine fits with the numbers 1 to 9: 1 and 2 are Sellmeier, 3 is a polynomial, 4 is the general form, 5 is Cauchy, 6 is for gases, 7 is Herzberger, 8 is the Lorentz–Lorenz form and 9 is the exotic form. The function checks the number, fills the coefficients `C1`, `C2`, ... with zeros up to 17, and calls the matching function. For formulas 1, 2, 3, 5 and 6, `C1` is `a` and the next numbers form the pairs `[C2, C3]`, `[C4, C5]`, and so on; a pair whose first number is 0 is left out. Errors of the chosen function pass through unchanged. Test numbers: formula 1 with the one coefficient `3` at 1 um gives `n = sqrt(1 + 3) = 2`.

**How it fits:** Get the formula number and the coefficients from [parse_formula](#parse_formula) or from a [material](#material) record. [refractive_index](#refractive_index) calls this function for a built-in record.

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

## Built-in materials, data files and tables

These functions work with the 13 built-in material records, with text files that you load, and with tables.

### material

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

**Method:** It reads one place in the table of records.

**More detail:** A record holds a name, a formula number, the coefficients, a wavelength range in micrometres and the paper that gives the numbers. The 13 records are `fused_silica` ([fused quartz](https://en.wikipedia.org/wiki/Fused_quartz)), `sapphire_ordinary` and `sapphire_extraordinary` ([sapphire](https://en.wikipedia.org/wiki/Sapphire); the two names are the two [birefringence](https://en.wikipedia.org/wiki/Birefringence) directions), `calcium_fluoride`, `barium_fluoride`, `magnesium_fluoride_ordinary`, `magnesium_fluoride_extraordinary`, `zinc_selenide`, `silicon`, `diamond`, `yttrium_aluminium_garnet`, `air_ciddor` and `air_peck_reeder`. The place runs from 0 to 12. A later place gives nothing.

**How it fits:** Use [find](#find) to look up a record by name. Pass the record to [refractive_index](#refractive_index).

**Sources:** definition in this library, see the method section.

### find

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

**Method:** It compares the name with the name of each record.

**More detail:** The name must match exactly, for example `fused_silica` or `air_ciddor`. Capital letters and spaces count, so `Fused Silica` finds nothing. The function gives a reference to the record, which lives for the whole program, or nothing. It never changes the record.

**How it fits:** Use [material](#material) to walk the records by place. Pass the record to [refractive_index](#refractive_index).

**Sources:** definition in this library, see the method section.

### refractive_index

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

**Method:** It checks the range and then runs the formula of the record.

**More detail:** The function first checks that the wavelength is inside the range of the record, end points included. For `fused_silica`, the range is 0.21 to 6.7 um. The function does not extrapolate: a wavelength outside the range is an error, because the paper gives no data there. Then it copies the coefficients and calls [evaluate](#evaluate). Test: for the first record, at the middle of its range, `n` is finite and above 0.

**How it fits:** Get the record with [find](#find) or [material](#material). For your own coefficients, call [evaluate](#evaluate) or one formula function such as [sellmeier](#sellmeier).

**Sources:** `polyanskiy2024` (2024), constants, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### interpolate_nk

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

**Method:** It draws a straight line between the two rows that surround the wavelength.

**More detail:** A table row is `[wavelength, n, k]`. The function finds the two rows that surround your wavelength and draws a straight line between them, for `n` and for `k` separately ([linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation)). At a row, you get that row exactly. The wavelength must lie between the first and the last row: the function does not extrapolate. The result is the complex number `n + i k`, where `k` is the [extinction coefficient](https://en.wikipedia.org/wiki/Attenuation_coefficient). Test numbers: the rows `[1, 1.5, 0.25]` and `[2, 2.5, 0.75]` at 1.5 give `n = 2.0` and `k = 0.5`.

**How it fits:** Load the rows with [parse_tabulated](#parse_tabulated). Pass `k` to [absorption_coefficient](#absorption_coefficient). For formula data, use [evaluate](#evaluate) instead.

**Sources:** definition in this library, see the method section.

### parse_formula

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

**Method:** It reads the first formula entry with a small reader for the YAML subset of the database.

**More detail:** The function reads a file in the layout of the refractiveindex.info database, which uses a small part of [YAML](https://en.wikipedia.org/wiki/YAML). It looks for the line `DATA:` and takes the first item whose type starts with `formula `. The item needs a formula number from 1 to 9, a `wavelength_range` of two numbers (the first above 0 and below the second), and 1 to 17 `coefficients`. Missing coefficients are 0. The function allocates no memory: the reference text is a slice of your text. Test: the text `formula 5`, range `1 2` and coefficient `3` gives a count of 1 and `C1 = 3`.

**How it fits:** Pass the formula number and the coefficients to [evaluate](#evaluate). For a file with a table, use [parse_tabulated](#parse_tabulated).

**Sources:** `riidocs` (no year), see-also, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### parse_tabulated

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

**Method:** It reads the rows in order and writes them into the space that you give.

**More detail:** The function reads the first item of type `tabulated nk` or `tabulated n` after the line `DATA:`. Each data line has 3 numbers (wavelength, `n`, `k`) or 2 numbers (wavelength, `n`; then `k` is 0). The wavelengths must rise. The function checks the whole text first and writes into `out` only after every row is good. A text error comes before the error for a too small `out`. Test: two rows of type `tabulated n` give a count of 2, and the second row has `n = 1.75`.

**How it fits:** Pass the rows to [interpolate_nk](#interpolate_nk). For a file with a formula, use [parse_formula](#parse_formula).

**Sources:** `riidocs` (no year), see-also, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

## Models of light and electrons

These functions give the relative permittivity of a material. The relative permittivity says how the material answers an electric field. It is a complex number: the real part tells how much light bends, and the imaginary part tells how much light the material absorbs.

### drude

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

**Method:** It subtracts the free-electron term from the high-frequency value.

**More detail:** The [Drude model](https://en.wikipedia.org/wiki/Drude_model) treats the electrons of a metal as free particles that an electric field pushes and that collide with the lattice. The permittivity is `eps = eps_inf - omega_p^2 / (omega (omega + i gamma))`. Here `omega_p` is the plasma frequency and `gamma` is the damping. The real part of the result tells how much light bends. The imaginary part tells how much light the metal absorbs. Test numbers: `omega = 1`, `eps_inf = 1`, `omega_p = 2` and `gamma = 1` give `eps = -1 + 2 i` exactly.

**How it fits:** [lorentz](#lorentz) models bound electrons. [drude_lorentz](#drude_lorentz) combines free and bound electrons. Turn the result into `n` and `k` with [nk_from_permittivity](#nk_from_permittivity).

**Sources:** `rakic1998` (1998), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### lorentz

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

**Method:** It adds one resonance term for each row to the high-frequency value.

**More detail:** The [Lorentz oscillator model](https://en.wikipedia.org/wiki/Lorentz_oscillator_model) treats each bound electron as a small mass on a spring. It has a resonance frequency and a damping. The permittivity is `eps = eps_inf + sum A / (w^2 - omega^2 - i g omega)`, with one row `[A, w, g]` for each oscillator. Near `w` the imaginary part is large: this is an absorption band. With no damping, the denominator is 0 at `omega = w`, and the function gives an error. Test numbers: with no oscillators, `eps = eps_inf`.

**How it fits:** [drude](#drude) models free electrons. [drude_lorentz](#drude_lorentz) combines both. Turn the result into `n` and `k` with [nk_from_permittivity](#nk_from_permittivity).

**Sources:** `rakic1998` (1998), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### drude_lorentz

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

**Method:** It follows the model of Rakic and others: a free-electron term plus one bound term for each row.

**More detail:** This is the form of Rakic and others: `eps = 1 - f0 omega_p^2 / (omega (omega + i gamma0)) + sum f omega_p^2 / (w^2 - omega^2 - i omega g)`. The first term is the [Drude model](https://en.wikipedia.org/wiki/Drude_model). Each row `[f, w, g]` adds one [Lorentz oscillator](https://en.wikipedia.org/wiki/Lorentz_oscillator_model). The same plasma frequency `omega_p` scales every term. Test numbers: with `omega_p = 0` and no rows, `eps = 1`.

**How it fits:** [drude](#drude) and [lorentz](#lorentz) have one kind of term each, and [brendel_bormann](#brendel_bormann) widens each band. Turn the result into `n` and `k` with [nk_from_permittivity](#nk_from_permittivity).

**Sources:** `rakic1998` (1998), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### brendel_bormann

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping, width]`. The strength is finite. The resonance and the damping are not negative. The width is above 0.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

**Method:** It averages many Lorentz bands with a Gaussian spread, using the Faddeeva function.

**More detail:** Each oscillator has a centre frequency `wj`, a damping `g` and a width `s`. Instead of one sharp resonance, the model averages many resonances whose centres follow a [Gaussian](https://en.wikipedia.org/wiki/Gaussian_function) curve of width `s`. The average has a closed form that uses the [Faddeeva function](https://en.wikipedia.org/wiki/Faddeeva_function). The result is a wide, smooth absorption band. The free-electron term is the same as in [drude_lorentz](#drude_lorentz). Test numbers: with `omega_p = 0` and no rows, `eps = 1`.

**How it fits:** [drude_lorentz](#drude_lorentz) has the same inputs without the width. Use this function when narrow bands fit the data badly. Turn the result into `n` and `k` with [nk_from_permittivity](#nk_from_permittivity).

**Sources:** `rakic1998` (1998), formula, locator missing, not read; `brendel1992` (1992), formula, locator missing, not read; `weideman1994` (1994), algorithm, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

## Conversions of optical numbers

These functions change one optical quantity into another.

### nk_from_permittivity

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

**Method:** It takes the complex square root of the permittivity.

**More detail:** The complex refractive index `n + i k` is the square root of the permittivity (see [complex number](https://en.wikipedia.org/wiki/Complex_number)). The function takes the root with `k` not negative. It picks its formula by the sign of the real part. In this way the small part of the answer keeps its accuracy for a metal. A permittivity of 0 gives `n = 0` and `k = 0`. Test numbers: `eps = -4` gives `n = 0` and `k = 2`.

**How it fits:** The inverse is [permittivity_from_nk](#permittivity_from_nk). Call it after [drude](#drude), [lorentz](#lorentz), [drude_lorentz](#drude_lorentz) or [brendel_bormann](#brendel_bormann). Pass `k` to [absorption_coefficient](#absorption_coefficient).

**Sources:** derived in this library, see the method section.

### permittivity_from_nk

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

**Method:** It squares the complex index `n + i k`.

**More detail:** The permittivity is the square of the complex index: `eps = (n + i k)^2`. The real part is `(n - k)(n + k)` and the imaginary part is `2 n k`. The function needs `n` and `k` not negative. Test numbers: `n = 2` and `k = 0` give `eps = 4`. See also [permittivity](https://en.wikipedia.org/wiki/Permittivity).

**How it fits:** The inverse is [nk_from_permittivity](#nk_from_permittivity). Use this function to compare measured `n` and `k` with a model such as [lorentz](#lorentz).

**Sources:** derived in this library, see the method section.

### absorption_coefficient

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies `k` by 4 pi and divides by the wavelength.

**More detail:** The result is `alpha = 4 pi k / lambda`. It tells how fast light fades inside the material (see the [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer–Lambert_law)). The unit of `alpha` is the inverse of the unit of `lambda`. For `lambda` in micrometres, `alpha` is per micrometre. Test numbers: a medium with `k = 0` gives `alpha = 0`.

**How it fits:** Get `k` from [nk_from_permittivity](#nk_from_permittivity) or [interpolate_nk](#interpolate_nk). For many values at once, use [absorption_coefficient_batch](#absorption_coefficient_batch).

**Sources:** derived in this library, see the method section.

### photon_energy_ev

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

**Method:** It divides a constant by the wavelength.

**More detail:** The energy of one [photon](https://en.wikipedia.org/wiki/Photon) is `E = h c / lambda`. In these units, `E = HC / lambda_um`, with `HC = 1.2398419843320025` eV um. The code gets this constant from the exact SI values of `h`, `c` and `e`. So a wavelength of 1 um gives about 1.2398 eV (an [electronvolt](https://en.wikipedia.org/wiki/Electronvolt) is a small unit of energy). The wavelength is the vacuum wavelength. Test: going to energy and back gives the same wavelength within 1e-12.

**How it fits:** The inverse is [wavelength_um](#wavelength_um). For many values at once, use [photon_energy_ev_batch](#photon_energy_ev_batch).

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

### wavelength_um

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

**Method:** It divides a constant by the energy.

**More detail:** This is the inverse of [photon_energy_ev](#photon_energy_ev): `lambda = HC / E`, with `HC = 1.2398419843320025` eV um. A photon of 1.2398 eV has a vacuum wavelength of about 1 um. See [photon energy](https://en.wikipedia.org/wiki/Photon_energy). Test: going to wavelength and back gives the same energy within 1e-12.

**How it fits:** The inverse is [photon_energy_ev](#photon_energy_ev). Use the result as the wavelength for [refractive_index](#refractive_index) or [sellmeier](#sellmeier).

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

## Derived numbers

These functions give numbers that describe how the index changes with the colour of the light. You give them the index and its derivatives (rates of change) from the same model.

### group_index

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It subtracts the wavelength times the rate of change from the index.

**More detail:** The group index is `n_g = n - lambda dn/dlambda`. A pulse of light travels at the [group velocity](https://en.wikipedia.org/wiki/Group_velocity), which is the speed of light in vacuum divided by `n_g`. A single wave travels at the speed divided by `n`. The code uses one fused multiply-add, so it rounds once. Test numbers: `lambda = 2`, `n = 1.5` and `dn_dlambda = -0.25` give `n_g = 2`.

**How it fits:** Get `n` and `dn_dlambda` from [sellmeier_derivatives](#sellmeier_derivatives). The next step is [group_velocity_dispersion](#group_velocity_dispersion).

**Sources:** derived in this library, see the method section.

### group_velocity_dispersion

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength cubed and divides by a multiple of the speed of light squared.

**More detail:** The result is `beta2 = lambda^3 d2n / (2 pi c^2)`, in ps^2/km, with `lambda` in um, the second derivative in 1/um^2 and `c = 299.792458` um/ps. [Group velocity dispersion](https://en.wikipedia.org/wiki/Group_velocity_dispersion) says that the colours of one pulse travel at different speeds, so the pulse gets longer. Test numbers: a zero second derivative gives zero.

**How it fits:** Get `d2n_dlambda2` from [sellmeier_derivatives](#sellmeier_derivatives). [dispersion_parameter](#dispersion_parameter) gives the same effect in the units of telecom. [group_index](#group_index) uses the first derivative.

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

### dispersion_parameter

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

**Method:** It multiplies the second derivative by the wavelength and divides by the speed of light, with a minus sign.

**More detail:** The result is `D = -(lambda / c) d2n`, in ps/(nm km), with `lambda` in um, the second derivative in 1/um^2 and `c = 299.792458` um/ps. Telecom engineers give the [chromatic dispersion](https://en.wikipedia.org/wiki/Chromatic_dispersion) of a fibre in these units. Test numbers: a zero second derivative gives zero.

**How it fits:** Get `d2n_dlambda2` from [sellmeier_derivatives](#sellmeier_derivatives). [group_velocity_dispersion](#group_velocity_dispersion) gives the same effect in ps^2/km.

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

### abbe_number

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

**Method:** It divides `n_d - 1` by `n_f - n_c`.

**More detail:** The [Abbe number](https://en.wikipedia.org/wiki/Abbe_number) is `V = (n_d - 1) / (n_f - n_c)`. You give the indices at three standard colours, the [Fraunhofer lines](https://en.wikipedia.org/wiki/Fraunhofer_lines) d (yellow), F (blue) and C (red). A glass with a high `V` spreads the colours little. A glass with a low `V` spreads them much. If `n_f` equals `n_c`, the function gives an error. Test numbers: `n_d = 2`, `n_f = 1.5` and `n_c = 1` give `V = 2`.

**How it fits:** Get the three indices from [refractive_index](#refractive_index) or [sellmeier](#sellmeier), one call for each colour. [group_index](#group_index) and [dispersion_parameter](#dispersion_parameter) are other measures of dispersion.

**Sources:** definition in this library, see the method section.

## Batch functions (Rust only)

### absorption_coefficient_batch

**In plain words:** Computes the absorption for each pair of extinction coefficient and wavelength.

**More detail:** The function takes the slices `k` and `lambda` and an output slice `out`. All three have the same length, or the function gives a `BatchError` and writes nothing. Each place of `out` holds a result or an error, so one bad value does not stop the others. The arithmetic follows the order of [absorption_coefficient](#absorption_coefficient).

**How it fits:** It does the work of [absorption_coefficient](#absorption_coefficient) for many values. [batch_kernel](#batch_kernel) tells which code runs it.

**Sources:** Same method as `absorption_coefficient`.

### photon_energy_ev_batch

**In plain words:** Converts each vacuum wavelength in micrometres to photon energy in eV.

**More detail:** The function takes a slice of wavelengths in um and an output slice of the same length. Each place of `out` holds a result or an error, so one bad value does not stop the others. A different length gives a `BatchError` and nothing is written.

**How it fits:** It does the work of [photon_energy_ev](#photon_energy_ev) for many values. [batch_kernel](#batch_kernel) tells which code runs it.

**Sources:** Same method as `photon_energy_ev`.

### batch_kernel

**In plain words:** Tells you which implementation runs the batch functions.

**More detail:** The answer is one of `scalar`, `avx2` or `neon`. Without the cargo feature `simd`, it is always `scalar`. With the feature, it is `neon` on ARM64 and `avx2` on an x86-64 processor that runs AVX2. The call allocates nothing.

**How it fits:** Use it to see which code runs [absorption_coefficient_batch](#absorption_coefficient_batch) and [photon_energy_ev_batch](#photon_energy_ev_batch).

**Sources:** definition in this library, see the method section.


## More functions of the C library

These functions are in the C library and in the language folders. Each has a section on the page of its language. Units: wavelength in um, energy in eV, wavenumber in 1/cm, frequency in THz. A rejected input gives the error kind `InvalidInput`; an answer that does not exist gives `NoValue`.

### extinction_coefficient

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

**Inputs:** `alpha` in 1/um, `lambda` in um.

**Result:** k, no unit.

**Example:** 0.25 and 0.1 give 0.0019894367886486917.

**It fails when:** a number is not finite, or the answer overflows.

**Sources:** derived in this library, see the method section.

### wavenumber_per_cm

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

**Inputs:** `lambda_um` in um.

**Result:** 1/cm.

**Example:** 0.1 gives 100000.

**It fails when:** the wavelength is not finite or is too small.

**Sources:** definition in this library, see the method section.

### wavelength_from_wavenumber_um

**In plain words:** Gives the wavelength in um from a wavenumber.

**Inputs:** `wavenumber_per_cm` in 1/cm.

**Result:** um.

**Example:** 100000 gives 0.1.

**It fails when:** the wavenumber is not finite or is too small.

**Sources:** definition in this library, see the method section.

### frequency_thz

**In plain words:** Gives the frequency in THz from a wavelength.

**Inputs:** `lambda_um` in um.

**Result:** THz.

**Example:** 0.1 gives 2997.92458.

**It fails when:** the wavelength is not finite or is too small.

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

### wavelength_from_frequency_um

**In plain words:** Gives the wavelength in um from a frequency.

**Inputs:** `frequency_thz` in THz.

**Result:** um.

**Example:** 2997.92458 gives 0.1.

**It fails when:** the frequency is not finite or is too small.

**Sources:** no work in the register. Not complete: constant from memory; the source of the constant was not read.

### cauchy_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs (coefficient, exponent) as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### conrady_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, `b`, `c`. The C signature is `double lambda, double a, double b, double c, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** no work in the register. Not complete: derived from the Conrady formula, whose source is not in the register and was not read.

### herzberger_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### gas_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### retro_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 4 coefficients as an array. The C signature is `double lambda, const double (*c)[4], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### exotic_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 6 coefficients as an array. The C signature is `double lambda, const double (*c)[6], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### polynomial_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um, `a`, then the pairs as an array and its length. The C signature is `double lambda, double a, const double (*terms)[2], size_t terms_len, double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### formula4_derivatives

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:** `lambda` in um and the 17 coefficients as an array. The C signature is `double lambda, const double (*c)[17], double (*out)[3], RmMaterialsopticalErrorDetail *detail`.

**Result:** `out` is an array of 3 number items: n, dn/dlambda in 1/um and d2n/dlambda2 in 1/um2.

**It fails when:** an input is not finite, the wavelength is outside the formula, or the answer is not a number. The status kind is 1 (rejected input) or 2 (no value).

**Sources:** `riidocs` (no year), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### tauc_lorentz

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

**Inputs:** `energy`, `e0`, `c` and `eg` in eV; `eps_inf` and `a` have no unit.

**Result:** the real and imaginary parts, the real and imaginary parts of the permittivity.

**It fails when:** an input is not finite, or the answer is not a number.

**Sources:** `jellison1996` (1996), formula, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).

### kk_eps1

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.

**Inputs:** `energy` in eV, `eps_inf`, and a table of pairs (energy in eV, imaginary part) as an array of number and its pair count.

**Result:** the real part, no unit.

**It fails when:** an input is not finite, the table has fewer than 2 pairs, or the energy is not positive.


Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch.

**Sources:** no work in the register. Not complete: no source named; the full derivation from the Kramers-Kronig integral is not written.

### parse_formula, parse_tabulated and find

**In plain words:** These are listed above with their own sections. In COBOL they take the text and its length by reference and by value. A text that is not a data file gives `InvalidInput`.

## Numbers with uncertainty

Use the plain function when you only need a number. Read the
[guide to numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) for the words and
examples. To include a standard
uncertainty, replace each real argument with `Measured::new(value, std_dev)`.
The arguments stay in the same order and retain their units. Exact arguments use
`Measured::exact(value)`. For example:

```rust
use ricemath_materials_optical::{optical, uncertain::Measured};
let plain = optical::photon_energy_ev(0.55_f64)?;
let measured = optical::photon_energy_ev_u(Measured::new(0.55_f64, 0.001)?)?;
assert_eq!(plain.to_bits(), measured.value.to_bits());
# Ok::<(), Box<dyn core::error::Error>>(())
```

Each `_propagate` form accepts fixed arrays of values and standard deviations,
then an optional correlation matrix. It returns all partial derivatives in that
same argument order, including exact inputs. The matrix must be finite,
symmetric and positive semidefinite, with diagonal entries 1. `None` means
independent inputs. Standard deviations and gradients calculate in f64 and f32
rounds once; nominal results retain every bit of the corresponding plain call.

`near_limit` names the first affected input when its two-standard-deviation
interval reaches a positive/nonnegative limit, leaves a material range, or
crosses a formula seam. Read the warning in the result or its Display text.
Nominal domain errors retain the plain error and its text. A complex result has
independent `re` and `im` fields; Conrady derivatives have `n`, `dn`, `d2n` fields.
Each field is either a result or `Unavailable` with a reason. A single-output
call, or a call with no available fields, returns an error. A nonfinite slope
is unavailable when its input is uncertain; `_propagate` requires every slope
to be finite, even for exact inputs. All-exact `_u` inputs give zero uncertainty.

These functions have no finite jumps on their accepted domains. Smooth formula
seams have zero limiting step and identical full gradients, so their corner
estimate needs no step inflation. Rejected domain boundaries have no invented
outside value. Uncertainties are first-order estimates; near a zero gradient,
nonlinear variation may need direct sampling.

| Plain function (module) | Measured form | Full gradient form | Limits and seams |
|---|---|---|---|
| `cauchy::conrady` | `conrady_u` | `conrady_propagate` | Positive wavelength; Conrady n must stay positive; zero coefficients have their full analytic slopes. |
| `cauchy::conrady_derivatives` | `conrady_derivatives_u` | `conrady_derivatives_propagate` | Positive wavelength; Conrady n must stay positive; zero coefficients have their full analytic slopes. |
| `derived::group_index` | `group_index_u` | `group_index_propagate` | Positive lambda and n; dn_dlambda finite. |
| `derived::group_velocity_dispersion` | `group_velocity_dispersion_u` | `group_velocity_dispersion_propagate` | Positive lambda; second derivative finite. |
| `derived::dispersion_parameter` | `dispersion_parameter_u` | `dispersion_parameter_propagate` | Positive lambda; second derivative finite. |
| `derived::abbe_number` | `abbe_number_u` | `abbe_number_propagate` | Positive indices; warning if the correlated interval of n_f - n_c reaches its excluded pole. |
| `optical::permittivity_from_nk` | `permittivity_from_nk_u` | `permittivity_from_nk_propagate` | Nonnegative n and k; n=k is smooth. |
| `optical::nk_from_permittivity` | `nk_from_permittivity_u` | `nk_from_permittivity_propagate` | Inputs are eps.re and eps.im, with eps.im nonnegative; the seam eps.re=0 is smooth; the origin has no finite slope and is unavailable. |
| `optical::absorption_coefficient` | `absorption_coefficient_u` | `absorption_coefficient_propagate` | Nonnegative k and positive lambda. |
| `optical::photon_energy_ev` | `photon_energy_ev_u` | `photon_energy_ev_propagate` | Positive inputs as in the plain call. |
| `optical::wavelength_um` | `wavelength_um_u` | `wavelength_um_propagate` | Positive inputs as in the plain call. |
| `optical::extinction_coefficient` | `extinction_coefficient_u` | `extinction_coefficient_propagate` | Nonnegative alpha and positive lambda. |
| `optical::wavenumber_per_cm` | `wavenumber_per_cm_u` | `wavenumber_per_cm_propagate` | Positive inputs as in the plain call. |
| `optical::wavelength_from_wavenumber_um` | `wavelength_from_wavenumber_um_u` | `wavelength_from_wavenumber_um_propagate` | Positive inputs as in the plain call. |
| `optical::frequency_thz` | `frequency_thz_u` | `frequency_thz_propagate` | Positive inputs as in the plain call. |
| `optical::wavelength_from_frequency_um` | `wavelength_from_frequency_um_u` | `wavelength_from_frequency_um_propagate` | Positive inputs as in the plain call. |
| `oscillator::drude` | `drude_u` | `drude_propagate` | Positive omega, nonnegative omega_p and gamma; corner warning at omega=gamma using their correlated difference. |
| `oscillator::tauc_lorentz` | `tauc_lorentz_u` | `tauc_lorentz_propagate` | Positive energy, e0, c; nonnegative a, eg; c < 2 e0. Corners at energy=eg and a=0. Warn on the correlated energy-eg and c-2 e0 intervals. |
| `materials::refractive_index` | `refractive_index_u` | `refractive_index_propagate` | Inclusive material wavelength range; only wavelength is measured; fixed coefficients select the formula. |

## Uncertain form of each function

The plain call comes first and does not change. This table has one line for each function that has an
uncertain form. Each line names the uncertain call, the limits and corners that give a warning, and the
jumps where an output is unavailable. The [guide](../guide/numbers-with-an-uncertainty.md) explains the
words.

| Function | Uncertain form | Warning (limit or corner) | Output unavailable |
|---|---|---|---|
| `conrady` | `conrady_u` | Wavelength within 2 standard deviations of 0; n within 2 of 0 | None. It has one output: a failure is an error. |
| `conrady_derivatives` | `conrady_derivatives_u` | The same limits as `conrady` | A field with a slope that is not finite. No jumps. |
| `group_index` | `group_index_u` | `lambda` or `n` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `group_velocity_dispersion` | `group_velocity_dispersion_u` | `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `dispersion_parameter` | `dispersion_parameter_u` | `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `abbe_number` | `abbe_number_u` | An index near 0; the interval of `n_f - n_c` reaches 0 (the pole) | None. One output: a failure is an error. |
| `permittivity_from_nk` | `permittivity_from_nk_u` | `n` or `k` within 2 standard deviations of 0; `n = k` is smooth | A field with a slope that is not finite |
| `nk_from_permittivity` | `nk_from_permittivity_u` | `eps.im` near 0; the corner `eps.re = 0` is smooth | At `(0, 0)` the slope is not finite: the output is unavailable |
| `absorption_coefficient` | `absorption_coefficient_u` | `k` or `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `photon_energy_ev` | `photon_energy_ev_u` | `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `wavelength_um` | `wavelength_um_u` | `energy_ev` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `extinction_coefficient` | `extinction_coefficient_u` | `alpha` or `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `wavenumber_per_cm` | `wavenumber_per_cm_u` | `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `wavelength_from_wavenumber_um` | `wavelength_from_wavenumber_um_u` | The wavenumber within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `frequency_thz` | `frequency_thz_u` | `lambda` within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `wavelength_from_frequency_um` | `wavelength_from_frequency_um_u` | The frequency within 2 standard deviations of 0 | None. One output: a failure is an error. |
| `drude` | `drude_u` | `omega` near 0; the corner `omega = gamma` (the larger `+/-` is given) | A field with a slope that is not finite |
| `tauc_lorentz` | `tauc_lorentz_u` | The corners `energy = eg` and `a = 0`; `c` near `2 e0` | A field with a slope that is not finite |
| `refractive_index` | `refractive_index_u` | The wavelength within 2 standard deviations of an end of the range of the record | None. One output: a failure is an error. |

These functions take plain numbers only: `sellmeier`, `sellmeier2`, `sellmeier_derivatives`, `polynomial`,
`polynomial_derivatives`, `formula4`, `formula4_derivatives`, `cauchy`, `cauchy_derivatives`, `herzberger`,
`herzberger_derivatives`, `gas`, `gas_derivatives`, `retro`, `retro_derivatives`, `exotic`,
`exotic_derivatives`, `evaluate`, `lorentz`, `drude_lorentz`, `brendel_bormann`, `interpolate_nk`,
`kk_eps1`, `parse_formula`, `parse_tabulated`, `find`, `material` and the batch functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The `Measured`, `Uncertain`, `Warning` and `Unavailable` types are shared by the ricemath libraries (`ricemath_core::measured`).
