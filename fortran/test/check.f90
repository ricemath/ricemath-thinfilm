! Tests of the Fortran binding.
! Part 1 replays the rows of the repository fixture file tests/fixtures/values.tsv through the binding.
! A value row must agree within k * eps * scale (the columns k and scale of the row).
! An error row must return a status that is not RM_OK, and the program must go on.
! Part 2 checks the functions that the file does not cover, and the error paths.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm
  implicit none

  integer, parameter :: dp = c_double
  integer :: failures = 0
  integer :: checked = 0, errors_checked = 0

  call replay_fixtures()
  call check_other_functions()
  call check_error_paths()

  print '(a,i0,a,i0,a,i0,a)', 'fortran binding: ', checked, ' value rows, ', errors_checked, &
      ' error rows, ', failures, ' failures'
  if (failures /= 0) stop 1
  if (checked < 1000 .or. errors_checked < 10) then
    print '(a)', 'too few fixture rows were replayed'
    stop 1
  end if

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 20) print '(a)', 'FAIL: '//text
  end subroutine fail

  function near(x, y, tol) result(ok)
    real(dp), intent(in) :: x, y, tol
    logical :: ok
    ok = abs(x - y) <= tol
  end function near

  subroutine split_tabs(line, f, nf)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: f(:)
    integer, intent(out) :: nf
    integer :: i, s, n
    n = 1
    do i = 1, len_trim(line)
      if (line(i:i) == char(9)) n = n + 1
    end do
    allocate (character(len=len(line)) :: f(n))
    nf = 0
    s = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == char(9)) then
        nf = nf + 1
        f(nf) = line(s:i - 1)
        s = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine parse_args(text, a, n)
    character(len=*), intent(in) :: text
    real(dp), intent(out) :: a(:)
    integer, intent(out) :: n
    character(len=len(text)) :: t
    integer :: i
    t = text
    n = 1
    do i = 1, len_trim(t)
      if (t(i:i) == ';') then
        t(i:i) = ' '
        n = n + 1
      end if
    end do
    read (t, *) a(1:n)
  end subroutine parse_args

  function cx(a, i) result(z)
    real(dp), intent(in) :: a(:)
    integer, intent(in) :: i
    complex(dp) :: z
    z = cmplx(a(i), a(i + 1), dp)
  end function cx

  function layers_of(a, first, count) result(ly)
    real(dp), intent(in) :: a(:)
    integer, intent(in) :: first, count
    type(rm_layer) :: ly(count)
    integer :: j, b
    do j = 1, count
      b = first + 3 * (j - 1)
      ly(j) = rm_layer(cmplx(a(b), a(b + 1), dp), a(b + 2))
    end do
  end function layers_of

  ! Call one function of the file. kind: 1 real, 2 complex, 3 vector of three (v).
  subroutine call_function(name, pol, a, n, status, kind, r, c, v)
    character(len=*), intent(in) :: name
    integer, intent(in) :: pol, n
    real(dp), intent(in) :: a(:)
    integer, intent(out) :: status, kind
    real(dp), intent(out) :: r, v(3)
    complex(dp), intent(out) :: c
    type(rm_layer), allocatable :: ly(:)
    real(dp) :: out2(2), out3(3), q
    integer :: nl

    kind = 1
    r = 0
    c = (0, 0)
    v = 0
    select case (name)
    case ('brewster_angle')
      status = thinfilm_brewster_angle(a(1), a(2), r)
    case ('critical_angle')
      status = thinfilm_critical_angle(a(1), a(2), r)
    case ('refraction_angle')
      status = thinfilm_refraction_angle(a(1), a(2), a(3), r)
    case ('quarter_wave_thickness')
      status = thinfilm_quarter_wave_thickness(a(1), a(2), a(3), r)
    case ('bragg_bandwidth')
      status = thinfilm_bragg_bandwidth(a(1), a(2), r)
    case ('bragg_reflectance')
      status = thinfilm_bragg_reflectance(a(1), a(2), nint(a(3)), a(4), a(5), r)
    case ('cascade_reflectance')
      status = thinfilm_cascade_reflectance(a(1), a(2), a(3), a(4), a(5), a(6), r)
    case ('cascade_transmittance')
      status = thinfilm_cascade_transmittance(a(1), a(2), a(3), a(4), a(5), r)
    case ('internal_transmittance')
      status = thinfilm_internal_transmittance(rm_layer(cx(a, 1), a(3)), a(4), a(5), r)
    case ('normal_index')
      kind = 2
      status = thinfilm_normal_index(cx(a, 1), a(3), c)
    case ('fresnel_reflection')
      kind = 2
      status = thinfilm_fresnel_reflection(pol, cx(a, 1), cx(a, 3), a(5), c)
    case ('fresnel_transmission')
      kind = 2
      status = thinfilm_fresnel_transmission(pol, cx(a, 1), cx(a, 3), a(5), c)
    case ('interface_reflectance')
      status = thinfilm_interface_reflectance(pol, cx(a, 1), cx(a, 3), a(5), r)
    case ('interface_transmittance')
      status = thinfilm_interface_transmittance(pol, cx(a, 1), cx(a, 3), a(5), r)
    case ('film_reflection')
      kind = 2
      status = thinfilm_film_reflection(pol, a(1), rm_layer(cx(a, 2), a(4)), cx(a, 5), a(7), a(8), c)
    case ('film_transmission')
      kind = 2
      status = thinfilm_film_transmission(pol, a(1), rm_layer(cx(a, 2), a(4)), cx(a, 5), a(7), a(8), c)
    case ('film_reflectance')
      status = thinfilm_film_reflectance(pol, a(1), rm_layer(cx(a, 2), a(4)), cx(a, 5), a(7), a(8), r)
    case ('film_transmittance')
      status = thinfilm_film_transmittance(pol, a(1), rm_layer(cx(a, 2), a(4)), cx(a, 5), a(7), a(8), r)
    case ('slab_reflectance')
      status = thinfilm_slab_reflectance(pol, a(1), rm_layer(cx(a, 2), a(4)), a(5), a(6), a(7), r)
    case ('slab_transmittance')
      status = thinfilm_slab_transmittance(pol, a(1), rm_layer(cx(a, 2), a(4)), a(5), a(6), a(7), r)
    case ('pseudo_dielectric')
      kind = 2
      status = thinfilm_pseudo_dielectric(cx(a, 1), cx(a, 3), a(5), a(6), c)
    case ('ellipsometric_angles')
      kind = 3
      status = thinfilm_ellipsometric_angles(cx(a, 1), cx(a, 3), out2)
      v(1:2) = out2
    case ('chromaticity')
      kind = 3
      status = thinfilm_chromaticity(a(1:3), out2)
      v(1:2) = out2
    case ('cielab')
      kind = 3
      status = thinfilm_cielab(a(1:3), a(4:6), out3)
      v = out3
    case ('tristimulus')
      kind = 3
      q = n / 4
      nl = int(q)
      status = thinfilm_tristimulus(a(1:nl), a(nl + 1:2 * nl), a(2 * nl + 1:3 * nl), a(3 * nl + 1:4 * nl), out3)
      v = out3
    case ('stack_reflection', 'stack_transmission', 'stack_reflectance', 'stack_transmittance', 'stack_absorptance')
      nl = (n - 5) / 3
      ly = layers_of(a, 2, nl)
      select case (name)
      case ('stack_reflection')
        kind = 2
        status = thinfilm_stack_reflection(pol, a(1), ly, cx(a, n - 3), a(n - 1), a(n), c)
      case ('stack_transmission')
        kind = 2
        status = thinfilm_stack_transmission(pol, a(1), ly, cx(a, n - 3), a(n - 1), a(n), c)
      case ('stack_reflectance')
        status = thinfilm_stack_reflectance(pol, a(1), ly, cx(a, n - 3), a(n - 1), a(n), r)
      case ('stack_transmittance')
        status = thinfilm_stack_transmittance(pol, a(1), ly, cx(a, n - 3), a(n - 1), a(n), r)
      case default
        status = thinfilm_stack_absorptance(pol, a(1), ly, cx(a, n - 3), a(n - 1), a(n), r)
      end select
    case default
      status = -1
    end select
  end subroutine call_function

  subroutine replay_fixtures()
    character(len=8192) :: line, path
    character(len=:), allocatable :: f(:)
    character(len=32) :: variant, vsuffix
    real(dp) :: a(400), r, v(3), got, expect, scale, kk, tol
    complex(dp) :: c
    integer :: u, ios, nf, n, status, kind, pol, dot, vi
    real(dp), parameter :: eps = 2.0_dp**(-52)

    call get_environment_variable('RICEMATH_THINFILM_FIXTURES', path)
    if (len_trim(path) == 0) path = '../tests/fixtures/values.tsv'
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open fixture file '//trim(path))
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, f, nf)
      if (nf < 9 .and. nf /= 5) cycle
      variant = trim(f(2))
      pol = 0
      vsuffix = variant
      dot = index(variant, '.')
      if (variant(1:1) == 'p') pol = 1
      if (dot > 0) vsuffix = variant(dot + 1:)
      call parse_args(trim(f(3)), a, n)
      call call_function(trim(f(1)), pol, a, n, status, kind, r, c, v)
      if (status == -1) cycle
      if (trim(f(4)) /= '-') then
        errors_checked = errors_checked + 1
        if (status == RM_OK) call fail('error row returned OK: '//trim(f(1))//' '//trim(f(3)))
        cycle
      end if
      if (status /= RM_OK) then
        call fail('status '//trim(itoa(status))//' on a value row: '//trim(f(1))//' '//trim(f(3)))
        cycle
      end if
      select case (kind)
      case (1)
        got = r
      case (2)
        if (trim(vsuffix) == 're') then
          got = real(c)
        else
          got = aimag(c)
        end if
      case default
        select case (trim(vsuffix))
        case ('psi', 'x', 'l')
          vi = 1
        case ('delta', 'y', 'a')
          vi = 2
        case default
          vi = 3
        end select
        got = v(vi)
      end select
      read (f(5), *) expect
      read (f(7), *) scale
      read (f(8), *) kk
      tol = kk * eps * scale
      checked = checked + 1
      if (.not. near(got, expect, tol)) then
        call fail(trim(f(1))//' '//trim(f(2))//' '//trim(f(3)))
      end if
    end do
    close (u)
  end subroutine replay_fixtures

  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=16) :: s
    write (s, '(i0)') i
  end function itoa

  ! Functions that values.tsv does not cover: identities that follow from the mathematics.
  subroutine check_other_functions()
    real(dp) :: out, out2(2), out3(3), n_ideal, rp, rs, ra, rb
    complex(dp) :: rho, rhop, rpc, rsc
    type(rm_layer) :: ly(1)
    integer :: st

    if (len(thinfilm_version()) < 5) then
      call fail('version')
    else if (scan(thinfilm_version()(1:1), '0123456789') /= 1) then
      call fail('version text')
    end if

    st = thinfilm_ideal_ar_index(1.0_dp, 2.25_dp, n_ideal)
    if (st /= RM_OK .or. .not. near(n_ideal, 1.5_dp, 1.0e-12_dp)) call fail('ideal_ar_index')

    st = thinfilm_quarter_wave_ar_reflectance(1.0_dp, n_ideal, 2.25_dp, out)
    if (st /= RM_OK .or. .not. near(out, 0.0_dp, 1.0e-12_dp)) call fail('quarter_wave_ar_reflectance of the ideal index')

    st = thinfilm_v_coat_thicknesses(1.0_dp, 1.38_dp, 1.9_dp, 1.52_dp, 550.0_dp, out2)
    if (st /= RM_OK .or. any(out2 <= 0.0_dp)) call fail('v_coat_thicknesses')

    st = thinfilm_rho_from_angles(0.5_dp, 1.0_dp, rho)
    if (st /= RM_OK) call fail('rho_from_angles')
    rpc = rho
    rsc = (1.0_dp, 0.0_dp)
    st = thinfilm_ellipsometric_angles(rpc, rsc, out2)
    if (st /= RM_OK .or. .not. near(out2(1), 0.5_dp, 1.0e-12_dp) .or. .not. near(out2(2), 1.0_dp, 1.0e-12_dp)) &
        call fail('ellipsometric_angles of rho_from_angles')

    st = thinfilm_ellipsometric_nsc(0.5_dp, 1.0_dp, out3)
    if (st /= RM_OK) call fail('ellipsometric_nsc')
    st = thinfilm_pseudo_dielectric_from_angles(0.5_dp, 1.0_dp, 1.0_dp, 1.0_dp, rhop)
    if (st /= RM_OK) call fail('pseudo_dielectric_from_angles')

    ! An incoherent stack without a layer is one interface.
    ly(1) = rm_layer((1.5_dp, 0.0_dp), 1.0e6_dp)
    st = thinfilm_incoherent_stack_reflectance(RM_POLARIZATION_S, 1.0_dp, ly(1:0), 1.5_dp, 550.0_dp, 0.0_dp, rp)
    if (st /= RM_OK .or. .not. near(rp, 0.04_dp, 1.0e-12_dp)) call fail('incoherent_stack_reflectance, no layer')
    st = thinfilm_incoherent_stack_reflectance(RM_POLARIZATION_S, 1.0_dp, ly, 1.5_dp, 550.0_dp, 0.0_dp, ra)
    st = thinfilm_incoherent_stack_transmittance(RM_POLARIZATION_S, 1.0_dp, ly, 1.5_dp, 550.0_dp, 0.0_dp, rb)
    if (st /= RM_OK) call fail('incoherent_stack_transmittance')
    st = thinfilm_incoherent_stack_absorptance(RM_POLARIZATION_S, 1.0_dp, ly, 1.5_dp, 550.0_dp, 0.0_dp, rs)
    if (st /= RM_OK .or. .not. near(ra + rb + rs, 1.0_dp, 1.0e-12_dp)) call fail('incoherent energy sum')

    ! Absorptance of the only layer of a lossy stack equals the stack absorptance.
    ly(1) = rm_layer(cmplx(2.0_dp, 0.1_dp, dp), 100.0_dp)
    st = thinfilm_stack_layer_absorptance(RM_POLARIZATION_P, 1.0_dp, ly, (1.5_dp, 0.0_dp), 550.0_dp, 0.3_dp, 0, rp)
    if (st /= RM_OK) call fail('stack_layer_absorptance')
    st = thinfilm_stack_absorptance(RM_POLARIZATION_P, 1.0_dp, ly, (1.5_dp, 0.0_dp), 550.0_dp, 0.3_dp, rs)
    if (st /= RM_OK .or. .not. near(rp, rs, 1.0e-12_dp)) call fail('layer absorptance against stack absorptance')
  end subroutine check_other_functions

  subroutine check_error_paths()
    real(dp) :: out, w(3), t(2)
    complex(dp) :: z
    type(rm_error_detail) :: detail
    integer :: st

    ! The process must go on after each error.
    st = thinfilm_normal_index((0.0_dp, 0.0_dp), 0.5_dp, z, detail)
    if (st /= RM_INVALID_INPUT) call fail('normal_index of index zero must give INVALID_INPUT')
    if (detail%code == 0) call fail('detail code must be set')
    if (len(thinfilm_detail_text(detail)) == 0) call fail('detail reason must be set')

    st = thinfilm_brewster_angle(-1.0_dp, 1.5_dp, out)
    if (st == RM_OK) call fail('brewster_angle of a negative index')
    st = thinfilm_critical_angle(1.0_dp, 1.5_dp, out)
    if (st /= RM_NO_VALUE) call fail('critical_angle into a denser medium must give NO_VALUE')
    st = thinfilm_brewster_angle(1.0_dp, 1.5_dp, out)
    if (st /= RM_OK) call fail('a call after an error must still work')

    w = 1.0_dp
    st = thinfilm_tristimulus(w(1:2), w(1:3), w(1:3), w(1:3), w)
    if (st /= RM_INVALID_INPUT) call fail('tristimulus with slices of different length')
    st = thinfilm_chromaticity([0.0_dp, 0.0_dp, 0.0_dp], t)
    if (st == RM_OK) call fail('chromaticity of zero')
  end subroutine check_error_paths

end program check
