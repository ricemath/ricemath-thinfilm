! Written by fortran/gen/gen_uncertain.py. Do not edit by hand.
! Numbers with uncertainty. A plain call does not change. Use this module instead of
! ricemath_thinfilm to call each in-scope function with `measured` inputs: the generic name is the
! plain name, and the plain procedure is one specific of that generic.
module ricemath_thinfilm_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm
  use ricemath_thinfilm_uncertain_c
  implicit none
  private

  integer, parameter, public :: RM_BAD_STD_DEV = 6
  integer, parameter, public :: RM_BAD_CORRELATION = 7
  integer, parameter, public :: RM_UNAVAILABLE = 8
  integer, parameter, public :: RM_NOTE_NONE = 0
  integer, parameter, public :: RM_NOTE_NEAR_LIMIT = 1
  integer, parameter, public :: RM_NOTE_UNAVAILABLE = 2

  !> One number with its standard deviation. The note is empty, or it holds the text
  !> "near_limit" or "unavailable" and the name of the input.
  type, public :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer :: note_code = 0
    character(len=160) :: note = ' '
  end type measured

  type, public :: measured_complex
    type(measured) :: re
    type(measured) :: im
  end type measured_complex

  type, public :: measured_layer
    type(measured_complex) :: index
    type(measured) :: thickness
  end type measured_layer

  interface thinfilm_note_text
    module procedure note_text_real, note_text_complex
  end interface thinfilm_note_text

  public :: thinfilm_note_text
  public :: RM_OK, RM_INVALID_INPUT, RM_NO_VALUE, RM_NULL_POINTER, RM_PANIC, RM_UNKNOWN_ERROR, &
      RM_POLARIZATION_S, RM_POLARIZATION_P, RM_MAX_LAYERS, rm_error_detail, rm_layer, thinfilm_detail_text, thinfilm_chromaticity, thinfilm_cielab, thinfilm_stack_reflection, thinfilm_stack_transmission, thinfilm_stack_reflectance, thinfilm_stack_transmittance, thinfilm_stack_absorptance, thinfilm_tristimulus, thinfilm_incoherent_stack_reflectance, thinfilm_incoherent_stack_transmittance, thinfilm_incoherent_stack_absorptance, thinfilm_stack_layer_absorptance, thinfilm_stack_flux_at, thinfilm_stack_absorption_density, thinfilm_stack_layer_absorptances, thinfilm_stack_ellipsometric_angles, thinfilm_xyz_from_cielab, thinfilm_cielch, thinfilm_delta_e76, thinfilm_delta_e2000, thinfilm_error_kind


  public :: thinfilm_brewster_angle, thinfilm_critical_angle, &
      thinfilm_refraction_angle, thinfilm_normal_index, thinfilm_fresnel_reflection, &
      thinfilm_fresnel_transmission, thinfilm_interface_reflectance, &
      thinfilm_interface_transmittance, thinfilm_film_reflection, &
      thinfilm_film_transmission, thinfilm_film_reflectance, &
      thinfilm_film_transmittance, thinfilm_internal_transmittance, &
      thinfilm_cascade_reflectance, thinfilm_cascade_transmittance, &
      thinfilm_slab_reflectance, thinfilm_slab_transmittance, &
      thinfilm_pseudo_dielectric, thinfilm_quarter_wave_thickness, &
      thinfilm_bragg_reflectance, thinfilm_bragg_bandwidth, &
      thinfilm_ellipsometric_angles, thinfilm_rough_reflection, &
      thinfilm_debye_waller_reflection, thinfilm_rough_transmission, &
      thinfilm_rough_interface_reflectance, thinfilm_film_phase_thickness, &
      thinfilm_film_extremum_wavelength, thinfilm_film_thickness_from_fringes, &
      thinfilm_ideal_ar_index, thinfilm_quarter_wave_ar_reflectance, &
      thinfilm_v_coat_thicknesses, thinfilm_rho_from_angles, &
      thinfilm_ellipsometric_nsc, thinfilm_pseudo_dielectric_from_angles, &
      thinfilm_tir_phase_shifts, thinfilm_tir_phase_difference, &
      thinfilm_penetration_depth

  interface thinfilm_brewster_angle
    module procedure thinfilm_brewster_angle, thinfilm_brewster_angle_measured
  end interface thinfilm_brewster_angle

  interface thinfilm_critical_angle
    module procedure thinfilm_critical_angle, thinfilm_critical_angle_measured
  end interface thinfilm_critical_angle

  interface thinfilm_refraction_angle
    module procedure thinfilm_refraction_angle, thinfilm_refraction_angle_measured
  end interface thinfilm_refraction_angle

  interface thinfilm_normal_index
    module procedure thinfilm_normal_index, thinfilm_normal_index_measured
  end interface thinfilm_normal_index

  interface thinfilm_fresnel_reflection
    module procedure thinfilm_fresnel_reflection, thinfilm_fresnel_reflection_measured
  end interface thinfilm_fresnel_reflection

  interface thinfilm_fresnel_transmission
    module procedure thinfilm_fresnel_transmission, thinfilm_fresnel_transmission_measured
  end interface thinfilm_fresnel_transmission

  interface thinfilm_interface_reflectance
    module procedure thinfilm_interface_reflectance, thinfilm_interface_reflectance_measured
  end interface thinfilm_interface_reflectance

  interface thinfilm_interface_transmittance
    module procedure thinfilm_interface_transmittance, thinfilm_interface_transmittance_measured
  end interface thinfilm_interface_transmittance

  interface thinfilm_film_reflection
    module procedure thinfilm_film_reflection, thinfilm_film_reflection_measured
  end interface thinfilm_film_reflection

  interface thinfilm_film_transmission
    module procedure thinfilm_film_transmission, thinfilm_film_transmission_measured
  end interface thinfilm_film_transmission

  interface thinfilm_film_reflectance
    module procedure thinfilm_film_reflectance, thinfilm_film_reflectance_measured
  end interface thinfilm_film_reflectance

  interface thinfilm_film_transmittance
    module procedure thinfilm_film_transmittance, thinfilm_film_transmittance_measured
  end interface thinfilm_film_transmittance

  interface thinfilm_internal_transmittance
    module procedure thinfilm_internal_transmittance, thinfilm_internal_transmittance_measured
  end interface thinfilm_internal_transmittance

  interface thinfilm_cascade_reflectance
    module procedure thinfilm_cascade_reflectance, thinfilm_cascade_reflectance_measured
  end interface thinfilm_cascade_reflectance

  interface thinfilm_cascade_transmittance
    module procedure thinfilm_cascade_transmittance, thinfilm_cascade_transmittance_measured
  end interface thinfilm_cascade_transmittance

  interface thinfilm_slab_reflectance
    module procedure thinfilm_slab_reflectance, thinfilm_slab_reflectance_measured
  end interface thinfilm_slab_reflectance

  interface thinfilm_slab_transmittance
    module procedure thinfilm_slab_transmittance, thinfilm_slab_transmittance_measured
  end interface thinfilm_slab_transmittance

  interface thinfilm_pseudo_dielectric
    module procedure thinfilm_pseudo_dielectric, thinfilm_pseudo_dielectric_measured
  end interface thinfilm_pseudo_dielectric

  interface thinfilm_quarter_wave_thickness
    module procedure thinfilm_quarter_wave_thickness, thinfilm_quarter_wave_thickness_measured
  end interface thinfilm_quarter_wave_thickness

  interface thinfilm_bragg_reflectance
    module procedure thinfilm_bragg_reflectance, thinfilm_bragg_reflectance_measured
  end interface thinfilm_bragg_reflectance

  interface thinfilm_bragg_bandwidth
    module procedure thinfilm_bragg_bandwidth, thinfilm_bragg_bandwidth_measured
  end interface thinfilm_bragg_bandwidth

  interface thinfilm_ellipsometric_angles
    module procedure thinfilm_ellipsometric_angles, thinfilm_ellipsometric_angles_measured
  end interface thinfilm_ellipsometric_angles

  interface thinfilm_rough_reflection
    module procedure thinfilm_rough_reflection, thinfilm_rough_reflection_measured
  end interface thinfilm_rough_reflection

  interface thinfilm_debye_waller_reflection
    module procedure thinfilm_debye_waller_reflection, thinfilm_debye_waller_reflection_measured
  end interface thinfilm_debye_waller_reflection

  interface thinfilm_rough_transmission
    module procedure thinfilm_rough_transmission, thinfilm_rough_transmission_measured
  end interface thinfilm_rough_transmission

  interface thinfilm_rough_interface_reflectance
    module procedure thinfilm_rough_interface_reflectance, thinfilm_rough_interface_reflectance_measured
  end interface thinfilm_rough_interface_reflectance

  interface thinfilm_film_phase_thickness
    module procedure thinfilm_film_phase_thickness, thinfilm_film_phase_thickness_measured
  end interface thinfilm_film_phase_thickness

  interface thinfilm_film_extremum_wavelength
    module procedure thinfilm_film_extremum_wavelength, thinfilm_film_extremum_wavelength_measured
  end interface thinfilm_film_extremum_wavelength

  interface thinfilm_film_thickness_from_fringes
    module procedure thinfilm_film_thickness_from_fringes, thinfilm_film_thickness_from_fringes_measured
  end interface thinfilm_film_thickness_from_fringes

  interface thinfilm_ideal_ar_index
    module procedure thinfilm_ideal_ar_index, thinfilm_ideal_ar_index_measured
  end interface thinfilm_ideal_ar_index

  interface thinfilm_quarter_wave_ar_reflectance
    module procedure thinfilm_quarter_wave_ar_reflectance, thinfilm_quarter_wave_ar_reflectance_measured
  end interface thinfilm_quarter_wave_ar_reflectance

  interface thinfilm_v_coat_thicknesses
    module procedure thinfilm_v_coat_thicknesses, thinfilm_v_coat_thicknesses_measured
  end interface thinfilm_v_coat_thicknesses

  interface thinfilm_rho_from_angles
    module procedure thinfilm_rho_from_angles, thinfilm_rho_from_angles_measured
  end interface thinfilm_rho_from_angles

  interface thinfilm_ellipsometric_nsc
    module procedure thinfilm_ellipsometric_nsc, thinfilm_ellipsometric_nsc_measured
  end interface thinfilm_ellipsometric_nsc

  interface thinfilm_pseudo_dielectric_from_angles
    module procedure thinfilm_pseudo_dielectric_from_angles, thinfilm_pseudo_dielectric_from_angles_measured
  end interface thinfilm_pseudo_dielectric_from_angles

  interface thinfilm_tir_phase_shifts
    module procedure thinfilm_tir_phase_shifts, thinfilm_tir_phase_shifts_measured
  end interface thinfilm_tir_phase_shifts

  interface thinfilm_tir_phase_difference
    module procedure thinfilm_tir_phase_difference, thinfilm_tir_phase_difference_measured
  end interface thinfilm_tir_phase_difference

  interface thinfilm_penetration_depth
    module procedure thinfilm_penetration_depth, thinfilm_penetration_depth_measured
  end interface thinfilm_penetration_depth


