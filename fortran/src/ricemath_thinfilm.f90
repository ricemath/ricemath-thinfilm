! Written by fortran/gen/gen_binding.py from capi/include/ricemath_thinfilm.h. Do not edit by hand.
module ricemath_thinfilm
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm_c
  implicit none
  private

  public :: RM_OK, RM_INVALID_INPUT, RM_NO_VALUE, RM_NULL_POINTER, RM_PANIC, RM_UNKNOWN_ERROR
  public :: RM_POLARIZATION_S, RM_POLARIZATION_P, RM_MAX_LAYERS, rm_error_detail, rm_layer
  public :: thinfilm_detail_text, thinfilm_version
  public :: thinfilm_normal_index, &
      thinfilm_fresnel_reflection, &
      thinfilm_fresnel_transmission, &
      thinfilm_interface_reflectance, &
      thinfilm_interface_transmittance, &
      thinfilm_brewster_angle, &
      thinfilm_critical_angle, &
      thinfilm_refraction_angle, &
      thinfilm_film_reflection, &
      thinfilm_film_transmission, &
      thinfilm_film_reflectance, &
      thinfilm_film_transmittance, &
      thinfilm_internal_transmittance, &
      thinfilm_cascade_reflectance, &
      thinfilm_cascade_transmittance, &
      thinfilm_slab_reflectance, &
      thinfilm_slab_transmittance, &
      thinfilm_pseudo_dielectric, &
      thinfilm_quarter_wave_thickness, &
      thinfilm_bragg_reflectance, &
      thinfilm_bragg_bandwidth, &
      thinfilm_ellipsometric_angles, &
      thinfilm_chromaticity, &
      thinfilm_cielab, &
      thinfilm_stack_reflection, &
      thinfilm_stack_transmission, &
      thinfilm_stack_reflectance, &
      thinfilm_stack_transmittance, &
      thinfilm_stack_absorptance, &
      thinfilm_tristimulus, &
      thinfilm_ideal_ar_index, &
      thinfilm_quarter_wave_ar_reflectance, &
      thinfilm_v_coat_thicknesses, &
      thinfilm_rho_from_angles, &
      thinfilm_ellipsometric_nsc, &
      thinfilm_pseudo_dielectric_from_angles, &
      thinfilm_incoherent_stack_reflectance, &
      thinfilm_incoherent_stack_transmittance, &
      thinfilm_incoherent_stack_absorptance, &
      thinfilm_stack_layer_absorptance, &
      thinfilm_stack_flux_at, &
      thinfilm_stack_absorption_density, &
      thinfilm_stack_layer_absorptances, &
      thinfilm_stack_ellipsometric_angles, &
      thinfilm_tir_phase_shifts, &
      thinfilm_tir_phase_difference, &
      thinfilm_penetration_depth, &
      thinfilm_xyz_from_cielab, &
      thinfilm_cielch, &
      thinfilm_delta_e76, &
      thinfilm_delta_e2000, &
      thinfilm_rough_reflection, &
      thinfilm_debye_waller_reflection, &
      thinfilm_rough_transmission, &
      thinfilm_rough_interface_reflectance, &
      thinfilm_film_phase_thickness, &
      thinfilm_film_extremum_wavelength, &
      thinfilm_film_thickness_from_fringes, &
      thinfilm_error_kind

