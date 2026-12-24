! Given measured inputs, when the same-name generics of the Fortran module run, then the
! results agree with the reference table, the plain result bits, the covariance sum, and the
! error and note rules of the C library. Run from fortran/ (fpm test does).
program uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_materialsoptical
  implicit none

  include "uncertain_count.inc"
  integer :: failures = 0, seen = 0
  logical :: hit(MEASURED) = .false.

  call reference_table("../tests/data/uncertain_reference.tsv")
  if (.not. all(hit)) error stop "reference table did not call every measured generic"
  call covariance_and_exact()
  call invalid_inputs()
  call limit_warning()
  call corner_and_seam()
  print "(a,i0,a,i0)", "uncertain: rows=", seen, " failures=", failures
  if (failures > 0 .or. seen == 0) error stop "uncertain failed"

contains

  subroutine check(ok, why)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: why
    if (.not. ok) then
      failures = failures + 1
      print "(2a)", "FAIL ", why
    end if
  end subroutine check

  subroutine stop_row(line, why)
    character(len=*), intent(in) :: line, why
    print "(4a)", "FAIL ", why, ": ", line(1:min(len(line), 120))
    error stop "bad row"
  end subroutine stop_row

  logical function close_to(actual, expected, tolerance)
    real(c_double), intent(in) :: actual, expected, tolerance
    close_to = abs(actual - expected) <= tolerance * abs(expected) + 1.0e-13_c_double
  end function close_to

  subroutine reference_table(path)
    character(len=*), intent(in) :: path
    character(len=65536) :: line
    integer :: unit, status, length
    logical :: header
    header = .true.
    open (newunit=unit, file=path, status="old", action="read")
    do
      read (unit, "(a)", iostat=status, size=length, advance="no") line
      if (is_iostat_end(status)) exit
      if (.not. is_iostat_eor(status)) error stop "row too long or unreadable"
      if (length == 0) cycle
      if (line(1:1) == "#") cycle
      if (.not. header) call reference_row(line(1:length))
      header = .false.
    end do
    close (unit)
  end subroutine reference_table

  ! Field number n (from 1) of a tab separated line.
  function field(line, n) result(out)
    character(len=*), intent(in) :: line
    integer, intent(in) :: n
    character(len=:), allocatable :: out
    integer :: start, stop, k
    start = 1
    do k = 1, n - 1
      start = start + index(line(start:), char(9))
    end do
    stop = index(line(start:), char(9))
    if (stop == 0) then
      out = line(start:)
    else
      out = line(start:start + stop - 2)
    end if
  end function field

  function numbers(text) result(out)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: out(:)
    integer :: start, stop
    real(c_double) :: v
    allocate (out(0))
    start = 1
    do while (start <= len(text))
      stop = index(text(start:), ",")
      if (stop == 0) stop = len(text) - start + 2
      read (text(start:start + stop - 2), *) v
      out = [out, v]
      start = start + stop
    end do
  end function numbers

  function first(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    real(c_double), allocatable :: all(:)
    all = numbers(text)
    v = all(1)
  end function first

  subroutine reference_row(line)
    character(len=*), intent(in) :: line
    character(len=:), allocatable :: full, name
    real(c_double), allocatable :: args(:), sigma(:), grad(:), corr(:,:)
    type(rm_measured), allocatable :: mx(:)
    type(rm_measured_out) :: o, mo
    type(rm_measured_complex_out) :: mc
    type(rm_measured_derivatives_out) :: md
    type(rm_optional_material) :: mat
    type(rm_error_detail) :: detail, pdetail
    type(rm_complex) :: pz
    real(c_double) :: py, py3(3), plain_value, tolerance
    integer(c_int32_t) :: code, plain_code
    integer :: i, j, component, material
    full = field(line, 1)
    args = numbers(field(line, 3))
    sigma = numbers(field(line, 4))
    component = int(first(field(line, 5)))
    material = int(first(field(line, 2)))
    grad = numbers(field(line, 7))
    tolerance = first(field(line, 9))
    mx = [(rm_measured(args(i), sigma(i)), i = 1, size(args))]
    if (full(len(full) - 1:) == "_u") then
      name = full(1:len(full) - 2)
    else
      name = full(1:len(full) - 10)
      allocate (corr(size(args), size(args)))
      do i = 1, size(args)
        do j = 1, size(args)
          corr(i, j) = merge(1.0_c_double, 0.25_c_double, i == j)
        end do
      end do
    end if
    seen = seen + 1
    include "uncertain_calls.inc"
    if (code /= RM_OK .or. plain_code /= RM_OK) call stop_row(line, rm_error_text(code, detail))
    call check(transfer(o%value, 0_c_int64_t) == transfer(plain_value, 0_c_int64_t), &
      "nominal bits: " // full)
    call check(close_to(o%value, first(field(line, 6)), tolerance), "value: " // full)
    call check(close_to(o%std_dev, first(field(line, 8)), tolerance), "std_dev: " // full)
    call check(size(o%gradient) == size(grad), "gradient size: " // full)
    if (size(o%gradient) == size(grad)) then
      do i = 1, size(grad)
        call check(close_to(o%gradient(i), grad(i), tolerance), "gradient: " // full)
      end do
    end if
  end subroutine reference_row

  subroutine covariance_and_exact()
    type(rm_measured_out) :: o, id, none
    type(rm_error_detail) :: detail
    real(c_double) :: corr(2, 2), variance
    integer(c_int32_t) :: code
    type(rm_measured) :: k, lambda
    k = rm_measured(0.01_c_double, 0.001_c_double)
    lambda = rm_measured(0.8_c_double, 0.02_c_double)
    corr = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    code = rm_materialsoptical_absorption_coefficient(k, lambda, o, detail, corr)
    call check(code == RM_OK, "correlated call")
    variance = o%gradient(1)**2 * k%std_dev**2 + o%gradient(2)**2 * lambda%std_dev**2 &
      + 2 * 0.5_c_double * o%gradient(1) * o%gradient(2) * k%std_dev * lambda%std_dev
    call check(close_to(o%std_dev**2, variance, 1.0e-12_c_double), "full covariance sum")
    ! Omitted correlation means the identity.
    code = rm_materialsoptical_absorption_coefficient(k, lambda, none, detail)
    corr = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    code = code + rm_materialsoptical_absorption_coefficient(k, lambda, id, detail, corr)
    call check(code == RM_OK, "identity calls")
    call check(none%std_dev == id%std_dev, "omitted correlation is the identity")
    ! An exact input contributes zero; wholly exact inputs give zero std_dev.
    code = rm_materialsoptical_absorption_coefficient(rm_measured(0.01_c_double, 0.0_c_double), &
      lambda, o, detail)
    call check(code == RM_OK, "one exact input")
    call check(close_to(o%std_dev, abs(o%gradient(2)) * lambda%std_dev, 1.0e-12_c_double), &
      "exact input adds no variance")
    code = rm_materialsoptical_absorption_coefficient(rm_measured(0.01_c_double, 0.0_c_double), &
      rm_measured(0.8_c_double, 0.0_c_double), o, detail)
    call check(code == RM_OK .and. o%std_dev == 0.0_c_double .and. o%note == 0, "wholly exact")
  end subroutine covariance_and_exact

  subroutine invalid_inputs()
    type(rm_measured_out) :: o
    type(rm_error_detail) :: detail
    real(c_double) :: bad(3), wrong(3, 3)
    integer(c_int32_t) :: code
    integer :: i
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), &
           ieee_value(1.0_c_double, ieee_quiet_nan)]
    o%value = 17
    do i = 1, 3
      detail = rm_error_detail()
      code = rm_materialsoptical_photon_energy_ev(rm_measured(1.0_c_double, bad(i)), o, detail)
      call check(rm_materialsoptical_error_kind(code) == RM_INVALID_INPUT, "bad std_dev kind")
      call check(rm_chars(detail%field) == "std_dev", "bad std_dev names std_dev")
    end do
    call check(o%value == 17, "output unchanged on failure")
    detail = rm_error_detail()
    code = rm_materialsoptical_photon_energy_ev(rm_measured(-1.0_c_double, 0.1_c_double), o, detail)
    call check(rm_chars(detail%field) == "lambda_um", "bad nominal names the input")
    detail = rm_error_detail()
    wrong = 0
    code = rm_materialsoptical_photon_energy_ev(rm_measured(1.0_c_double, 0.1_c_double), o, &
      detail, wrong)
    call check(rm_chars(detail%field) == "corr", "wrong correlation shape")
    code = rm_materialsoptical_abbe_number(rm_measured(1.5_c_double, 0.0_c_double), &
      rm_measured(1.5_c_double, 0.0_c_double), rm_measured(1.5_c_double, 0.0_c_double), o, detail)
    call check(code /= RM_OK, "pole is a core error")
  end subroutine invalid_inputs

  subroutine limit_warning()
    type(rm_optional_material) :: mat
    type(rm_measured_out) :: o
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: code
    code = rm_materialsoptical_find("fused_silica", 12_c_size_t, mat, detail)
    call check(code == RM_OK, "find")
    code = rm_materialsoptical_refractive_index(mat%value, &
      rm_measured(mat%value%range_um(1) + 0.001_c_double, 0.01_c_double), o, detail)
    call check(code == RM_OK, "near the range limit succeeds")
    call check(rm_note_kind(o%note) == RM_NOTE_NEAR_LIMIT, "near_limit kind")
    call check(rm_note_input(o%note) == 1, "near_limit names the input")
    call check(index(rm_note_text(o%note), "near_limit") == 1, "note text")
    call check(index(rm_note_text(o%note), "(input 1)") > 0, "note text names the input")
    call check(o%std_dev > 0, "full result with the warning")
  end subroutine limit_warning

  subroutine corner_and_seam()
    type(rm_measured_complex_out) :: z
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: code
    ! Tauc-Lorentz has a seam at energy = eg: the result is a corner, not a jump.
    code = rm_materialsoptical_tauc_lorentz(rm_measured(2.0_c_double, 0.01_c_double), &
      rm_measured(1.0_c_double, 0.0_c_double), rm_measured(100.0_c_double, 0.0_c_double), &
      rm_measured(3.0_c_double, 0.0_c_double), rm_measured(1.0_c_double, 0.0_c_double), &
      rm_measured(2.0_c_double, 0.01_c_double), z, detail)
    call check(code == RM_OK, "seam call succeeds")
    call check(rm_note_kind(z%re%note) == RM_NOTE_NEAR_LIMIT, "seam reports near_limit")
    call check(rm_note_input(z%re%note) == 1, "seam note names the first input")
    call check(size(z%re%gradient) == 6 .and. z%re%std_dev > 0, "seam result keeps its gradient")
  end subroutine corner_and_seam

end program uncertain
