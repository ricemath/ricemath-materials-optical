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
