### extinction_coefficient

```fortran
code = rm_materialsoptical_extinction_coefficient(alpha, lambda, out, detail)
```

**In plain words:** Gives the extinction coefficient k from the absorption coefficient alpha (per um) and the wavelength (um).

**Inputs:**

- `alpha`: the absorption coefficient, in 1/um. Finite.
- `lambda`: the wavelength, in um. Finite and greater than 0.

**Result:** The extinction coefficient `k`, no unit.

**It fails when:** A number is not finite; or the result overflows.

### wavenumber_per_cm

```fortran
code = rm_materialsoptical_wavenumber_per_cm(lambda_um, out, detail)
```

**In plain words:** Gives the wavenumber in 1/cm from a wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in um. Finite and greater than 0.

**Result:** The wavenumber, in 1/cm.

**It fails when:** The wavelength is not finite or is too small.

### wavelength_from_wavenumber_um

```fortran
code = rm_materialsoptical_wavelength_from_wavenumber_um(wavenumber_per_cm, out, detail)
```

**In plain words:** Gives the wavelength in um from a wavenumber.

**Inputs:**

- `wavenumber_per_cm`: the wavenumber, in 1/cm. Finite and greater than 0.

**Result:** The vacuum wavelength, in um.

**It fails when:** The wavenumber is not finite or is too small.

### frequency_thz

```fortran
code = rm_materialsoptical_frequency_thz(lambda_um, out, detail)
```

**In plain words:** Gives the frequency in THz from a wavelength.

**Inputs:**

- `lambda_um`: the vacuum wavelength, in um. Finite and greater than 0.

**Result:** The frequency, in THz.

**It fails when:** The wavelength is not finite or is too small.

### wavelength_from_frequency_um

```fortran
code = rm_materialsoptical_wavelength_from_frequency_um(frequency_thz, out, detail)
```

**In plain words:** Gives the wavelength in um from a frequency.

**Inputs:**

- `frequency_thz`: the frequency, in THz. Finite and greater than 0.

**Result:** The vacuum wavelength, in um.

**It fails when:** The frequency is not finite or is too small.


Example of the new groups (conversions, derivatives, `tauc_lorentz` and `kk_eps1`):

```fortran
program more
  use, intrinsic :: iso_c_binding
  use ricemath_materialsoptical
  implicit none

  type(rm_error_detail) :: detail
  type(rm_complex) :: eps
  real(c_double) :: x, d(3), terms(2, 1), table(2, 3)
  integer(c_int32_t) :: code

  code = rm_materialsoptical_wavenumber_per_cm(0.1_c_double, x, detail)
  if (code /= RM_OK) error stop "no wavenumber"
  print "(a,f10.1)", "wavenumber: ", x
  code = rm_materialsoptical_frequency_thz(0.1_c_double, x, detail)
  if (code /= RM_OK) error stop "no frequency"
  print "(a,f10.5)", "frequency: ", x
  code = rm_materialsoptical_wavelength_from_frequency_um(2997.92458_c_double, x, detail)
  if (code /= RM_OK) error stop "no wavelength"
  print "(a,f6.3)", "wavelength: ", x

  terms(:, 1) = [0.01_c_double, 2.0_c_double]
  code = rm_materialsoptical_cauchy_derivatives(2.0_c_double, 1.5_c_double, terms, 1_c_size_t, d, detail)
  if (code /= RM_OK) error stop "no derivatives"
  print "(a,3f8.4)", "cauchy n, dn, d2n: ", d

  code = rm_materialsoptical_tauc_lorentz(2.0_c_double, 1.0_c_double, 50.0_c_double, 3.0_c_double, &
      1.0_c_double, 1.5_c_double, eps, detail)
  if (code /= RM_OK) error stop "no permittivity"
  print "(a,2f9.5)", "tauc_lorentz re, im: ", eps%re, eps%im

  table(:, 1) = [1.0_c_double, 0.5_c_double]
  table(:, 2) = [2.0_c_double, 1.0_c_double]
  table(:, 3) = [3.0_c_double, 0.5_c_double]
  code = rm_materialsoptical_kk_eps1(1.5_c_double, 1.0_c_double, table, 3_c_size_t, x, detail)
  if (code /= RM_OK) error stop "no eps1"
  print "(a,f9.5)", "kk_eps1: ", x
end program more
```

It prints:

<!-- expected output of fortran/example/more.f90 -->
```text
wavenumber:   100000.0
frequency: 2997.92458
wavelength:  0.100
cauchy n, dn, d2n:   1.5400  0.0400  0.0200
tauc_lorentz re, im:   7.31503  0.64655
kk_eps1:   1.57679
```

