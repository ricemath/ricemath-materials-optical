# ricemath-materials-optical, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/pages/under-construction.md#vb)

This library calculates how light moves through glass, crystal, gas and metal. It answers one question: how much does a material bend, slow down and absorb light of a given colour? An optical engineer needs this answer to design a lens, a coating or a fibre. A materials scientist needs it to compare materials.

This page is for the R package `ricemathmaterialsoptical`. It gives you 46 functions of the library. Each function takes numbers and gives back numbers.

## Install

You need R 4.0 or newer, a C compiler and the Rust toolchain. Build the C library once, then install the package from the folder `r` of the source:

```sh
cargo build --release -p ricemath-materials-optical-capi
R CMD INSTALL r
```

If the C library is somewhere else, set `RICEMATH_CAPI_INCLUDE` to the folder of its header and `RICEMATH_CAPI_LIB` to the folder of its library before you run `R CMD INSTALL`.

Then load it:

```r
library(ricemathmaterialsoptical)
```

## Quick start

All wavelengths are in micrometres (um). The numbers below are test numbers, not a material fit.

```r
library(ricemathmaterialsoptical)
terms <- rbind(c(1.25, 1.0))
cat(sprintf("Sellmeier n=%.15g\n", sellmeier(2.0, 0.0, terms)))
cat(sprintf("Conrady n=%.15g\n", conrady(2.0, 1.5, 0.25, 0.0)))
eps <- drude(1.0, 1.0, 2.0, 1.0)
cat(sprintf("Drude eps=%.15g + i %.15g\n", Re(eps), Im(eps)))
cat(sprintf("Group index=%.15g\n", group_index(2.0, 1.5, -0.1)))
tryCatch(photon_energy_ev(0.0), error = function(e) cat(conditionMessage(e), "\n"))
```

It prints:

```text
Sellmeier n=1.63299316185545
Conrady n=1.625
Drude eps=-1 + i 2
Group index=1.7
photon_energy_ev: invalid_input in lambda_um (must be finite and greater than 0)
```

## How to read an error

A function that gets input it cannot use stops with an R error of class `ricemath_error`. R itself goes on, so you can catch the error with `tryCatch`. The message names the function, the kind of error and the input that is wrong. The error object also holds these parts:

- `status`: the number from the C library.
- `kind`: the name of the kind, such as `invalid_input`.
- `field`: the name of the input that is wrong.
- `reason`: a short text that says why.

```r
res <- tryCatch(photon_energy_ev(0.0), ricemath_error = function(e) e)
res$kind
res$field
```

## Words to know

- **Refractive index:** A number that tells how much a material slows down light. Air is close to 1. Glass is about 1.5.
- **Wavelength:** The length of one wave of light. It sets the colour. This library mostly uses micrometres (um).
- **Complex number:** A number with two parts, a real part and an imaginary part. R gives it as a `complex` value.
- **Relative permittivity:** A complex number that tells how a material answers an electric field.

A list of pairs, for example `terms`, is a matrix with one row for each pair. A list of oscillators is a matrix with one row for each oscillator. A derivative function gives a named vector `n`, `dn`, `d2n`: the value, the first and the second derivative with respect to the wavelength. Materials are counted from 0.

## Functions

### sellmeier

```r
sellmeier(lambda, a, terms)
```

**In plain words:** Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is the strength (any finite number). `c` is the resonance, in the unit of the wavelength squared (finite, not negative).

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; or the sum has no real square root.

### sellmeier2

```r
sellmeier2(lambda, a, terms)
```

**In plain words:** Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. Both numbers are finite. A negative `c` is allowed.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

### cauchy

```r
cauchy(lambda, a, terms)
```

**In plain words:** Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

### conrady

```r
conrady(lambda, a, b, c)
```

**In plain words:** Tells you the refractive index from the three Conrady numbers of a glass.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the three Conrady numbers. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

### herzberger

```r
herzberger(lambda, coefficients)
```

**In plain words:** Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

### gas