contains

  function c_text(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    type(c_ptr) :: q
    integer :: i
    q = rm_thinfilm_uncertain_note_text(int(code, c_int32_t))
    call c_f_pointer(q, p, [256])
    i = 1
    do while (i < 256)
      if (p(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: text)
    text = transfer(p(1:i - 1), text)
  end function c_text

  subroutine fill(m, val, sd, code, names)
    type(measured), intent(inout) :: m
    real(c_double), intent(in) :: val, sd
    integer(c_int32_t), intent(in) :: code
    character(len=32), intent(in) :: names(:)
    integer :: pos
    m%value = val
    m%std_dev = sd
    m%note_code = int(code)
    m%note = ' '
    if (code == 0) return
    pos = int(code) / 256
    m%note = c_text(iand(int(code), 255))
    if (pos >= 1 .and. pos <= size(names)) then
      m%note = trim(m%note) // ' [input: ' // trim(names(pos)) // ']'
    end if
  end subroutine fill

  function note_text_real(m) result(text)
    type(measured), intent(in) :: m
    character(len=:), allocatable :: text
    text = trim(m%note)
  end function note_text_real

  function note_text_complex(m) result(text)
    type(measured_complex), intent(in) :: m
    character(len=:), allocatable :: text
    if (m%re%note_code /= 0) then
      text = trim(m%re%note)
    else
      text = trim(m%im%note)
    end if
  end function note_text_complex


  function thinfilm_brewster_angle_measured(&
      incident, transmitted, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value]
    s = [incident%std_dev, transmitted%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_brewster_angle_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_brewster_angle_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_brewster_angle_measured

  function thinfilm_critical_angle_measured(&
      incident, transmitted, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value]
    s = [incident%std_dev, transmitted%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_critical_angle_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_critical_angle_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_critical_angle_measured

  function thinfilm_refraction_angle_measured(&
      incident, transmitted, angle, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value, angle%value]
    s = [incident%std_dev, transmitted%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_refraction_angle_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_refraction_angle_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_refraction_angle_measured

  function thinfilm_normal_index_measured(&
      index, tangential_index, out, detail, correlation, gradient) result(status)
    type(measured_complex), intent(in) :: index
    type(measured), intent(in) :: tangential_index
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'index.re', &
        'index.im', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [index%re%value, index%im%value, tangential_index%value]
    s = [index%re%std_dev, index%im%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_normal_index_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_normal_index_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_normal_index_measured

  function thinfilm_fresnel_reflection_measured(&
      polarization, incident, transmitted, tangential_index, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_fresnel_reflection_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_fresnel_reflection_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_fresnel_reflection_measured

  function thinfilm_fresnel_transmission_measured(&
      polarization, incident, transmitted, tangential_index, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_fresnel_transmission_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_fresnel_transmission_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_fresnel_transmission_measured

  function thinfilm_interface_reflectance_measured(&
      polarization, incident, transmitted, tangential_index, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_interface_reflectance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_interface_reflectance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_interface_reflectance_measured

  function thinfilm_interface_transmittance_measured(&
      polarization, incident, transmitted, tangential_index, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_interface_transmittance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_interface_transmittance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_interface_transmittance_measured

  function thinfilm_film_reflection_measured(&
      polarization, ambient, film, substrate, wavelength, angle, out, detail, &
      correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: film
    type(measured_complex), intent(in) :: substrate
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 8, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film.index.re', 'film.index.im', 'film.thickness', 'substrate.re', &
        'substrate.im', 'wavelength', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%index%re%value, film%index%im%value, film%thickness%value, &
        substrate%re%value, substrate%im%value, wavelength%value, angle%value]
    s = [ambient%std_dev, film%index%re%std_dev, film%index%im%std_dev, &
        film%thickness%std_dev, substrate%re%std_dev, substrate%im%std_dev, &
        wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_reflection_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_reflection_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_reflection_measured

  function thinfilm_film_transmission_measured(&
      polarization, ambient, film, substrate, wavelength, angle, out, detail, &
      correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: film
    type(measured_complex), intent(in) :: substrate
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 8, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film.index.re', 'film.index.im', 'film.thickness', 'substrate.re', &
        'substrate.im', 'wavelength', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%index%re%value, film%index%im%value, film%thickness%value, &
        substrate%re%value, substrate%im%value, wavelength%value, angle%value]
    s = [ambient%std_dev, film%index%re%std_dev, film%index%im%std_dev, &
        film%thickness%std_dev, substrate%re%std_dev, substrate%im%std_dev, &
        wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_transmission_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_transmission_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_transmission_measured

  function thinfilm_film_reflectance_measured(&
      polarization, ambient, film, substrate, wavelength, angle, out, detail, &
      correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: film
    type(measured_complex), intent(in) :: substrate
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 8, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film.index.re', 'film.index.im', 'film.thickness', 'substrate.re', &
        'substrate.im', 'wavelength', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%index%re%value, film%index%im%value, film%thickness%value, &
        substrate%re%value, substrate%im%value, wavelength%value, angle%value]
    s = [ambient%std_dev, film%index%re%std_dev, film%index%im%std_dev, &
        film%thickness%std_dev, substrate%re%std_dev, substrate%im%std_dev, &
        wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_reflectance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_reflectance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_reflectance_measured

  function thinfilm_film_transmittance_measured(&
      polarization, ambient, film, substrate, wavelength, angle, out, detail, &
      correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: film
    type(measured_complex), intent(in) :: substrate
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 8, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film.index.re', 'film.index.im', 'film.thickness', 'substrate.re', &
        'substrate.im', 'wavelength', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%index%re%value, film%index%im%value, film%thickness%value, &
        substrate%re%value, substrate%im%value, wavelength%value, angle%value]
    s = [ambient%std_dev, film%index%re%std_dev, film%index%im%std_dev, &
        film%thickness%std_dev, substrate%re%std_dev, substrate%im%std_dev, &
        wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_transmittance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_transmittance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_transmittance_measured

  function thinfilm_internal_transmittance_measured(&
      layer, tangential_index, wavelength, out, detail, correlation, gradient) result(status)
    type(measured_layer), intent(in) :: layer
    type(measured), intent(in) :: tangential_index
    type(measured), intent(in) :: wavelength
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: &
        'layer.index.re', 'layer.index.im', 'layer.thickness', 'tangential_index', &
        'wavelength']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [layer%index%re%value, layer%index%im%value, layer%thickness%value, &
        tangential_index%value, wavelength%value]
    s = [layer%index%re%std_dev, layer%index%im%std_dev, layer%thickness%std_dev, &
        tangential_index%std_dev, wavelength%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_internal_transmittance_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_internal_transmittance_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_internal_transmittance_measured

  function thinfilm_cascade_reflectance_measured(&
      front_reflectance, front_transmittance, front_reflectance_back, &
      front_transmittance_back, back_reflectance, internal, out, detail, correlation, &
      gradient) result(status)
    type(measured), intent(in) :: front_reflectance
    type(measured), intent(in) :: front_transmittance
    type(measured), intent(in) :: front_reflectance_back
    type(measured), intent(in) :: front_transmittance_back
    type(measured), intent(in) :: back_reflectance
    type(measured), intent(in) :: internal
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 6, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: &
        'front_reflectance', 'front_transmittance', 'front_reflectance_back', &
        'front_transmittance_back', 'back_reflectance', 'internal']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [front_reflectance%value, front_transmittance%value, &
        front_reflectance_back%value, front_transmittance_back%value, &
        back_reflectance%value, internal%value]
    s = [front_reflectance%std_dev, front_transmittance%std_dev, &
        front_reflectance_back%std_dev, front_transmittance_back%std_dev, &
        back_reflectance%std_dev, internal%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_cascade_reflectance_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_cascade_reflectance_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_cascade_reflectance_measured

  function thinfilm_cascade_transmittance_measured(&
      front_transmittance, front_reflectance_back, back_reflectance, &
      back_transmittance, internal, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: front_transmittance
    type(measured), intent(in) :: front_reflectance_back
    type(measured), intent(in) :: back_reflectance
    type(measured), intent(in) :: back_transmittance
    type(measured), intent(in) :: internal
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: &
        'front_transmittance', 'front_reflectance_back', 'back_reflectance', &
        'back_transmittance', 'internal']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [front_transmittance%value, front_reflectance_back%value, &
        back_reflectance%value, back_transmittance%value, internal%value]
    s = [front_transmittance%std_dev, front_reflectance_back%std_dev, &
        back_reflectance%std_dev, back_transmittance%std_dev, internal%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_cascade_transmittance_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_cascade_transmittance_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_cascade_transmittance_measured

  function thinfilm_slab_reflectance_measured(&
      polarization, ambient, slab, exit, wavelength, angle, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: slab
    type(measured), intent(in) :: exit
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'slab.index.re', 'slab.index.im', 'slab.thickness', 'exit', 'wavelength', &
        'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, slab%index%re%value, slab%index%im%value, slab%thickness%value, &
        exit%value, wavelength%value, angle%value]
    s = [ambient%std_dev, slab%index%re%std_dev, slab%index%im%std_dev, &
        slab%thickness%std_dev, exit%std_dev, wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_slab_reflectance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_slab_reflectance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_slab_reflectance_measured

  function thinfilm_slab_transmittance_measured(&
      polarization, ambient, slab, exit, wavelength, angle, out, detail, correlation, &
      gradient) result(status)
    integer, intent(in) :: polarization
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: slab
    type(measured), intent(in) :: exit
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'slab.index.re', 'slab.index.im', 'slab.thickness', 'exit', 'wavelength', &
        'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, slab%index%re%value, slab%index%im%value, slab%thickness%value, &
        exit%value, wavelength%value, angle%value]
    s = [ambient%std_dev, slab%index%re%std_dev, slab%index%im%std_dev, &
        slab%thickness%std_dev, exit%std_dev, wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_slab_transmittance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_slab_transmittance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_slab_transmittance_measured

  function thinfilm_pseudo_dielectric_measured(&
      r_p, r_s, ambient, angle, out, detail, correlation, gradient) result(status)
    type(measured_complex), intent(in) :: r_p
    type(measured_complex), intent(in) :: r_s
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: angle
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 6, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'r_p.re', &
        'r_p.im', 'r_s.re', 'r_s.im', 'ambient', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [r_p%re%value, r_p%im%value, r_s%re%value, r_s%im%value, ambient%value, &
        angle%value]
    s = [r_p%re%std_dev, r_p%im%std_dev, r_s%re%std_dev, r_s%im%std_dev, &
        ambient%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_pseudo_dielectric_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_pseudo_dielectric_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_pseudo_dielectric_measured

  function thinfilm_quarter_wave_thickness_measured(&
      index, wavelength, tangential_index, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: index
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: tangential_index
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'index', &
        'wavelength', 'tangential_index']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [index%value, wavelength%value, tangential_index%value]
    s = [index%std_dev, wavelength%std_dev, tangential_index%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_quarter_wave_thickness_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_quarter_wave_thickness_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_quarter_wave_thickness_measured

  function thinfilm_bragg_reflectance_measured(&
      high, low, pairs, ambient, substrate, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: high
    type(measured), intent(in) :: low
    integer, intent(in) :: pairs
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: substrate
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 4, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'high', 'low', &
        'ambient', 'substrate']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [high%value, low%value, ambient%value, substrate%value]
    s = [high%std_dev, low%std_dev, ambient%std_dev, substrate%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_bragg_reflectance_propagate(int(pairs, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_bragg_reflectance_propagate(int(pairs, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_bragg_reflectance_measured

  function thinfilm_bragg_bandwidth_measured(&
      high, low, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: high
    type(measured), intent(in) :: low
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'high', 'low']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [high%value, low%value]
    s = [high%std_dev, low%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_bragg_bandwidth_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_bragg_bandwidth_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_bragg_bandwidth_measured

  function thinfilm_ellipsometric_angles_measured(&
      r_p, r_s, out, detail, correlation, gradient) result(status)
    type(measured_complex), intent(in) :: r_p
    type(measured_complex), intent(in) :: r_s
    type(measured), intent(inout) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 4, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'r_p.re', &
        'r_p.im', 'r_s.re', 'r_s.im']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [r_p%re%value, r_p%im%value, r_s%re%value, r_s%im%value]
    s = [r_p%re%std_dev, r_p%im%std_dev, r_s%re%std_dev, r_s%im%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_ellipsometric_angles_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_ellipsometric_angles_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out(1), ov(1), os(1), nt(1), names)
    call fill(out(2), ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_ellipsometric_angles_measured

  function thinfilm_rough_reflection_measured(&
      polarization, incident, transmitted, tangential_index, wavelength, roughness, &
      out, detail, correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: roughness
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index', &
        'wavelength', 'roughness']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value, wavelength%value, roughness%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev, wavelength%std_dev, &
        roughness%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_rough_reflection_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_rough_reflection_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_rough_reflection_measured

  function thinfilm_debye_waller_reflection_measured(&
      polarization, incident, transmitted, tangential_index, wavelength, roughness, &
      out, detail, correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: roughness
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index', &
        'wavelength', 'roughness']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value, wavelength%value, roughness%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev, wavelength%std_dev, &
        roughness%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_debye_waller_reflection_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_debye_waller_reflection_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_debye_waller_reflection_measured

  function thinfilm_rough_transmission_measured(&
      polarization, incident, transmitted, tangential_index, wavelength, roughness, &
      out, detail, correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: roughness
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index', &
        'wavelength', 'roughness']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value, wavelength%value, roughness%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev, wavelength%std_dev, &
        roughness%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_rough_transmission_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_rough_transmission_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_rough_transmission_measured

  function thinfilm_rough_interface_reflectance_measured(&
      polarization, incident, transmitted, tangential_index, wavelength, roughness, &
      out, detail, correlation, gradient) result(status)
    integer, intent(in) :: polarization
    type(measured_complex), intent(in) :: incident
    type(measured_complex), intent(in) :: transmitted
    type(measured), intent(in) :: tangential_index
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: roughness
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 7, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident.re', &
        'incident.im', 'transmitted.re', 'transmitted.im', 'tangential_index', &
        'wavelength', 'roughness']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%re%value, incident%im%value, transmitted%re%value, &
        transmitted%im%value, tangential_index%value, wavelength%value, roughness%value]
    s = [incident%re%std_dev, incident%im%std_dev, transmitted%re%std_dev, &
        transmitted%im%std_dev, tangential_index%std_dev, wavelength%std_dev, &
        roughness%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_rough_interface_reflectance_propagate(int(polarization, c_int32_t), v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_rough_interface_reflectance_propagate(int(polarization, c_int32_t), v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_rough_interface_reflectance_measured

  function thinfilm_film_phase_thickness_measured(&
      ambient, film, wavelength, angle, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured_layer), intent(in) :: film
    type(measured), intent(in) :: wavelength
    type(measured), intent(in) :: angle
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 6, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film.index.re', 'film.index.im', 'film.thickness', 'wavelength', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%index%re%value, film%index%im%value, film%thickness%value, &
        wavelength%value, angle%value]
    s = [ambient%std_dev, film%index%re%std_dev, film%index%im%std_dev, &
        film%thickness%std_dev, wavelength%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_phase_thickness_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_phase_thickness_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_phase_thickness_measured

  function thinfilm_film_extremum_wavelength_measured(&
      ambient, film_index, thickness, angle, order, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: film_index
    type(measured), intent(in) :: thickness
    type(measured), intent(in) :: angle
    real(c_double), intent(in) :: order
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 4, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film_index', 'thickness', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film_index%value, thickness%value, angle%value]
    s = [ambient%std_dev, film_index%std_dev, thickness%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_extremum_wavelength_propagate(order, v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_extremum_wavelength_propagate(order, v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_extremum_wavelength_measured

  function thinfilm_film_thickness_from_fringes_measured(&
      ambient, film_index, angle, wavelength_1, wavelength_2, out, detail, correlation, &
      gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: film_index
    type(measured), intent(in) :: angle
    type(measured), intent(in) :: wavelength_1
    type(measured), intent(in) :: wavelength_2
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film_index', 'angle', 'wavelength_1', 'wavelength_2']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film_index%value, angle%value, wavelength_1%value, &
        wavelength_2%value]
    s = [ambient%std_dev, film_index%std_dev, angle%std_dev, wavelength_1%std_dev, &
        wavelength_2%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_film_thickness_from_fringes_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_film_thickness_from_fringes_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_film_thickness_from_fringes_measured

  function thinfilm_ideal_ar_index_measured(&
      ambient, substrate, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: substrate
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'substrate']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, substrate%value]
    s = [ambient%std_dev, substrate%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_ideal_ar_index_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_ideal_ar_index_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_ideal_ar_index_measured

  function thinfilm_quarter_wave_ar_reflectance_measured(&
      ambient, film, substrate, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: film
    type(measured), intent(in) :: substrate
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'film', 'substrate']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, film%value, substrate%value]
    s = [ambient%std_dev, film%std_dev, substrate%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_quarter_wave_ar_reflectance_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_quarter_wave_ar_reflectance_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_quarter_wave_ar_reflectance_measured

  function thinfilm_v_coat_thicknesses_measured(&
      ambient, outer, inner, substrate, wavelength, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: outer
    type(measured), intent(in) :: inner
    type(measured), intent(in) :: substrate
    type(measured), intent(in) :: wavelength
    type(measured), intent(inout) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 5, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'ambient', &
        'outer', 'inner', 'substrate', 'wavelength']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [ambient%value, outer%value, inner%value, substrate%value, wavelength%value]
    s = [ambient%std_dev, outer%std_dev, inner%std_dev, substrate%std_dev, &
        wavelength%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_v_coat_thicknesses_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_v_coat_thicknesses_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out(1), ov(1), os(1), nt(1), names)
    call fill(out(2), ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_v_coat_thicknesses_measured

  function thinfilm_rho_from_angles_measured(&
      psi, delta, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: psi
    type(measured), intent(in) :: delta
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'psi', 'delta']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [psi%value, delta%value]
    s = [psi%std_dev, delta%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_rho_from_angles_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_rho_from_angles_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_rho_from_angles_measured

  function thinfilm_ellipsometric_nsc_measured(&
      psi, delta, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: psi
    type(measured), intent(in) :: delta
    type(measured), intent(inout) :: out(3)
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 2, n_out = 3
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'psi', 'delta']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [psi%value, delta%value]
    s = [psi%std_dev, delta%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_ellipsometric_nsc_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_ellipsometric_nsc_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out(1), ov(1), os(1), nt(1), names)
    call fill(out(2), ov(2), os(2), nt(2), names)
    call fill(out(3), ov(3), os(3), nt(3), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_ellipsometric_nsc_measured

  function thinfilm_pseudo_dielectric_from_angles_measured(&
      psi, delta, ambient, angle, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: psi
    type(measured), intent(in) :: delta
    type(measured), intent(in) :: ambient
    type(measured), intent(in) :: angle
    type(measured_complex), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 4, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'psi', 'delta', &
        'ambient', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [psi%value, delta%value, ambient%value, angle%value]
    s = [psi%std_dev, delta%std_dev, ambient%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_pseudo_dielectric_from_angles_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_pseudo_dielectric_from_angles_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out%re, ov(1), os(1), nt(1), names)
    call fill(out%im, ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_pseudo_dielectric_from_angles_measured

  function thinfilm_tir_phase_shifts_measured(&
      incident, transmitted, angle, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out(2)
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 2
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value, angle%value]
    s = [incident%std_dev, transmitted%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_tir_phase_shifts_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_tir_phase_shifts_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out(1), ov(1), os(1), nt(1), names)
    call fill(out(2), ov(2), os(2), nt(2), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_tir_phase_shifts_measured

  function thinfilm_tir_phase_difference_measured(&
      incident, transmitted, angle, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(in) :: angle
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 3, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted', 'angle']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value, angle%value]
    s = [incident%std_dev, transmitted%std_dev, angle%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_tir_phase_difference_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_tir_phase_difference_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_tir_phase_difference_measured

  function thinfilm_penetration_depth_measured(&
      incident, transmitted, angle, wavelength, out, detail, correlation, gradient) result(status)
    type(measured), intent(in) :: incident
    type(measured), intent(in) :: transmitted
    type(measured), intent(in) :: angle
    type(measured), intent(in) :: wavelength
    type(measured), intent(inout) :: out
    type(rm_error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), optional :: gradient(:, :)
    integer :: status
    integer, parameter :: n_in = 4, n_out = 1
    character(len=32), parameter :: names(n_in) = [character(len=32) :: 'incident', &
        'transmitted', 'angle', 'wavelength']
    real(c_double), target :: v(n_in), s(n_in), c(n_in, n_in), ov(n_out), os(n_out), g(n_in, n_out)
    integer(c_int32_t) :: nt(n_out)
    type(rm_error_detail) :: d
    if (present(correlation)) then
      if (size(correlation, 1) /= n_in .or. size(correlation, 2) /= n_in) then
        status = RM_BAD_CORRELATION
        return
      end if
    end if
    if (present(gradient)) then
      if (size(gradient, 1) /= n_out .or. size(gradient, 2) /= n_in) then
        status = RM_INVALID_INPUT
        return
      end if
    end if
    v = [incident%value, transmitted%value, angle%value, wavelength%value]
    s = [incident%std_dev, transmitted%std_dev, angle%std_dev, wavelength%std_dev]
    c = 0
    if (present(correlation)) then
      c = transpose(correlation)
      status = int(rm_thinfilm_penetration_depth_propagate(v, s, c_loc(c), ov, os, nt, c_loc(g), d))
    else
      status = int(rm_thinfilm_penetration_depth_propagate(v, s, c_null_ptr, ov, os, nt, c_loc(g), d))
    end if
    if (present(detail)) detail = d
    if (status /= 0) return
    call fill(out, ov(1), os(1), nt(1), names)
    if (present(gradient)) gradient = transpose(g)
  end function thinfilm_penetration_depth_measured

end module ricemath_thinfilm_uncertain