contains

  function thinfilm_detail_text(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    integer :: i
    i = 1
    do while (i <= 128)
      if (detail%reason(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(detail%reason(1:i - 1), text)
  end function thinfilm_detail_text

  function thinfilm_version() result(text)
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    integer :: i
    call c_f_pointer(rm_thinfilm_version(), p, [64])
    i = 1
    do while (i < 64)
      if (p(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(p(1:i - 1), text)
  end function thinfilm_version

  function thinfilm_normal_index(index, tangential_index, out, detail) result(status)
    complex(c_double), intent(in) :: index
    real(c_double), intent(in) :: tangential_index
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_normal_index(index, tangential_index, out, d))
    if (present(detail)) detail = d
  end function thinfilm_normal_index

  function thinfilm_fresnel_reflection(polarization, incident, transmitted, &
      tangential_index, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_fresnel_reflection(int(polarization, c_int32_t), incident, &
        transmitted, tangential_index, out, d))
    if (present(detail)) detail = d
  end function thinfilm_fresnel_reflection

  function thinfilm_fresnel_transmission(polarization, incident, transmitted, &
      tangential_index, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_fresnel_transmission(int(polarization, c_int32_t), incident, &
        transmitted, tangential_index, out, d))
    if (present(detail)) detail = d
  end function thinfilm_fresnel_transmission

  function thinfilm_interface_reflectance(polarization, incident, transmitted, &
      tangential_index, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_interface_reflectance(int(polarization, c_int32_t), &
        incident, transmitted, tangential_index, out, d))
    if (present(detail)) detail = d
  end function thinfilm_interface_reflectance

  function thinfilm_interface_transmittance(polarization, incident, transmitted, &
      tangential_index, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_interface_transmittance(int(polarization, c_int32_t), &
        incident, transmitted, tangential_index, out, d))
    if (present(detail)) detail = d
  end function thinfilm_interface_transmittance

  function thinfilm_brewster_angle(incident, transmitted, out, detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_brewster_angle(incident, transmitted, out, d))
    if (present(detail)) detail = d
  end function thinfilm_brewster_angle

  function thinfilm_critical_angle(incident, transmitted, out, detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_critical_angle(incident, transmitted, out, d))
    if (present(detail)) detail = d
  end function thinfilm_critical_angle

  function thinfilm_refraction_angle(incident, transmitted, angle, out, &
      detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_refraction_angle(incident, transmitted, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_refraction_angle

  function thinfilm_film_reflection(polarization, ambient, film, substrate, wavelength, &
      angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: film
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_reflection(int(polarization, c_int32_t), ambient, film, &
        substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_reflection

  function thinfilm_film_transmission(polarization, ambient, film, substrate, wavelength, &
      angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: film
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_transmission(int(polarization, c_int32_t), ambient, &
        film, substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_transmission

  function thinfilm_film_reflectance(polarization, ambient, film, substrate, wavelength, &
      angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: film
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_reflectance(int(polarization, c_int32_t), ambient, &
        film, substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_reflectance

  function thinfilm_film_transmittance(polarization, ambient, film, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: film
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_transmittance(int(polarization, c_int32_t), ambient, &
        film, substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_transmittance

  function thinfilm_internal_transmittance(layer, tangential_index, wavelength, out, &
      detail) result(status)
    type(rm_layer), intent(in) :: layer
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_internal_transmittance(layer, tangential_index, wavelength, &
        out, d))
    if (present(detail)) detail = d
  end function thinfilm_internal_transmittance

  function thinfilm_cascade_reflectance(front_reflectance, front_transmittance, &
      front_reflectance_back, front_transmittance_back, back_reflectance, internal, out, &
      detail) result(status)
    real(c_double), intent(in) :: front_reflectance
    real(c_double), intent(in) :: front_transmittance
    real(c_double), intent(in) :: front_reflectance_back
    real(c_double), intent(in) :: front_transmittance_back
    real(c_double), intent(in) :: back_reflectance
    real(c_double), intent(in) :: internal
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_cascade_reflectance(front_reflectance, front_transmittance, &
        front_reflectance_back, front_transmittance_back, back_reflectance, internal, &
        out, d))
    if (present(detail)) detail = d
  end function thinfilm_cascade_reflectance

  function thinfilm_cascade_transmittance(front_transmittance, front_reflectance_back, &
      back_reflectance, back_transmittance, internal, out, detail) result(status)
    real(c_double), intent(in) :: front_transmittance
    real(c_double), intent(in) :: front_reflectance_back
    real(c_double), intent(in) :: back_reflectance
    real(c_double), intent(in) :: back_transmittance
    real(c_double), intent(in) :: internal
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_cascade_transmittance(front_transmittance, &
        front_reflectance_back, back_reflectance, back_transmittance, internal, out, d))
    if (present(detail)) detail = d
  end function thinfilm_cascade_transmittance

  function thinfilm_slab_reflectance(polarization, ambient, slab, exit, wavelength, &
      angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: slab
    real(c_double), intent(in) :: exit
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_slab_reflectance(int(polarization, c_int32_t), ambient, &
        slab, exit, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_slab_reflectance

  function thinfilm_slab_transmittance(polarization, ambient, slab, exit, wavelength, &
      angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: slab
    real(c_double), intent(in) :: exit
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_slab_transmittance(int(polarization, c_int32_t), ambient, &
        slab, exit, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_slab_transmittance

  function thinfilm_pseudo_dielectric(r_p, r_s, ambient, angle, out, &
      detail) result(status)
    complex(c_double), intent(in) :: r_p
    complex(c_double), intent(in) :: r_s
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_pseudo_dielectric(r_p, r_s, ambient, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_pseudo_dielectric

  function thinfilm_quarter_wave_thickness(index, wavelength, tangential_index, out, &
      detail) result(status)
    real(c_double), intent(in) :: index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_quarter_wave_thickness(index, wavelength, tangential_index, &
        out, d))
    if (present(detail)) detail = d
  end function thinfilm_quarter_wave_thickness

  function thinfilm_bragg_reflectance(high, low, pairs, ambient, substrate, out, &
      detail) result(status)
    real(c_double), intent(in) :: high
    real(c_double), intent(in) :: low
    integer, intent(in) :: pairs
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: substrate
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_bragg_reflectance(high, low, int(pairs, c_int32_t), ambient, &
        substrate, out, d))
    if (present(detail)) detail = d
  end function thinfilm_bragg_reflectance

  function thinfilm_bragg_bandwidth(high, low, out, detail) result(status)
    real(c_double), intent(in) :: high
    real(c_double), intent(in) :: low
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_bragg_bandwidth(high, low, out, d))
    if (present(detail)) detail = d
  end function thinfilm_bragg_bandwidth

  function thinfilm_ellipsometric_angles(r_p, r_s, out, detail) result(status)
    complex(c_double), intent(in) :: r_p
    complex(c_double), intent(in) :: r_s
    real(c_double), intent(out) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_ellipsometric_angles(r_p, r_s, out, d))
    if (present(detail)) detail = d
  end function thinfilm_ellipsometric_angles

  function thinfilm_chromaticity(xyz, out, detail) result(status)
    real(c_double), intent(in) :: xyz(3)
    real(c_double), intent(out) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_chromaticity(xyz, out, d))
    if (present(detail)) detail = d
  end function thinfilm_chromaticity

  function thinfilm_cielab(xyz, white, out, detail) result(status)
    real(c_double), intent(in) :: xyz(3)
    real(c_double), intent(in) :: white(3)
    real(c_double), intent(out) :: out(3)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_cielab(xyz, white, out, d))
    if (present(detail)) detail = d
  end function thinfilm_cielab

  function thinfilm_stack_reflection(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_reflection(int(polarization, c_int32_t), ambient, &
        layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_reflection

  function thinfilm_stack_transmission(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_transmission(int(polarization, c_int32_t), ambient, &
        layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_transmission

  function thinfilm_stack_reflectance(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_reflectance(int(polarization, c_int32_t), ambient, &
        layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_reflectance

  function thinfilm_stack_transmittance(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_transmittance(int(polarization, c_int32_t), ambient, &
        layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_transmittance

  function thinfilm_stack_absorptance(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_absorptance(int(polarization, c_int32_t), ambient, &
        layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_absorptance

  function thinfilm_tristimulus(spectrum, x_weights, y_weights, z_weights, out, &
      detail) result(status)
    real(c_double), intent(in) :: spectrum(:)
    real(c_double), intent(in) :: x_weights(:)
    real(c_double), intent(in) :: y_weights(:)
    real(c_double), intent(in) :: z_weights(:)
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    if (size(x_weights) /= size(spectrum) .or. size(y_weights) /= size(spectrum) &
        .or. size(z_weights) /= size(spectrum)) then
      status = RM_INVALID_INPUT
      if (present(detail)) then
        detail = rm_error_detail()
        detail%code = RM_INVALID_INPUT
      end if
      return
    end if
    status = int(rm_thinfilm_tristimulus(spectrum, x_weights, y_weights, z_weights, &
        int(size(spectrum), c_size_t), out, d))
    if (present(detail)) detail = d
  end function thinfilm_tristimulus

  function thinfilm_ideal_ar_index(ambient, substrate, out, detail) result(status)
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: substrate
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_ideal_ar_index(ambient, substrate, out, d))
    if (present(detail)) detail = d
  end function thinfilm_ideal_ar_index

  function thinfilm_quarter_wave_ar_reflectance(ambient, film, substrate, out, &
      detail) result(status)
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: film
    real(c_double), intent(in) :: substrate
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_quarter_wave_ar_reflectance(ambient, film, substrate, out, &
        d))
    if (present(detail)) detail = d
  end function thinfilm_quarter_wave_ar_reflectance

  function thinfilm_v_coat_thicknesses(ambient, outer, inner, substrate, wavelength, out, &
      detail) result(status)
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: outer
    real(c_double), intent(in) :: inner
    real(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(out) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_v_coat_thicknesses(ambient, outer, inner, substrate, &
        wavelength, out, d))
    if (present(detail)) detail = d
  end function thinfilm_v_coat_thicknesses

  function thinfilm_rho_from_angles(psi, delta, out, detail) result(status)
    real(c_double), intent(in) :: psi
    real(c_double), intent(in) :: delta
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_rho_from_angles(psi, delta, out, d))
    if (present(detail)) detail = d
  end function thinfilm_rho_from_angles

  function thinfilm_ellipsometric_nsc(psi, delta, out, detail) result(status)
    real(c_double), intent(in) :: psi
    real(c_double), intent(in) :: delta
    real(c_double), intent(out) :: out(3)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_ellipsometric_nsc(psi, delta, out, d))
    if (present(detail)) detail = d
  end function thinfilm_ellipsometric_nsc

  function thinfilm_pseudo_dielectric_from_angles(psi, delta, ambient, angle, out, &
      detail) result(status)
    real(c_double), intent(in) :: psi
    real(c_double), intent(in) :: delta
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_pseudo_dielectric_from_angles(psi, delta, ambient, angle, &
        out, d))
    if (present(detail)) detail = d
  end function thinfilm_pseudo_dielectric_from_angles

  function thinfilm_incoherent_stack_reflectance(polarization, ambient, layers, exit, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    real(c_double), intent(in) :: exit
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_incoherent_stack_reflectance(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), exit, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_incoherent_stack_reflectance

  function thinfilm_incoherent_stack_transmittance(polarization, ambient, layers, exit, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    real(c_double), intent(in) :: exit
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_incoherent_stack_transmittance(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), exit, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_incoherent_stack_transmittance

  function thinfilm_incoherent_stack_absorptance(polarization, ambient, layers, exit, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    real(c_double), intent(in) :: exit
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_incoherent_stack_absorptance(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), exit, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_incoherent_stack_absorptance

  function thinfilm_stack_layer_absorptance(polarization, ambient, layers, substrate, &
      wavelength, angle, layer, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    integer, intent(in) :: layer
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_layer_absorptance(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), substrate, wavelength, angle, &
        int(layer, c_size_t), out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_layer_absorptance

  function thinfilm_stack_flux_at(polarization, ambient, layers, substrate, wavelength, &
      angle, layer, depth, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    integer, intent(in) :: layer
    real(c_double), intent(in) :: depth
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_flux_at(int(polarization, c_int32_t), ambient, layers, &
        int(size(layers), c_size_t), substrate, wavelength, angle, int(layer, c_size_t), &
        depth, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_flux_at

  function thinfilm_stack_absorption_density(polarization, ambient, layers, substrate, &
      wavelength, angle, layer, depth, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    integer, intent(in) :: layer
    real(c_double), intent(in) :: depth
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_absorption_density(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), substrate, wavelength, angle, &
        int(layer, c_size_t), depth, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_absorption_density

  function thinfilm_stack_layer_absorptances(polarization, ambient, layers, substrate, &
      wavelength, angle, out, detail) result(status)
    integer, intent(in) :: polarization
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_layer_absorptances(int(polarization, c_int32_t), &
        ambient, layers, int(size(layers), c_size_t), substrate, wavelength, angle, out, &
        d))
    if (present(detail)) detail = d
  end function thinfilm_stack_layer_absorptances

  function thinfilm_stack_ellipsometric_angles(ambient, layers, substrate, wavelength, &
      angle, out, detail) result(status)
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: layers(:)
    complex(c_double), intent(in) :: substrate
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_stack_ellipsometric_angles(ambient, layers, &
        int(size(layers), c_size_t), substrate, wavelength, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_stack_ellipsometric_angles

  function thinfilm_tir_phase_shifts(incident, transmitted, angle, out, &
      detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_tir_phase_shifts(incident, transmitted, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_tir_phase_shifts

  function thinfilm_tir_phase_difference(incident, transmitted, angle, out, &
      detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_tir_phase_difference(incident, transmitted, angle, out, d))
    if (present(detail)) detail = d
  end function thinfilm_tir_phase_difference

  function thinfilm_penetration_depth(incident, transmitted, angle, wavelength, out, &
      detail) result(status)
    real(c_double), intent(in) :: incident
    real(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: angle
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_penetration_depth(incident, transmitted, angle, wavelength, &
        out, d))
    if (present(detail)) detail = d
  end function thinfilm_penetration_depth

  function thinfilm_xyz_from_cielab(lab, white, out, detail) result(status)
    real(c_double), intent(in) :: lab(3)
    real(c_double), intent(in) :: white(3)
    real(c_double), intent(out) :: out(3)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_xyz_from_cielab(lab, white, out, d))
    if (present(detail)) detail = d
  end function thinfilm_xyz_from_cielab

  function thinfilm_cielch(lab, out, detail) result(status)
    real(c_double), intent(in) :: lab(3)
    real(c_double), intent(out) :: out(3)
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_cielch(lab, out, d))
    if (present(detail)) detail = d
  end function thinfilm_cielch

  function thinfilm_delta_e76(lab1, lab2, out, detail) result(status)
    real(c_double), intent(in) :: lab1(3)
    real(c_double), intent(in) :: lab2(3)
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_delta_e76(lab1, lab2, out, d))
    if (present(detail)) detail = d
  end function thinfilm_delta_e76

  function thinfilm_delta_e2000(lab1, lab2, out, detail) result(status)
    real(c_double), intent(in) :: lab1(3)
    real(c_double), intent(in) :: lab2(3)
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_delta_e2000(lab1, lab2, out, d))
    if (present(detail)) detail = d
  end function thinfilm_delta_e2000

  function thinfilm_rough_reflection(polarization, incident, transmitted, &
      tangential_index, wavelength, roughness, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: roughness
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_rough_reflection(int(polarization, c_int32_t), incident, &
        transmitted, tangential_index, wavelength, roughness, out, d))
    if (present(detail)) detail = d
  end function thinfilm_rough_reflection

  function thinfilm_debye_waller_reflection(polarization, incident, transmitted, &
      tangential_index, wavelength, roughness, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: roughness
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_debye_waller_reflection(int(polarization, c_int32_t), &
        incident, transmitted, tangential_index, wavelength, roughness, out, d))
    if (present(detail)) detail = d
  end function thinfilm_debye_waller_reflection

  function thinfilm_rough_transmission(polarization, incident, transmitted, &
      tangential_index, wavelength, roughness, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: roughness
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_rough_transmission(int(polarization, c_int32_t), incident, &
        transmitted, tangential_index, wavelength, roughness, out, d))
    if (present(detail)) detail = d
  end function thinfilm_rough_transmission

  function thinfilm_rough_interface_reflectance(polarization, incident, transmitted, &
      tangential_index, wavelength, roughness, out, detail) result(status)
    integer, intent(in) :: polarization
    complex(c_double), intent(in) :: incident
    complex(c_double), intent(in) :: transmitted
    real(c_double), intent(in) :: tangential_index
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: roughness
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_rough_interface_reflectance(int(polarization, c_int32_t), &
        incident, transmitted, tangential_index, wavelength, roughness, out, d))
    if (present(detail)) detail = d
  end function thinfilm_rough_interface_reflectance

  function thinfilm_film_phase_thickness(ambient, film, wavelength, angle, out, &
      detail) result(status)
    real(c_double), intent(in) :: ambient
    type(rm_layer), intent(in) :: film
    real(c_double), intent(in) :: wavelength
    real(c_double), intent(in) :: angle
    complex(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_phase_thickness(ambient, film, wavelength, angle, out, &
        d))
    if (present(detail)) detail = d
  end function thinfilm_film_phase_thickness

  function thinfilm_film_extremum_wavelength(ambient, film_index, thickness, angle, &
      order, out, detail) result(status)
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: film_index
    real(c_double), intent(in) :: thickness
    real(c_double), intent(in) :: angle
    real(c_double), intent(in) :: order
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_extremum_wavelength(ambient, film_index, thickness, &
        angle, order, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_extremum_wavelength

  function thinfilm_film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, &
      wavelength_2, out, detail) result(status)
    real(c_double), intent(in) :: ambient
    real(c_double), intent(in) :: film_index
    real(c_double), intent(in) :: angle
    real(c_double), intent(in) :: wavelength_1
    real(c_double), intent(in) :: wavelength_2
    real(c_double), intent(out) :: out
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_film_thickness_from_fringes(ambient, film_index, angle, &
        wavelength_1, wavelength_2, out, d))
    if (present(detail)) detail = d
  end function thinfilm_film_thickness_from_fringes

  function thinfilm_error_kind(code, detail) result(status)
    integer, intent(in) :: code
    type(rm_error_detail), intent(out), optional :: detail
    integer :: status
    type(rm_error_detail) :: d
    status = int(rm_thinfilm_error_kind(int(code, c_int32_t)))
    if (present(detail)) detail = d
  end function thinfilm_error_kind
end module ricemath_thinfilm
