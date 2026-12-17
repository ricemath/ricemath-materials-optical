program quickstart
  use, intrinsic :: iso_c_binding
  use ricemath_materialsoptical
  implicit none

  type(rm_error_detail) :: detail
  type(rm_optional_material) :: silica
  real(c_double) :: n
  integer(c_int32_t) :: code

  code = rm_materialsoptical_find("fused_silica", 12_c_size_t, silica, detail)
  if (code /= RM_OK .or. silica%present /= 1) error stop "no such material"

  code = rm_materialsoptical_refractive_index(silica%value, 0.5876_c_double, n, detail)
  if (code /= RM_OK) error stop "no index"
  print "(a,f7.5)", "fused silica index at 0.5876 um: ", n

  code = rm_materialsoptical_photon_energy_ev(-1.0_c_double, n, detail)
  if (code /= RM_OK) print "(2a)", "invalid input in ", rm_chars(detail%field)
end program quickstart
