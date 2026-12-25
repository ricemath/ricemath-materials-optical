### cauchy_derivatives

```fortran
code = rm_materialsoptical_cauchy_derivatives(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a 2 by `terms_len` array. Column `i` holds the coefficient and the power of term `i`. All numbers are finite.
- `terms_len`: the number of terms.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### conrady_derivatives

```fortran
code = rm_materialsoptical_conrady_derivatives(lambda, a, b, c, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`, `b`, `c`: the coefficients. Any finite numbers.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### herzberger_derivatives

```fortran
code = rm_materialsoptical_herzberger_derivatives(lambda, c, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: an array of 6 coefficients. All are finite.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### gas_derivatives

```fortran
code = rm_materialsoptical_gas_derivatives(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a 2 by `terms_len` array. Column `i` holds the coefficient and the power of term `i`. All numbers are finite.
- `terms_len`: the number of terms.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### retro_derivatives

```fortran
code = rm_materialsoptical_retro_derivatives(lambda, c, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: an array of 4 coefficients. All are finite.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### exotic_derivatives

```fortran
code = rm_materialsoptical_exotic_derivatives(lambda, c, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: an array of 6 coefficients. All are finite.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### polynomial_derivatives

```fortran
code = rm_materialsoptical_polynomial_derivatives(lambda, a, terms, terms_len, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `a`: the constant term. Any finite number.
- `terms`: a 2 by `terms_len` array. Column `i` holds the coefficient and the power of term `i`. All numbers are finite.
- `terms_len`: the number of terms.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

### formula4_derivatives

```fortran
code = rm_materialsoptical_formula4_derivatives(lambda, c, out, detail)
```

**In plain words:** Gives the refractive index n and its first and second derivatives with respect to the wavelength in um, from the dispersion formula of its name.

**Inputs:**

- `lambda`: the wavelength of the light, in micrometres (um). Finite and greater than 0.
- `c`: an array of 17 coefficients. All are finite.

**Result:** An array `out(3)` of three numbers: the index `n`, its first derivative `dn/dlambda` in 1/um and its second derivative `d2n/dlambda2` in 1/um2.

**It fails when:** An input is not finite; the wavelength is outside the formula; or the answer is not a number.