```r
gas(lambda, a, terms)
```

**In plain words:** Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[strength, resonance]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

### retro

```r
retro(lambda, coefficients)
```

**In plain words:** Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 4 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

### exotic

```r
exotic(lambda, coefficients)
```

**In plain words:** Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 6 coefficients. Each is finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

### polynomial

```r
polynomial(lambda, a, terms)
```

**In plain words:** Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset. Any finite number.
- `terms`: a list of `[coefficient, power]` pairs. Both are finite.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

### formula4

```r
formula4(lambda, coefficients)
```

**In plain words:** Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: 17 coefficients. Each is finite. The 4th and the 8th are also not negative.

**Result:** The refractive index, a number without a unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

### evaluate

```r
evaluate(formula, coefficients, lambda)
```

**In plain words:** Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.

**Inputs:**

- `formula`: the formula number, from 1 to 9.
- `coefficients`: the list `C1`, `C2` and so on. At most 17 numbers. Missing numbers count as 0.
- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.

**Result:** The refractive index, a number without a unit.

**It fails when:** The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

### sellmeier_derivatives

```r
sellmeier_derivatives(lambda, a, terms)
```

**In plain words:** Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: a constant offset, no unit. Any finite number.
- `terms`: a list of `[b, c]` pairs. `b` is finite. `c` is finite and not negative.

**Result:** Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit.

**It fails when:** A wavelength is not finite or not above 0; a coefficient is not finite; a `c` is negative; the wavelength equals the root of a `c`; the sum has no real square root; or a derivative is not finite.

### cauchy_derivatives

```r
cauchy_derivatives(lambda, a, terms)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a matrix or list with one row `[coefficient, power]` per term. All numbers are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### conrady_derivatives

```r
conrady_derivatives(lambda, a, b, c)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the coefficients. Any finite numbers.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### herzberger_derivatives

```r
herzberger_derivatives(lambda, coefficients)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `coefficients`: a numeric vector of 6 coefficients. All are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### gas_derivatives

```r
gas_derivatives(lambda, a, terms)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a matrix or list with one row `[coefficient, power]` per term. All numbers are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### retro_derivatives

```r
retro_derivatives(lambda, coefficients)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `coefficients`: a numeric vector of 4 coefficients. All are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### exotic_derivatives

```r
exotic_derivatives(lambda, coefficients)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `coefficients`: a numeric vector of 6 coefficients. All are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### polynomial_derivatives

```r
polynomial_derivatives(lambda, a, terms)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a matrix or list with one row `[coefficient, power]` per term. All numbers are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### formula4_derivatives

```r
formula4_derivatives(lambda, coefficients)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `coefficients`: a numeric vector of 17 coefficients. All are finite.

**Result:** A named vector of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.


Example:

```r
terms <- rbind(c(0.01, 2.0))
d <- cauchy_derivatives(2.0, 1.5, terms)
cat(sprintf("Cauchy n=%.15g dn=%.15g d2n=%.15g\n", d[["n"]], d[["dn"]], d[["d2n"]]))
d <- conrady_derivatives(2.0, 1.5, 0.25, 0.0)
cat(sprintf("Conrady n=%.15g dn=%.15g d2n=%.15g\n", d[["n"]], d[["dn"]], d[["d2n"]]))
```

It prints:

```text
Cauchy n=1.54 dn=0.04 d2n=0.02
Conrady n=1.625 dn=-0.0625 d2n=0.0625
```

### group_index

```r
group_index(lambda, n, dn_dlambda)
```

**In plain words:** Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `n`: the refractive index. Finite and greater than 0.
- `dn_dlambda`: the rate of change of `n` with the wavelength. Finite. It uses the inverse of the wavelength unit.

**Result:** The group index, no unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### group_velocity_dispersion

```r
group_velocity_dispersion(lambda, d2n_dlambda2)
```

**In plain words:** Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The group velocity dispersion.

**It fails when:** An input breaks its rule; or the result is not finite.

### dispersion_parameter

