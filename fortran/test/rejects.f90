! Given input that the C library rejects, when a function is called, then the caller gets a
! status with the field name and the process goes on.
program rejects
  use, intrinsic :: iso_c_binding
  use ricemath_materialsoptical
  implicit none

  type(rm_error_detail) :: detail
  type(rm_formula_entry) :: entry
  real(c_double) :: y, table(3, 1)
  integer(c_int32_t) :: code
  integer(c_size_t) :: written

  y = 17
  code = rm_materialsoptical_photon_energy_ev(-1.0_c_double, y, detail)
  call expect(code, RM_INVALID_INPUT, "lambda_um")
  if (y /= 17) error stop "output changed on failure"

  code = rm_materialsoptical_evaluate(99_c_int8_t, [1.0_c_double], 1_c_size_t, 0.5_c_double, y, detail)
  call expect(code, RM_INVALID_INPUT, "")

  code = rm_materialsoptical_parse_formula("not a formula", 13_c_size_t, entry, detail)
  call expect(code, RM_INVALID_INPUT, "")

  code = rm_materialsoptical_parse_tabulated("bad", 3_c_size_t, table, 1_c_size_t, written, detail)
  call expect(code, RM_INVALID_INPUT, "")

  if (rm_error_text(RM_OK, detail) /= "ok") error stop "name of ok"
  if (len(rm_version()) == 0) error stop "no version"
  print "(a)", "rejects: ok"

contains

  subroutine expect(got, kind, field)
    integer(c_int32_t), intent(in) :: got, kind
    character(len=*), intent(in) :: field
    print "(a)", rm_error_text(got, detail)
    if (rm_materialsoptical_error_kind(got) /= kind) error stop "wrong error kind"
    if (field /= "") then
      if (rm_chars(detail%field) /= field) error stop "wrong field"
    end if
  end subroutine expect

end program rejects
