! Given every row of the repository fixtures and test data, when each function of the header
! is called from Fortran (f64 and f32), then the status, the field and the values agree.
! Run from fortran/ (fpm test does).
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_materialsoptical
  implicit none

  character(len=*), parameter :: DERIVED(6) = [character(len=24) :: "cauchy_derivatives", &
    "forms_derivatives", "kk_table", "optical_units", "polynomial_derivatives", "tauc_lorentz"]
  include "coverage.inc"
  integer(c_int32_t), parameter :: NOT_EXPRESSIBLE = -1
  integer :: failures = 0, seen = 0, skipped = 0, i
  logical :: hit(FUNCTIONS, 2) = .false.

  call file_replay("../tests/fixtures/values.tsv", .false.)
  call file_replay("../tests/fixtures/values_f32.tsv", .true.)
  call file_replay("../tests/fixtures/exact.tsv", .false.)
  do i = 1, size(DERIVED)
    call file_replay("../tests/data/" // trim(DERIVED(i)) // ".tsv", .false.)
    call file_replay("../tests/data/" // trim(DERIVED(i)) // "_f32.tsv", .true.)
  end do
  print "(a,i0,a,i0,a,i0)", "replay: rows=", seen, " failures=", failures, &
    " skipped (part row, not expressible in C)=", skipped
  if (.not. all(hit)) then
    print *, "functions not called (f64, f32):", pack([(i, i = 1, FUNCTIONS)], .not. hit(:, 1)), &
      ";", pack([(i, i = 1, FUNCTIONS)], .not. hit(:, 2))
    error stop "replay did not call every function"
  end if
  if (failures > 0 .or. seen == 0) error stop "replay failed"

contains

  subroutine file_replay(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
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
      if (.not. header) call row(line(1:length), single)
      header = .false.
    end do
    close (unit)
  end subroutine file_replay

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
    if (text == "-") return
    start = 1
    do while (start <= len(text))
      stop = index(text(start:), ",")
      if (stop == 0) stop = len(text) - start + 2
      read (text(start:start + stop - 2), *) v
      out = [out, v]
      start = start + stop
    end do
  end function numbers

  function unescape(text) result(out)
    character(len=*), intent(in) :: text
    character(len=:), allocatable :: out
    integer :: k
    out = ""
    k = 1
    do while (k <= len(text))
      if (text(k:k) == "\" .and. k < len(text)) then
        k = k + 1
        select case (text(k:k))
        case ("n")
          out = out // char(10)
        case ("t")
          out = out // char(9)
        case ("r")
          out = out // char(13)
        case default
          out = out // text(k:k)
        end select
      else
        out = out // text(k:k)
      end if
      k = k + 1
    end do
  end function unescape

  function hex(values) result(out)
    real(c_double), intent(in) :: values(:)
    character(len=:), allocatable :: out
    character(len=16) :: word
    integer :: k, c
    out = ""
    do k = 1, size(values)
      write (word, "(z16.16)") transfer(values(k), 0_c_int64_t)
      do c = 1, 16
        if (word(c:c) >= "A" .and. word(c:c) <= "F") word(c:c) = achar(iachar(word(c:c)) + 32)
      end do
      if (k > 1) out = out // ","
      out = out // word
    end do
  end function hex

  function itoa(v) result(out)
    integer, intent(in) :: v
    character(len=:), allocatable :: out
    character(len=20) :: word
    write (word, "(i0)") v
    out = trim(word)
  end function itoa

  subroutine fail(line, why)
    character(len=*), intent(in) :: line, why
    failures = failures + 1
    if (failures <= 20) print "(4a)", "FAIL ", why, ": ", line(1:min(len(line), 120))
  end subroutine fail

  subroutine row(line, single)
    character(len=*), intent(in) :: line
    logical, intent(in) :: single
    character(len=:), allocatable :: name, args, want
    type(rm_error_detail) :: detail
    real(c_double), allocatable :: got(:)
    integer(c_int32_t) :: code
    logical :: exact

    name = field(line, 1)
    args = field(line, 2)
    want = field(line, 3)
    exact = name == "parse_formula" .or. name == "parse_tabulated" &
      .or. name == "material" .or. name == "find"
    seen = seen + 1
    if (exact) then
      call exact_row(line, name, args, want, field(line, 4))
      return
    end if
    if (single) then
      call call_f32(name, real(numbers(args), c_float), code, got, detail)
    else
      call call_f64(name, numbers(args), code, got, detail)
    end if
    if (code == NOT_EXPRESSIBLE) then
      skipped = skipped + 1
    else if (want /= "-") then
      call check_error(line, code, detail, want)
    else if (code /= RM_OK) then
      call fail(line, rm_error_text(code, detail))
    else
      call check_values(line, got, single)
    end if
  end subroutine row

  subroutine check_error(line, code, detail, want)
    character(len=*), intent(in) :: line, want
    integer(c_int32_t), intent(in) :: code
    type(rm_error_detail), intent(in) :: detail
    integer(c_int32_t) :: kind
    kind = rm_materialsoptical_error_kind(code)
    if (index(want, "InvalidInput:") == 1) then
      if (kind /= RM_INVALID_INPUT .or. rm_chars(detail%field) /= want(14:)) &
        call fail(line, "want " // want // " got " // rm_error_text(code, detail))
    else if (kind /= RM_NO_VALUE) then
      call fail(line, "want NoValue got " // rm_error_text(code, detail))
    end if
  end subroutine check_error

  subroutine check_values(line, got, single)
    character(len=*), intent(in) :: line
    real(c_double), intent(in) :: got(:)
    logical, intent(in) :: single
    real(c_double), allocatable :: o(:), scale(:), k(:), x(:)
    real(c_double) :: eps, tiny_, bound
    integer :: j
    allocate (o(0), scale(0), k(0), x(0))
    o = numbers(field(line, 4))
    scale = numbers(field(line, 5))
    k = numbers(field(line, 6))
    x = numbers(field(line, 7))
    if (size(got) /= size(o)) then
      call fail(line, "output count")
      return
    end if
    eps = epsilon(1.0_c_double)
    tiny_ = 2.0_c_double ** (-1022)
    if (single) then
      eps = real(epsilon(1.0_c_float), c_double)
      tiny_ = 2.0_c_double ** (-126)
    end if
    do j = 1, size(o)
      bound = k(1) * (eps * scale(j) + tiny_)
      if (.not. abs(got(j) - o(j)) <= bound) call fail(line, "value")
      if (size(x) > 0) then
        if (.not. abs(got(j) - x(j)) <= bound + abs(x(j) - o(j))) call fail(line, "route X value")
      end if
    end do
  end subroutine check_values

  ! parse_formula, parse_tabulated, material and find: the f64 text is exact, and the f32
  ! call must give the same status and the f64 numbers rounded to f32.
  subroutine exact_row(line, name, args, want, text)
    character(len=*), intent(in) :: line, name, args, want, text
    type(rm_error_detail) :: detail, detail32
    type(rm_formula_entry) :: entry
    type(rm_formula_entry_f32) :: entry32
    type(rm_optional_material) :: found, found32
    real(c_double), allocatable :: rows(:, :)
    real(c_float), allocatable :: rows32(:, :)
    real(c_double), pointer :: coefficients(:)
    character(len=:), allocatable :: input, got
    integer(c_size_t) :: written, written32, length
    integer(c_int32_t) :: code, code32
    integer :: comma, capacity, j, number

    select case (name)
    case ("parse_formula")
      input = unescape(args)
      length = len(input, c_size_t)
      code = rm_materialsoptical_parse_formula(input, length, entry, detail)
      code32 = rm_materialsoptical_parse_formula_f32(input, length, entry32, detail32)
      if (code == RM_OK) then
        got = itoa(int(entry%formula)) // "|" // itoa(int(entry%count)) // "|" // hex(entry%range_um) &
          // "|" // hex(entry%coefficients) // "|" // rm_string(entry%references, entry%references_len)
        if (code32 /= RM_OK) then
          call fail(line, "f32 status")
        else if (any(entry32%coefficients /= real(entry%coefficients, c_float)) &
          .or. entry32%count /= entry%count) then
          call fail(line, "f32 value")
        end if
      end if
    case ("parse_tabulated")
      comma = index(args, ",")
      read (args(1:comma - 1), *) capacity
      input = unescape(args(comma + 1:))
      length = len(input, c_size_t)
      allocate (rows(3, capacity), rows32(3, capacity))
      code = rm_materialsoptical_parse_tabulated(input, length, rows, int(capacity, c_size_t), written, detail)
      code32 = rm_materialsoptical_parse_tabulated_f32(input, length, rows32, int(capacity, c_size_t), &
        written32, detail32)
      if (code == RM_OK) then
        got = itoa(int(written)) // "|" // hex(reshape(rows(:, 1:written), [3 * int(written)]))
        if (code32 /= RM_OK) then
          call fail(line, "f32 status")
        else if (any(rows32(:, 1:written32) /= real(rows(:, 1:written), c_float))) then
          call fail(line, "f32 value")
        end if
      end if
    case ("material")
      read (args, *) number
      code = rm_materialsoptical_material(int(number, c_size_t), found, detail)
      code32 = rm_materialsoptical_material_f32(int(number, c_size_t), found32, detail32)
      got = "none"
      if (code == RM_OK .and. found%present == 1) then
        call c_f_pointer(found%value%coefficients, coefficients, [found%value%coefficients_len])
        got = rm_string(found%value%name, found%value%name_len) // "|" // itoa(int(found%value%formula)) &
          // "|" // hex(coefficients) // "|" // hex(found%value%range_um) // "|" &
          // rm_string(found%value%references, found%value%references_len)
      end if
      if (found32%present /= found%present) call fail(line, "f32 presence")
    case ("find")
      input = unescape(args)
      length = len(input, c_size_t)
      code = rm_materialsoptical_find(input, length, found, detail)
      code32 = rm_materialsoptical_find_f32(input, length, found32, detail32)
      got = "none"
      if (code == RM_OK .and. found%present == 1) then
        do j = 0, 100
          code = rm_materialsoptical_material(int(j, c_size_t), found32, detail)
          if (found32%present /= 1) exit
          if (rm_string(found32%value%name, found32%value%name_len) == &
            rm_string(found%value%name, found%value%name_len)) then
            got = itoa(j)
            exit
          end if
        end do
      end if
    end select
    if (code32 /= code) call fail(line, "f32 code")
    if (want /= "-") then
      call check_error(line, code, detail, want)
    else if (code /= RM_OK) then
      call fail(line, rm_error_text(code, detail))
    else if (got /= text) then
      call fail(line, "text " // got)
    end if
  end subroutine exact_row

  subroutine call_f64(name, a, code, got, d)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(:)
    integer(c_int32_t), intent(out) :: code
    real(c_double), allocatable, intent(out) :: got(:)
    type(rm_error_detail), intent(inout) :: d
    real(c_double) :: y, y3(3)
    type(rm_complex) :: z
    type(rm_optional_material) :: m
    integer(c_size_t) :: n2, n3, n4
    include "calls.inc"
  end subroutine call_f64

  subroutine call_f32(name, a, code, got, d)
    character(len=*), intent(in) :: name
    real(c_float), intent(in) :: a(:)
    integer(c_int32_t), intent(out) :: code
    real(c_double), allocatable, intent(out) :: got(:)
    type(rm_error_detail), intent(inout) :: d
    real(c_float) :: y, y3(3)
    type(rm_complex_f32) :: z
    type(rm_optional_material) :: m
    integer(c_size_t) :: n2, n3, n4
    include "calls_f32.inc"
  end subroutine call_f32

end program replay