```r
dispersion_parameter(lambda, d2n_dlambda2)
```

**In plain words:** Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).

**Inputs:**

- `lambda`: the wavelength. Finite and greater than 0.
- `d2n_dlambda2`: the second rate of change of `n` with the wavelength. Finite.

**Result:** The dispersion parameter.

**It fails when:** An input breaks its rule; or the result is not finite.

### abbe_number

```r
abbe_number(n_d, n_f, n_c)
```

**In plain words:** Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.

**Inputs:**

- `n_d`: the index at the yellow d line. Finite and greater than 0.
- `n_f`: the index at the blue F line. Finite and greater than 0.
- `n_c`: the index at the red C line. Finite and greater than 0.

**Result:** The Abbe number, no unit.

**It fails when:** An input breaks its rule; `n_f` equals `n_c`; or the result is not finite.

### nk_from_permittivity

```r
nk_from_permittivity(eps)
```

**In plain words:** Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use it after a model of light and electrons.

**Inputs:**

- `eps`: the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.

**Result:** A complex number: `n` (real part) and `k` (imaginary part).

**It fails when:** A part of the input breaks its rule; or a part of the result is not finite.

### permittivity_from_nk

```r
permittivity_from_nk(n, k)
```

**In plain words:** Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it to go from measured data to a model.

**Inputs:**

- `n`: the refractive index. Finite, not negative.
- `k`: the extinction coefficient, no unit. Finite, not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### absorption_coefficient

```r
absorption_coefficient(k, lambda)
```

**In plain words:** Tells you how fast light fades inside a material, per unit of length. Use it when you know `k` and the wavelength.

**Inputs:**

- `k`: the extinction coefficient, no unit. Finite, not negative.
- `lambda`: the wavelength, in any unit of length. Finite and greater than 0.

**Result:** The absorption per unit of length of the wavelength unit.

**It fails when:** An input breaks its rule; or the result is not finite.

### photon_energy_ev

```r
photon_energy_ev(lambda_um)
```

**In plain words:** Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in micrometres (um). Finite and greater than 0.

**Result:** The energy in eV.

**It fails when:** The wavelength breaks its rule; or the result is not finite.

### wavelength_um

```r
wavelength_um(energy_ev)
```

**In plain words:** Tells you the wavelength of light in micrometres (um), when you know the photon energy.

**Inputs:**

- `energy_ev`: the photon energy, in eV. Finite and greater than 0.

**Result:** The vacuum wavelength in um.

**It fails when:** The energy breaks its rule; or the result is not finite.

### extinction_coefficient

```r
extinction_coefficient(alpha, lambda)
```

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

**Inputs:**

- `alpha`: the absorption coefficient, in 1/um. Finite.
- `lambda`: the wavelength, in um. Finite and greater than 0.

**Result:** The extinction coefficient `k`, no unit.

**It fails when:** A number is not finite; or the result overflows.

### wavenumber_per_cm

```r
wavenumber_per_cm(lambda_um)
```

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in um. Finite and greater than 0.

**Result:** The wavenumber, in 1/cm.

**It fails when:** The wavelength is not finite or is too small.

### wavelength_from_wavenumber_um

```r
wavelength_from_wavenumber_um(wavenumber_per_cm)
```

**In plain words:** Gives the wavelength in um from a wavenumber.

**Inputs:**

- `wavenumber_per_cm`: the wavenumber, in 1/cm. Finite and greater than 0.

**Result:** The vacuum wavelength, in um.

**It fails when:** The wavenumber is not finite or is too small.

### frequency_thz

```r
frequency_thz(lambda_um)
```

**In plain words:** Gives the frequency in THz from a wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in um. Finite and greater than 0.

**Result:** The frequency, in THz.

**It fails when:** The wavelength is not finite or is too small.

### wavelength_from_frequency_um

```r
wavelength_from_frequency_um(frequency_thz)
```

**In plain words:** Gives the wavelength in um from a frequency.

**Inputs:**

