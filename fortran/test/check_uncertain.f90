! Tests of the Fortran uncertain calls. Run from the repository root (tools/fortran_uncertain.sh).
! 1. Each row of tests/data/uncertain_reference.tsv goes through the generic name of its function.
! 2. The optional correlation matrix, the near_limit note, the errors and the page text.
program check_uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_thinfilm_uncertain
  use uncertain_dispatch
  implicit none

  integer, parameter :: dp = c_double
  integer :: failures = 0, rows = 0

  call check_table()
  call check_correlation()
  call check_near_limit()
  call check_errors()
  call check_page()

  print '(a,i0,a,i0,a)', 'fortran uncertain: ', rows, ' table rows, ', failures, ' failures'
  if (failures /= 0) stop 1
  if (rows < 40) then
    print '(a)', 'too few rows were checked'
    stop 1
  end if

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(a)', 'FAIL: ' // text
  end subroutine fail

  logical function near(a, b)
    real(dp), intent(in) :: a, b
    near = abs(a - b) <= 1.0e-9_dp * max(abs(b), 1.0e-20_dp)
  end function near

  !> The numbers of a field of numbers that are separated by semicolons.
  subroutine split(field, n, x)
    character(len=*), intent(in) :: field
    integer, intent(out) :: n
    real(dp), intent(out) :: x(:)
    character(len=len(field)) :: text
    integer :: i
    text = field
    do i = 1, len(text)
      if (text(i:i) == ';') text(i:i) = ' '
    end do
    n = count([(text(i:i) /= ' ' .and. (i == 1 .or. text(max(i - 1, 1):max(i - 1, 1)) == ' '), i=1, len(text))])
    x = 0
    read (text, *) x(1:n)
  end subroutine split

  subroutine check_table()
    character(len=8192) :: line
    character(len=64) :: name
    character(len=1) :: pol
    integer :: unit, ios, tabs(8), k, i, comp, n, nu, ng, status
    real(dp) :: v(8), u(8), g(8), sd, rho, lead, ov(4), os(4), gr(4, 8)
    logical :: bits, found
    open (newunit=unit, file='tests/data/uncertain_reference.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the reference table')
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      k = 0
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) then
          k = k + 1
          tabs(k) = i
        end if
      end do
      if (k /= 7) then
        call fail('a row of the table has not eight columns')
        cycle
      end if
      name = line(1:tabs(1) - 1)
      read (line(tabs(1) + 1:tabs(2) - 1), *) comp
      pol = line(tabs(2) + 1:tabs(3) - 1)
      call split(line(tabs(3) + 1:tabs(4) - 1), n, v)
      call split(line(tabs(4) + 1:tabs(5) - 1), nu, u)
      read (line(tabs(5) + 1:tabs(6) - 1), *) rho
      call split(line(tabs(6) + 1:tabs(7) - 1), ng, g)
      read (line(tabs(7) + 1:), *) sd
      lead = merge(1.0_dp, 0.0_dp, pol == 'P')
      if (trim(name) == 'bragg_reflectance' .or. trim(name) == 'film_extremum_wavelength') lead = 4
      call call_by_name(trim(name), lead, v, u, rho, ov, os, gr, status, bits, found)
      if (.not. found) then
        call fail('no generic call for ' // trim(name))
        cycle
      end if
      rows = rows + 1
      if (status /= 0) then
        call fail(trim(name) // ': status ' // itoa(status))
        cycle
      end if
      if (.not. bits) call fail(trim(name) // ': value differs from the plain result')
      if (.not. near(os(comp + 1), sd)) call fail(trim(name) // ': std_dev')
      do i = 1, ng
        if (.not. near(gr(comp + 1, i), g(i))) call fail(trim(name) // ': gradient ' // itoa(i))
      end do
    end do
    close (unit)
  end subroutine check_table

  function itoa(i) result(text)
    integer, intent(in) :: i
    character(len=:), allocatable :: text
    character(len=16) :: b
    write (b, '(i0)') i
    text = trim(b)
  end function itoa

  subroutine check_correlation()
    type(measured) :: a, b, out, out_id, out_r
    real(dp) :: r(2, 2), id(2, 2), gr(1, 2), want
    integer :: status
    a = measured(1.0_dp, 0.01_dp)
    b = measured(1.5_dp, 0.02_dp)
    id = reshape([1.0_dp, 0.0_dp, 0.0_dp, 1.0_dp], [2, 2])
    r = reshape([1.0_dp, 0.6_dp, 0.6_dp, 1.0_dp], [2, 2])
    status = thinfilm_brewster_angle(a, b, out)
    if (status /= 0) call fail('plain measured call')
    status = thinfilm_brewster_angle(a, b, out_id, correlation=id, gradient=gr)
    if (status /= 0) call fail('identity call')
    if (out%std_dev /= out_id%std_dev) call fail('no matrix equals the identity matrix')
    want = sqrt((gr(1, 1) * a%std_dev)**2 + (gr(1, 2) * b%std_dev)**2)
    if (.not. near(out%std_dev, want)) call fail('identity matrix variance formula')
    status = thinfilm_brewster_angle(a, b, out_r, correlation=r, gradient=gr)
    want = sqrt((gr(1, 1) * a%std_dev)**2 + (gr(1, 2) * b%std_dev)**2 &
        + 2 * 0.6_dp * gr(1, 1) * gr(1, 2) * a%std_dev * b%std_dev)
    if (status /= 0 .or. .not. near(out_r%std_dev, want)) call fail('correlated variance formula')
    if (out_r%value /= out%value) call fail('the value does not depend on the matrix')
  end subroutine check_correlation

  subroutine check_near_limit()
    type(measured) :: out
    integer :: status
    status = thinfilm_brewster_angle(measured(0.001_dp, 0.001_dp), measured(1.5_dp, 0.001_dp), out)
    if (status /= RM_OK) call fail('near a limit gives the success status')
    if (.not. (out%std_dev > 0)) call fail('near a limit gives the full result')
    if (index(thinfilm_note_text(out), 'near_limit') == 0) call fail('note names near_limit')
    if (index(thinfilm_note_text(out), 'incident') == 0) call fail('note names the input')
    status = thinfilm_critical_angle(measured(1.5_dp, 0.001_dp), measured(1.4995_dp, 0.001_dp), out)
    if (status /= RM_OK .or. index(thinfilm_note_text(out), 'near_limit') == 0) call fail('corner gives near_limit')
    status = thinfilm_brewster_angle(measured(1.0_dp, 0.001_dp), measured(1.5_dp, 0.001_dp), out)
    if (status /= RM_OK .or. len(thinfilm_note_text(out)) /= 0) call fail('no note away from a limit')
  end subroutine check_near_limit

  subroutine check_errors()
    type(measured) :: out, o2(2)
    type(rm_error_detail) :: detail
    real(dp) :: zero, bad(3)
    integer :: status, i
    zero = 0
    bad = [-1.0_dp, ieee_value(zero, ieee_positive_inf), ieee_value(zero, ieee_quiet_nan)]
    do i = 1, 3
      status = thinfilm_brewster_angle(measured(1.0_dp, 0.1_dp), measured(1.5_dp, bad(i)), out, detail)
      if (status == RM_OK) call fail('bad std_dev ' // itoa(i) // ' gives an error')
      if (index(thinfilm_detail_text(detail), 'std_dev') == 0) call fail('error names std_dev ' // itoa(i))
    end do
    status = thinfilm_brewster_angle(measured(-1.0_dp, 0.1_dp), measured(1.5_dp, 0.1_dp), out)
    if (status == RM_OK) call fail('nominal value outside its range')
    status = thinfilm_v_coat_thicknesses(measured(1.5_dp, 0.01_dp), measured(1.5_dp, 0.0_dp), &
        measured(1.5_dp, 0.0_dp), measured(1.5_dp, 0.0_dp), measured(550.0_dp, 0.0_dp), o2, detail)
    if (status /= RM_UNAVAILABLE) call fail('a jump that leaves no output is unavailable')
    status = thinfilm_brewster_angle(measured(1.0_dp, 0.1_dp), measured(1.5_dp, 0.1_dp), out, &
        correlation=reshape([1.0_dp, 0.0_dp, 0.0_dp], [1, 3]))
    if (status /= RM_BAD_CORRELATION) call fail('a matrix of the wrong shape is refused')
  end subroutine check_errors

  !> The user page: the plain call before any word about uncertainty, then a later section.
  subroutine check_page()
    character(len=200000) :: text
    character(len=4096) :: line
    integer :: unit, ios, n, plain_at, section_at
    text = ' '
    n = 0
    open (newunit=unit, file='docs/pages/fortran.md', status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open the Fortran user page')
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      text(n + 1:n + len_trim(line) + 1) = trim(line) // achar(10)
      n = n + len_trim(line) + 1
    end do
    close (unit)
    plain_at = index(text, 'thinfilm_brewster_angle(')
    section_at = index(text, '## Numbers with uncertainty')
    if (plain_at == 0 .or. section_at == 0 .or. plain_at > section_at) call fail('plain call comes first')
    if (index(text(1:max(section_at - 1, 1)), 'uncertain') /= 0) call fail('a word about uncertainty before the section')
    if (index(text(section_at:), 'near_limit') == 0) call fail('the page explains the note')
    if (index(text(section_at:), 'Plain calls do not change.') == 0) call fail('the page has the sentence')
    if (index(text(section_at:), 'measured(') == 0) call fail('the page has the uncertain call')
  end subroutine check_page

end program check_uncertain
