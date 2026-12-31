! Written by fortran/gen/gen_binding.py from capi/include/ricemath_thinfilm.h. Do not edit by hand.
module ricemath_thinfilm_c
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: RM_OK = 0
  integer, parameter, public :: RM_INVALID_INPUT = 1
  integer, parameter, public :: RM_NO_VALUE = 2
  integer, parameter, public :: RM_NULL_POINTER = 3
  integer, parameter, public :: RM_PANIC = 4
  integer, parameter, public :: RM_UNKNOWN_ERROR = 5
  integer, parameter, public :: RM_POLARIZATION_S = 0
  integer, parameter, public :: RM_POLARIZATION_P = 1
  integer, parameter, public :: RM_MAX_LAYERS = 64

  type, bind(C), public :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  type, bind(C), public :: rm_layer
    complex(c_double) :: index
    real(c_double) :: thickness
  end type rm_layer

  public :: rm_thinfilm_normal_index, &
      rm_thinfilm_fresnel_reflection, &
      rm_thinfilm_fresnel_transmission, &
      rm_thinfilm_interface_reflectance, &
      rm_thinfilm_interface_transmittance, &
      rm_thinfilm_brewster_angle, &
      rm_thinfilm_critical_angle, &
      rm_thinfilm_refraction_angle, &
      rm_thinfilm_film_reflection, &
      rm_thinfilm_film_transmission, &
      rm_thinfilm_film_reflectance, &
      rm_thinfilm_film_transmittance, &
      rm_thinfilm_internal_transmittance, &
      rm_thinfilm_cascade_reflectance, &
      rm_thinfilm_cascade_transmittance, &
      rm_thinfilm_slab_reflectance, &
      rm_thinfilm_slab_transmittance, &
      rm_thinfilm_pseudo_dielectric, &
      rm_thinfilm_quarter_wave_thickness, &
      rm_thinfilm_bragg_reflectance, &
      rm_thinfilm_bragg_bandwidth, &
      rm_thinfilm_ellipsometric_angles, &
      rm_thinfilm_chromaticity, &
      rm_thinfilm_cielab, &
      rm_thinfilm_stack_reflection, &
      rm_thinfilm_stack_transmission, &
      rm_thinfilm_stack_reflectance, &
      rm_thinfilm_stack_transmittance, &
      rm_thinfilm_stack_absorptance, &
      rm_thinfilm_tristimulus, &
      rm_thinfilm_ideal_ar_index, &
      rm_thinfilm_quarter_wave_ar_reflectance, &
      rm_thinfilm_v_coat_thicknesses, &
      rm_thinfilm_rho_from_angles, &
      rm_thinfilm_ellipsometric_nsc, &
      rm_thinfilm_pseudo_dielectric_from_angles, &
      rm_thinfilm_incoherent_stack_reflectance, &
      rm_thinfilm_incoherent_stack_transmittance, &
      rm_thinfilm_incoherent_stack_absorptance, &
      rm_thinfilm_stack_layer_absorptance, &
      rm_thinfilm_stack_flux_at, &
      rm_thinfilm_stack_absorption_density, &
      rm_thinfilm_stack_layer_absorptances, &
      rm_thinfilm_stack_ellipsometric_angles, &
      rm_thinfilm_tir_phase_shifts, &
      rm_thinfilm_tir_phase_difference, &
      rm_thinfilm_penetration_depth, &
      rm_thinfilm_xyz_from_cielab, &
      rm_thinfilm_cielch, &
      rm_thinfilm_delta_e76, &
      rm_thinfilm_delta_e2000, &
      rm_thinfilm_rough_reflection, &
      rm_thinfilm_debye_waller_reflection, &
      rm_thinfilm_rough_transmission, &
      rm_thinfilm_rough_interface_reflectance, &
      rm_thinfilm_film_phase_thickness, &
      rm_thinfilm_film_extremum_wavelength, &
      rm_thinfilm_film_thickness_from_fringes, &
      rm_thinfilm_error_kind, &
      rm_thinfilm_version

  interface
    function rm_thinfilm_normal_index(index, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_normal_index") result(status)
      import
      complex(c_double), intent(in) :: index
      real(c_double), value :: tangential_index
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_normal_index

    function rm_thinfilm_fresnel_reflection(polarization, incident, transmitted, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_fresnel_reflection") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_fresnel_reflection

    function rm_thinfilm_fresnel_transmission(polarization, incident, transmitted, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_fresnel_transmission") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_fresnel_transmission

    function rm_thinfilm_interface_reflectance(polarization, incident, transmitted, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_interface_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_interface_reflectance

    function rm_thinfilm_interface_transmittance(polarization, incident, transmitted, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_interface_transmittance") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_interface_transmittance

    function rm_thinfilm_brewster_angle(incident, transmitted, out, detail) &
        bind(C, name="rm_thinfilm_brewster_angle") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_brewster_angle

    function rm_thinfilm_critical_angle(incident, transmitted, out, detail) &
        bind(C, name="rm_thinfilm_critical_angle") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_critical_angle

    function rm_thinfilm_refraction_angle(incident, transmitted, angle, out, detail) &
        bind(C, name="rm_thinfilm_refraction_angle") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_refraction_angle

    function rm_thinfilm_film_reflection(polarization, ambient, film, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_film_reflection") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: film
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_reflection

    function rm_thinfilm_film_transmission(polarization, ambient, film, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_film_transmission") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: film
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_transmission

    function rm_thinfilm_film_reflectance(polarization, ambient, film, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_film_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: film
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_reflectance

    function rm_thinfilm_film_transmittance(polarization, ambient, film, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_film_transmittance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: film
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_transmittance

    function rm_thinfilm_internal_transmittance(layer, tangential_index, wavelength, out, detail) &
        bind(C, name="rm_thinfilm_internal_transmittance") result(status)
      import
      type(rm_layer), intent(in) :: layer
      real(c_double), value :: tangential_index
      real(c_double), value :: wavelength
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_internal_transmittance

    function rm_thinfilm_cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal, out, detail) &
        bind(C, name="rm_thinfilm_cascade_reflectance") result(status)
      import
      real(c_double), value :: front_reflectance
      real(c_double), value :: front_transmittance
      real(c_double), value :: front_reflectance_back
      real(c_double), value :: front_transmittance_back
      real(c_double), value :: back_reflectance
      real(c_double), value :: internal
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cascade_reflectance

    function rm_thinfilm_cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal, out, detail) &
        bind(C, name="rm_thinfilm_cascade_transmittance") result(status)
      import
      real(c_double), value :: front_transmittance
      real(c_double), value :: front_reflectance_back
      real(c_double), value :: back_reflectance
      real(c_double), value :: back_transmittance
      real(c_double), value :: internal
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cascade_transmittance

    function rm_thinfilm_slab_reflectance(polarization, ambient, slab, exit, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_slab_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: slab
      real(c_double), value :: exit
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_slab_reflectance

    function rm_thinfilm_slab_transmittance(polarization, ambient, slab, exit, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_slab_transmittance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: slab
      real(c_double), value :: exit
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_slab_transmittance

    function rm_thinfilm_pseudo_dielectric(r_p, r_s, ambient, angle, out, detail) &
        bind(C, name="rm_thinfilm_pseudo_dielectric") result(status)
      import
      complex(c_double), intent(in) :: r_p
      complex(c_double), intent(in) :: r_s
      real(c_double), value :: ambient
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_pseudo_dielectric

    function rm_thinfilm_quarter_wave_thickness(index, wavelength, tangential_index, out, detail) &
        bind(C, name="rm_thinfilm_quarter_wave_thickness") result(status)
      import
      real(c_double), value :: index
      real(c_double), value :: wavelength
      real(c_double), value :: tangential_index
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_quarter_wave_thickness

    function rm_thinfilm_bragg_reflectance(high, low, pairs, ambient, substrate, out, detail) &
        bind(C, name="rm_thinfilm_bragg_reflectance") result(status)
      import
      real(c_double), value :: high
      real(c_double), value :: low
      integer(c_int32_t), value :: pairs
      real(c_double), value :: ambient
      real(c_double), value :: substrate
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_bragg_reflectance

    function rm_thinfilm_bragg_bandwidth(high, low, out, detail) &
        bind(C, name="rm_thinfilm_bragg_bandwidth") result(status)
      import
      real(c_double), value :: high
      real(c_double), value :: low
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_bragg_bandwidth

    function rm_thinfilm_ellipsometric_angles(r_p, r_s, out, detail) &
        bind(C, name="rm_thinfilm_ellipsometric_angles") result(status)
      import
      complex(c_double), intent(in) :: r_p
      complex(c_double), intent(in) :: r_s
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ellipsometric_angles

    function rm_thinfilm_chromaticity(xyz, out, detail) &
        bind(C, name="rm_thinfilm_chromaticity") result(status)
      import
      real(c_double), intent(in) :: xyz(3)
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_chromaticity

    function rm_thinfilm_cielab(xyz, white, out, detail) &
        bind(C, name="rm_thinfilm_cielab") result(status)
      import
      real(c_double), intent(in) :: xyz(3)
      real(c_double), intent(in) :: white(3)
      real(c_double), intent(out) :: out(3)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cielab

    function rm_thinfilm_stack_reflection(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_reflection") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_reflection

    function rm_thinfilm_stack_transmission(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_transmission") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_transmission

    function rm_thinfilm_stack_reflectance(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_reflectance

    function rm_thinfilm_stack_transmittance(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_transmittance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_transmittance

    function rm_thinfilm_stack_absorptance(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_absorptance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_absorptance

    function rm_thinfilm_tristimulus(spectrum, x_weights, y_weights, z_weights, len, out, detail) &
        bind(C, name="rm_thinfilm_tristimulus") result(status)
      import
      real(c_double), intent(in) :: spectrum(*)
      real(c_double), intent(in) :: x_weights(*)
      real(c_double), intent(in) :: y_weights(*)
      real(c_double), intent(in) :: z_weights(*)
      integer(c_size_t), value :: len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_tristimulus

    function rm_thinfilm_ideal_ar_index(ambient, substrate, out, detail) &
        bind(C, name="rm_thinfilm_ideal_ar_index") result(status)
      import
      real(c_double), value :: ambient
      real(c_double), value :: substrate
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ideal_ar_index

    function rm_thinfilm_quarter_wave_ar_reflectance(ambient, film, substrate, out, detail) &
        bind(C, name="rm_thinfilm_quarter_wave_ar_reflectance") result(status)
      import
      real(c_double), value :: ambient
      real(c_double), value :: film
      real(c_double), value :: substrate
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_quarter_wave_ar_reflectance

    function rm_thinfilm_v_coat_thicknesses(ambient, outer, inner, substrate, wavelength, out, detail) &
        bind(C, name="rm_thinfilm_v_coat_thicknesses") result(status)
      import
      real(c_double), value :: ambient
      real(c_double), value :: outer
      real(c_double), value :: inner
      real(c_double), value :: substrate
      real(c_double), value :: wavelength
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_v_coat_thicknesses

    function rm_thinfilm_rho_from_angles(psi, delta, out, detail) &
        bind(C, name="rm_thinfilm_rho_from_angles") result(status)
      import
      real(c_double), value :: psi
      real(c_double), value :: delta
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rho_from_angles

    function rm_thinfilm_ellipsometric_nsc(psi, delta, out, detail) &
        bind(C, name="rm_thinfilm_ellipsometric_nsc") result(status)
      import
      real(c_double), value :: psi
      real(c_double), value :: delta
      real(c_double), intent(out) :: out(3)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ellipsometric_nsc

    function rm_thinfilm_pseudo_dielectric_from_angles(psi, delta, ambient, angle, out, detail) &
        bind(C, name="rm_thinfilm_pseudo_dielectric_from_angles") result(status)
      import
      real(c_double), value :: psi
      real(c_double), value :: delta
      real(c_double), value :: ambient
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_pseudo_dielectric_from_angles

    function rm_thinfilm_incoherent_stack_reflectance(polarization, ambient, layers, layers_len, exit, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_incoherent_stack_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      real(c_double), value :: exit
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_incoherent_stack_reflectance

    function rm_thinfilm_incoherent_stack_transmittance(polarization, ambient, layers, layers_len, exit, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_incoherent_stack_transmittance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      real(c_double), value :: exit
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_incoherent_stack_transmittance

    function rm_thinfilm_incoherent_stack_absorptance(polarization, ambient, layers, layers_len, exit, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_incoherent_stack_absorptance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      real(c_double), value :: exit
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_incoherent_stack_absorptance

    function rm_thinfilm_stack_layer_absorptance(polarization, ambient, layers, layers_len, substrate, wavelength, angle, layer, out, detail) &
        bind(C, name="rm_thinfilm_stack_layer_absorptance") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      integer(c_size_t), value :: layer
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_layer_absorptance

    function rm_thinfilm_stack_flux_at(polarization, ambient, layers, layers_len, substrate, wavelength, angle, layer, depth, out, detail) &
        bind(C, name="rm_thinfilm_stack_flux_at") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      integer(c_size_t), value :: layer
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_flux_at

    function rm_thinfilm_stack_absorption_density(polarization, ambient, layers, layers_len, substrate, wavelength, angle, layer, depth, out, detail) &
        bind(C, name="rm_thinfilm_stack_absorption_density") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      integer(c_size_t), value :: layer
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_absorption_density

    function rm_thinfilm_stack_layer_absorptances(polarization, ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_layer_absorptances") result(status)
      import
      integer(c_int32_t), value :: polarization
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_layer_absorptances

    function rm_thinfilm_stack_ellipsometric_angles(ambient, layers, layers_len, substrate, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_stack_ellipsometric_angles") result(status)
      import
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: layers(*)
      integer(c_size_t), value :: layers_len
      complex(c_double), intent(in) :: substrate
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_stack_ellipsometric_angles

    function rm_thinfilm_tir_phase_shifts(incident, transmitted, angle, out, detail) &
        bind(C, name="rm_thinfilm_tir_phase_shifts") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), value :: angle
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_tir_phase_shifts

    function rm_thinfilm_tir_phase_difference(incident, transmitted, angle, out, detail) &
        bind(C, name="rm_thinfilm_tir_phase_difference") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), value :: angle
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_tir_phase_difference

    function rm_thinfilm_penetration_depth(incident, transmitted, angle, wavelength, out, detail) &
        bind(C, name="rm_thinfilm_penetration_depth") result(status)
      import
      real(c_double), value :: incident
      real(c_double), value :: transmitted
      real(c_double), value :: angle
      real(c_double), value :: wavelength
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_penetration_depth

    function rm_thinfilm_xyz_from_cielab(lab, white, out, detail) &
        bind(C, name="rm_thinfilm_xyz_from_cielab") result(status)
      import
      real(c_double), intent(in) :: lab(3)
      real(c_double), intent(in) :: white(3)
      real(c_double), intent(out) :: out(3)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_xyz_from_cielab

    function rm_thinfilm_cielch(lab, out, detail) &
        bind(C, name="rm_thinfilm_cielch") result(status)
      import
      real(c_double), intent(in) :: lab(3)
      real(c_double), intent(out) :: out(3)
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cielch

    function rm_thinfilm_delta_e76(lab1, lab2, out, detail) &
        bind(C, name="rm_thinfilm_delta_e76") result(status)
      import
      real(c_double), intent(in) :: lab1(3)
      real(c_double), intent(in) :: lab2(3)
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_delta_e76

    function rm_thinfilm_delta_e2000(lab1, lab2, out, detail) &
        bind(C, name="rm_thinfilm_delta_e2000") result(status)
      import
      real(c_double), intent(in) :: lab1(3)
      real(c_double), intent(in) :: lab2(3)
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_delta_e2000

    function rm_thinfilm_rough_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness, out, detail) &
        bind(C, name="rm_thinfilm_rough_reflection") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), value :: wavelength
      real(c_double), value :: roughness
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_reflection

    function rm_thinfilm_debye_waller_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness, out, detail) &
        bind(C, name="rm_thinfilm_debye_waller_reflection") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), value :: wavelength
      real(c_double), value :: roughness
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_debye_waller_reflection

    function rm_thinfilm_rough_transmission(polarization, incident, transmitted, tangential_index, wavelength, roughness, out, detail) &
        bind(C, name="rm_thinfilm_rough_transmission") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), value :: wavelength
      real(c_double), value :: roughness
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_transmission

    function rm_thinfilm_rough_interface_reflectance(polarization, incident, transmitted, tangential_index, wavelength, roughness, out, detail) &
        bind(C, name="rm_thinfilm_rough_interface_reflectance") result(status)
      import
      integer(c_int32_t), value :: polarization
      complex(c_double), intent(in) :: incident
      complex(c_double), intent(in) :: transmitted
      real(c_double), value :: tangential_index
      real(c_double), value :: wavelength
      real(c_double), value :: roughness
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_interface_reflectance

    function rm_thinfilm_film_phase_thickness(ambient, film, wavelength, angle, out, detail) &
        bind(C, name="rm_thinfilm_film_phase_thickness") result(status)
      import
      real(c_double), value :: ambient
      type(rm_layer), intent(in) :: film
      real(c_double), value :: wavelength
      real(c_double), value :: angle
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_phase_thickness

    function rm_thinfilm_film_extremum_wavelength(ambient, film_index, thickness, angle, order, out, detail) &
        bind(C, name="rm_thinfilm_film_extremum_wavelength") result(status)
      import
      real(c_double), value :: ambient
      real(c_double), value :: film_index
      real(c_double), value :: thickness
      real(c_double), value :: angle
      real(c_double), value :: order
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_extremum_wavelength

    function rm_thinfilm_film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, wavelength_2, out, detail) &
        bind(C, name="rm_thinfilm_film_thickness_from_fringes") result(status)
      import
      real(c_double), value :: ambient
      real(c_double), value :: film_index
      real(c_double), value :: angle
      real(c_double), value :: wavelength_1
      real(c_double), value :: wavelength_2
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_thickness_from_fringes

    function rm_thinfilm_error_kind(code) &
        bind(C, name="rm_thinfilm_error_kind") result(status)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: status
    end function rm_thinfilm_error_kind

    function rm_thinfilm_version() bind(C, name="rm_thinfilm_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function rm_thinfilm_version
  end interface
end module ricemath_thinfilm_c