- `frequency_thz`: the frequency, in THz. Finite and greater than 0.

**Result:** The vacuum wavelength, in um.

**It fails when:** The frequency is not finite or is too small.


Example:

```r
cat(sprintf("wavenumber=%.15g\n", wavenumber_per_cm(0.1)))
cat(sprintf("wavelength=%.15g\n", wavelength_from_wavenumber_um(100000)))
cat(sprintf("frequency=%.15g\n", frequency_thz(0.1)))
cat(sprintf("wavelength=%.15g\n", wavelength_from_frequency_um(2997.92458)))
cat(sprintf("k=%.15g\n", extinction_coefficient(0.25, 0.1)))
```

It prints:

```text
wavenumber=100000
wavelength=0.1
frequency=2997.92458
wavelength=0.1
k=0.00198943678864869
```

### drude

```r
drude(omega, eps_inf, omega_p, gamma)
```

**In plain words:** Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `omega_p`: the plasma frequency. Finite, not negative.
- `gamma`: the damping. Finite, not negative. All frequencies use the same unit.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a result is not finite.

### lorentz

```r
lorentz(omega, eps_inf, oscillators)
```

**In plain words:** Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `eps_inf`: the permittivity at very high frequency. Any finite number.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### drude_lorentz

```r
drude_lorentz(omega, omega_p, f0, gamma0, oscillators)
```

