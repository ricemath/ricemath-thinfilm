! Written by fortran/gen/gen_uncertain.py. Do not edit by hand.
! Test support: call the generic name of a function with inputs from flat arrays.
module uncertain_dispatch
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm_uncertain
  implicit none
contains

  subroutine call_by_name(name, lead, v, u, rho, ov, os, grad, status, bits, found)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: lead, v(:), u(:), rho
    real(c_double), intent(out) :: ov(:), os(:), grad(:, :)
    integer, intent(out) :: status
    logical, intent(out) :: bits
    logical, intent(out) :: found
    real(c_double) :: r(8, 8)
    integer :: i, j
    found = .true.
    status = -1
    bits = .false.
    do i = 1, 8
      do j = 1, 8
        r(i, j) = merge(1.0_c_double, rho, i == j)
      end do
    end do
    select case (name)
    case ('brewster_angle')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 2)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_brewster_angle(measured(v(1), u(1)), measured(v(2), u(2)), o, &
            correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_brewster_angle(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:2) = gl
        end if
      end block
    case ('critical_angle')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 2)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_critical_angle(measured(v(1), u(1)), measured(v(2), u(2)), o, &
            correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_critical_angle(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:2) = gl
        end if
      end block
    case ('refraction_angle')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 3)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_refraction_angle(measured(v(1), u(1)), measured(v(2), u(2)), &
            measured(v(3), u(3)), o, correlation=r(1:3, 1:3), gradient=gl)
        ps = thinfilm_refraction_angle(v(1), v(2), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:3) = gl
        end if
      end block
    case ('normal_index')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 3)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_normal_index( &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured(v(3), u(3)), o, correlation=r(1:3, 1:3), gradient=gl)
        ps = thinfilm_normal_index(cmplx(v(1), v(2), c_double), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:3) = gl
        end if
      end block
    case ('fresnel_reflection')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 5)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_fresnel_reflection(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_fresnel_reflection(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:5) = gl
        end if
      end block
    case ('fresnel_transmission')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 5)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_fresnel_transmission(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_fresnel_transmission(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:5) = gl
        end if
      end block
    case ('interface_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 5)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_interface_reflectance(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_interface_reflectance(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:5) = gl
        end if
      end block
    case ('interface_transmittance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 5)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_interface_transmittance(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_interface_transmittance(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:5) = gl
        end if
      end block
    case ('film_reflection')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 8)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_film_reflection(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured_complex(measured(v(5), u(5)), measured(v(6), u(6))), &
            measured(v(7), u(7)), measured(v(8), u(8)), o, correlation=r(1:8, 1:8), &
            gradient=gl)
        ps = thinfilm_film_reflection(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), cmplx(v(5), v(6), c_double), &
            v(7), v(8), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:8) = gl
        end if
      end block
    case ('film_transmission')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 8)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_film_transmission(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured_complex(measured(v(5), u(5)), measured(v(6), u(6))), &
            measured(v(7), u(7)), measured(v(8), u(8)), o, correlation=r(1:8, 1:8), &
            gradient=gl)
        ps = thinfilm_film_transmission(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), cmplx(v(5), v(6), c_double), &
            v(7), v(8), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:8) = gl
        end if
      end block
    case ('film_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 8)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_film_reflectance(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured_complex(measured(v(5), u(5)), measured(v(6), u(6))), &
            measured(v(7), u(7)), measured(v(8), u(8)), o, correlation=r(1:8, 1:8), &
            gradient=gl)
        ps = thinfilm_film_reflectance(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), cmplx(v(5), v(6), c_double), &
            v(7), v(8), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:8) = gl
        end if
      end block
    case ('film_transmittance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 8)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_film_transmittance(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured_complex(measured(v(5), u(5)), measured(v(6), u(6))), &
            measured(v(7), u(7)), measured(v(8), u(8)), o, correlation=r(1:8, 1:8), &
            gradient=gl)
        ps = thinfilm_film_transmittance(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), cmplx(v(5), v(6), c_double), &
            v(7), v(8), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:8) = gl
        end if
      end block
    case ('internal_transmittance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 5)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_internal_transmittance( &
            measured_layer(measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), measured(v(3), u(3))), &
            measured(v(4), u(4)), measured(v(5), u(5)), o, correlation=r(1:5, 1:5), &
            gradient=gl)
        ps = thinfilm_internal_transmittance( &
            rm_layer(cmplx(v(1), v(2), c_double), v(3)), v(4), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:5) = gl
        end if
      end block
    case ('cascade_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 6)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_cascade_reflectance(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), &
            measured(v(5), u(5)), measured(v(6), u(6)), o, correlation=r(1:6, 1:6), &
            gradient=gl)
        ps = thinfilm_cascade_reflectance(v(1), v(2), v(3), v(4), v(5), v(6), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:6) = gl
        end if
      end block
    case ('cascade_transmittance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 5)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_cascade_transmittance(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_cascade_transmittance(v(1), v(2), v(3), v(4), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:5) = gl
        end if
      end block
    case ('slab_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 7)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_slab_reflectance(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_slab_reflectance(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), v(5), v(6), v(7), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:7) = gl
        end if
      end block
    case ('slab_transmittance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 7)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_slab_transmittance(int(lead), measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_slab_transmittance(int(lead), v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), v(5), v(6), v(7), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:7) = gl
        end if
      end block
    case ('pseudo_dielectric')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 6)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_pseudo_dielectric( &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), o, correlation=r(1:6, 1:6), &
            gradient=gl)
        ps = thinfilm_pseudo_dielectric(cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), v(6), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:6) = gl
        end if
      end block
    case ('quarter_wave_thickness')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 3)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_quarter_wave_thickness(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), o, correlation=r(1:3, 1:3), &
            gradient=gl)
        ps = thinfilm_quarter_wave_thickness(v(1), v(2), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:3) = gl
        end if
      end block
    case ('bragg_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 4)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_bragg_reflectance(measured(v(1), u(1)), measured(v(2), u(2)), &
            int(lead), measured(v(3), u(3)), measured(v(4), u(4)), o, &
            correlation=r(1:4, 1:4), gradient=gl)
        ps = thinfilm_bragg_reflectance(v(1), v(2), int(lead), v(3), v(4), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:4) = gl
        end if
      end block
    case ('bragg_bandwidth')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 2)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_bragg_bandwidth(measured(v(1), u(1)), measured(v(2), u(2)), &
            o, correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_bragg_bandwidth(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:2) = gl
        end if
      end block
    case ('ellipsometric_angles')
      block
        type(measured) :: o(2)
        real(c_double) :: gl(2, 4)
        real(c_double) :: p(2)
        integer :: ps
        status = thinfilm_ellipsometric_angles( &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), o, &
            correlation=r(1:4, 1:4), gradient=gl)
        ps = thinfilm_ellipsometric_angles(cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), p)
        if (status == 0) then
          bits = ps == 0 .and. all([(transfer(ov(i), 1_c_int64_t) == transfer(p(i), 1_c_int64_t), &
              i = 1, 2)])
          ov(1) = o(1)%value
          os(1) = o(1)%std_dev
          ov(2) = o(2)%value
          os(2) = o(2)%std_dev
          grad(1:2, 1:4) = gl
        end if
      end block
    case ('rough_reflection')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 7)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_rough_reflection(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_rough_reflection(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), v(6), v(7), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:7) = gl
        end if
      end block
    case ('debye_waller_reflection')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 7)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_debye_waller_reflection(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_debye_waller_reflection(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), v(6), v(7), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:7) = gl
        end if
      end block
    case ('rough_transmission')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 7)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_rough_transmission(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_rough_transmission(int(lead), cmplx(v(1), v(2), c_double), &
            cmplx(v(3), v(4), c_double), v(5), v(6), v(7), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:7) = gl
        end if
      end block
    case ('rough_interface_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 7)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_rough_interface_reflectance(int(lead), &
            measured_complex(measured(v(1), u(1)), measured(v(2), u(2))), &
            measured_complex(measured(v(3), u(3)), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), measured(v(7), u(7)), o, &
            correlation=r(1:7, 1:7), gradient=gl)
        ps = thinfilm_rough_interface_reflectance(int(lead), &
            cmplx(v(1), v(2), c_double), cmplx(v(3), v(4), c_double), v(5), v(6), v(7), &
            p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:7) = gl
        end if
      end block
    case ('film_phase_thickness')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 6)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_film_phase_thickness(measured(v(1), u(1)), &
            measured_layer(measured_complex(measured(v(2), u(2)), measured(v(3), u(3))), measured(v(4), u(4))), &
            measured(v(5), u(5)), measured(v(6), u(6)), o, correlation=r(1:6, 1:6), &
            gradient=gl)
        ps = thinfilm_film_phase_thickness(v(1), &
            rm_layer(cmplx(v(2), v(3), c_double), v(4)), v(5), v(6), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:6) = gl
        end if
      end block
    case ('film_extremum_wavelength')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 4)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_film_extremum_wavelength(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), lead, o, &
            correlation=r(1:4, 1:4), gradient=gl)
        ps = thinfilm_film_extremum_wavelength(v(1), v(2), v(3), v(4), lead, p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:4) = gl
        end if
      end block
    case ('film_thickness_from_fringes')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 5)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_film_thickness_from_fringes(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_film_thickness_from_fringes(v(1), v(2), v(3), v(4), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:5) = gl
        end if
      end block
    case ('ideal_ar_index')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 2)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_ideal_ar_index(measured(v(1), u(1)), measured(v(2), u(2)), o, &
            correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_ideal_ar_index(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:2) = gl
        end if
      end block
    case ('quarter_wave_ar_reflectance')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 3)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_quarter_wave_ar_reflectance(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), o, correlation=r(1:3, 1:3), &
            gradient=gl)
        ps = thinfilm_quarter_wave_ar_reflectance(v(1), v(2), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:3) = gl
        end if
      end block
    case ('v_coat_thicknesses')
      block
        type(measured) :: o(2)
        real(c_double) :: gl(2, 5)
        real(c_double) :: p(2)
        integer :: ps
        status = thinfilm_v_coat_thicknesses(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), &
            measured(v(5), u(5)), o, correlation=r(1:5, 1:5), gradient=gl)
        ps = thinfilm_v_coat_thicknesses(v(1), v(2), v(3), v(4), v(5), p)
        if (status == 0) then
          bits = ps == 0 .and. all([(transfer(ov(i), 1_c_int64_t) == transfer(p(i), 1_c_int64_t), &
              i = 1, 2)])
          ov(1) = o(1)%value
          os(1) = o(1)%std_dev
          ov(2) = o(2)%value
          os(2) = o(2)%std_dev
          grad(1:2, 1:5) = gl
        end if
      end block
    case ('rho_from_angles')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 2)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_rho_from_angles(measured(v(1), u(1)), measured(v(2), u(2)), &
            o, correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_rho_from_angles(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:2) = gl
        end if
      end block
    case ('ellipsometric_nsc')
      block
        type(measured) :: o(3)
        real(c_double) :: gl(3, 2)
        real(c_double) :: p(3)
        integer :: ps
        status = thinfilm_ellipsometric_nsc(measured(v(1), u(1)), measured(v(2), u(2)), &
            o, correlation=r(1:2, 1:2), gradient=gl)
        ps = thinfilm_ellipsometric_nsc(v(1), v(2), p)
        if (status == 0) then
          bits = ps == 0 .and. all([(transfer(ov(i), 1_c_int64_t) == transfer(p(i), 1_c_int64_t), &
              i = 1, 3)])
          ov(1) = o(1)%value
          os(1) = o(1)%std_dev
          ov(2) = o(2)%value
          os(2) = o(2)%std_dev
          ov(3) = o(3)%value
          os(3) = o(3)%std_dev
          grad(1:3, 1:2) = gl
        end if
      end block
    case ('pseudo_dielectric_from_angles')
      block
        type(measured_complex) :: o
        real(c_double) :: gl(2, 4)
        complex(c_double) :: p
        integer :: ps
        status = thinfilm_pseudo_dielectric_from_angles(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), measured(v(4), u(4)), o, &
            correlation=r(1:4, 1:4), gradient=gl)
        ps = thinfilm_pseudo_dielectric_from_angles(v(1), v(2), v(3), v(4), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(real(p), 1_c_int64_t) &
              .and. transfer(ov(2), 1_c_int64_t) == transfer(aimag(p), 1_c_int64_t)
          ov(1) = o%re%value
          os(1) = o%re%std_dev
          ov(2) = o%im%value
          os(2) = o%im%std_dev
          grad(1:2, 1:4) = gl
        end if
      end block
    case ('tir_phase_shifts')
      block
        type(measured) :: o(2)
        real(c_double) :: gl(2, 3)
        real(c_double) :: p(2)
        integer :: ps
        status = thinfilm_tir_phase_shifts(measured(v(1), u(1)), measured(v(2), u(2)), &
            measured(v(3), u(3)), o, correlation=r(1:3, 1:3), gradient=gl)
        ps = thinfilm_tir_phase_shifts(v(1), v(2), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. all([(transfer(ov(i), 1_c_int64_t) == transfer(p(i), 1_c_int64_t), &
              i = 1, 2)])
          ov(1) = o(1)%value
          os(1) = o(1)%std_dev
          ov(2) = o(2)%value
          os(2) = o(2)%std_dev
          grad(1:2, 1:3) = gl
        end if
      end block
    case ('tir_phase_difference')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 3)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_tir_phase_difference(measured(v(1), u(1)), &
            measured(v(2), u(2)), measured(v(3), u(3)), o, correlation=r(1:3, 1:3), &
            gradient=gl)
        ps = thinfilm_tir_phase_difference(v(1), v(2), v(3), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:3) = gl
        end if
      end block
    case ('penetration_depth')
      block
        type(measured) :: o
        real(c_double) :: gl(1, 4)
        real(c_double) :: p
        integer :: ps
        status = thinfilm_penetration_depth(measured(v(1), u(1)), measured(v(2), u(2)), &
            measured(v(3), u(3)), measured(v(4), u(4)), o, correlation=r(1:4, 1:4), &
            gradient=gl)
        ps = thinfilm_penetration_depth(v(1), v(2), v(3), v(4), p)
        if (status == 0) then
          bits = ps == 0 .and. transfer(ov(1), 1_c_int64_t) == transfer(p, 1_c_int64_t)
          ov(1) = o%value
          os(1) = o%std_dev
          grad(1:1, 1:4) = gl
        end if
      end block
    case default
      found = .false.
    end select
  end subroutine call_by_name

end module uncertain_dispatch