**In plain words:** Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping]`. The strength is finite. The other two are finite and not negative.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

### brendel_bormann

```r
brendel_bormann(omega, omega_p, f0, gamma0, oscillators)
```

**In plain words:** Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.

**Inputs:**

- `omega`: the frequency. Finite and greater than 0.
- `omega_p`: the plasma frequency. Finite, not negative.
- `f0`: the strength of the free-electron term. Finite, not negative.
- `gamma0`: the damping of that term. Finite, not negative.
- `oscillators`: rows of `[strength, resonance frequency, damping, width]`. The strength is finite. The resonance and the damping are not negative. The width is above 0.

**Result:** The complex relative permittivity.

**It fails when:** An input breaks its rule; or a part of the result is not finite.

### tauc_lorentz

```r
tauc_lorentz(energy, eps_inf, a, e0, c, eg)
```

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

**Inputs:**

- `energy`, `e0`, `c`, `eg`: energies, in eV. Finite.
- `eps_inf`, `a`: no unit. Finite.

**Result:** The permittivity, a complex number (real and imaginary parts).

**It fails when:** An input is not finite; or the answer is not a number.


Example:

```r
eps <- tauc_lorentz(2.0, 1.0, 50.0, 3.0, 1.0, 1.5)
cat(sprintf("Tauc-Lorentz eps=%.6g + i %.6g\n", Re(eps), Im(eps)))
```

It prints:

```text
Tauc-Lorentz eps=7.31503 + i 0.646552
```

### interpolate_nk

```r
interpolate_nk(lambda, table)
```

**In plain words:** Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `table`: rows of `[wavelength, n, k]`. The wavelength is above 0 and rises from row to row. `n` and `k` are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.

**Result:** A complex number: `n` (the real part) and `k` (the imaginary part).

**It fails when:** The wavelength is outside the table; a row breaks its rule; the table has fewer than 2 rows; or the wavelengths do not rise.

### kk_eps1

```r
kk_eps1(energy, eps_inf, table)
```

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.

**Inputs:**

- `energy`: the photon energy, in eV. Finite and greater than 0.
- `eps_inf`: no unit. Finite.
- `table`: a matrix with one row `[energy, imaginary part]` per point. Energies are in eV.

**Result:** The real part of the permittivity, no unit.

**It fails when:** An input is not finite; the table has fewer than 2 pairs; or the energy is not positive.


Example:

```r
table <- rbind(c(1.0, 0.5), c(2.0, 1.0), c(3.0, 0.5))
cat(sprintf("eps1=%.15g\n", kk_eps1(1.5, 1.0, table)))
```

It prints:

```text
eps1=1.57678574562211
```

### parse_tabulated

```r
parse_tabulated(text, capacity = 4096L)
```

**In plain words:** Reads the text of a data file that holds a table of wavelength, `n` and `k`. Use it to load measured data for `interpolate_nk`.

**Inputs:**

- `text`: the file text with rows of three numbers.
- `out`: a space for the rows that you give. It must be large enough.

**Result:** The number of rows that it wrote into `out`.

**It fails when:** The text is not in the expected form; rows are missing; the wavelengths do not rise; or `out` is too small.

### parse_formula

```r
parse_formula(text)
```

**In plain words:** Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.

**Inputs:**

- `text`: the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.

**Result:** An entry with the formula number, the range, 17 coefficients, the count and the reference.

**It fails when:** The text is not in the expected form; a field is missing; or a number is not finite.

### material

```r
material(index)
```

**In plain words:** Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.

**Inputs:**

- `index`: the place in the list, from 0 to 12.

**Result:** The record, or nothing when the place does not exist.

**It fails when:** It never fails. It gives nothing for an index of 13 or more.

### refractive_index

```r
refractive_index(index, lambda_um)
```

**In plain words:** Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.

**Inputs:**

- `material`: a record from `find` or `material`.
- `lambda_um`: the wavelength, in micrometres (um). Finite and inside the range of the record.

**Result:** The refractive index, a number without a unit.

**It fails when:** The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

### find

```r
find_material(name)
```

**In plain words:** Gives you a built-in material record by its name. Use it when you know the name.

**Inputs:**

- `name`: the exact name of the record. Capital letters and spaces count.

**Result:** The record, or nothing when the name is not in the table.

**It fails when:** It never fails. It gives nothing for an unknown name.

## Uncertain values

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, correlated inputs and the limits of the method.

This section is for readers who measure their inputs. The calls above do not change. A plain number gives the same result, the same type and the same error as before. The package needs no extra package.

You bring your own class for a number with an uncertainty. The class needs two S3 methods, `nominal()` and `std_dev()`. It also needs the operators `+`, `-` and `*` for your class. A method `covariance(x, y)` is optional. It tells the library that two inputs are correlated. The same object used in two inputs counts as fully correlated.

A plain call and an uncertain call, side by side:

```r
library(ricemathmaterialsoptical)
# A plain call.
group_index(0.8, 1.5, -0.1)
# The same call with a measured wavelength. `lambda` is your own S3 object.
group_index(lambda, 1.5, -0.1)
```

The second call gives a result of your class. Its `nominal()` is the plain result. Its `std_dev()` follows from the slope of the function at the inputs. A function with more than one output (`drude`, `permittivity_from_nk`, `nk_from_permittivity`, `tauc_lorentz`, `conrady_derivatives`) gives a list of class `uncertain_fields`. A field with no usable uncertainty is `NA`. The list `unavailable(x)` gives the reason for each such field, and printing shows it.

Subtract two results that use the same input, and the correlation stays: the standard deviation follows the combined slope. An input near a limit gives a warning of class `near_limit`. It names the input. An input that C rejects gives an error of class `ricemath_error` with the input name in `field`. A result with no usable uncertainty at all is an error. Arrays do not take measured numbers: call the function once for each value.

## Not in this package

The batch functions are not in this package. Call the single functions in a loop or with `Vectorize`.

Not in this language: absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch.

## Number types

The package works with 64-bit numbers (R `double`). It has no 32-bit variants.

## Release notes

- 0.1.0: first release. It has 31 functions for dispersion formulas, derivatives, permittivity models, conversions, tables and the built-in materials.

## Source

The source of this package is in [the folder r of the repository](https://github.com/ricemath/ricemath-materials-optical/tree/main/r).

## Technical notes

The gate (`tools/gate.sh`) installs the package into a temporary library and runs the testthat tests of `r/tests` with `Rscript`. It stops with an error when `Rscript`, `R` or `testthat` is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
