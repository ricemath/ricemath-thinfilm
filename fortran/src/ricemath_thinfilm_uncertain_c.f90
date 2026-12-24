! Written by fortran/gen/gen_uncertain.py. Do not edit by hand.
module ricemath_thinfilm_uncertain_c
  use, intrinsic :: iso_c_binding
  use ricemath_thinfilm_c, only: rm_error_detail
  implicit none
  private

  public :: rm_thinfilm_uncertain_note_text

  public :: rm_thinfilm_brewster_angle_propagate, &
      rm_thinfilm_critical_angle_propagate, &
      rm_thinfilm_refraction_angle_propagate, &
      rm_thinfilm_normal_index_propagate, &
      rm_thinfilm_fresnel_reflection_propagate, &
      rm_thinfilm_fresnel_transmission_propagate, &
      rm_thinfilm_interface_reflectance_propagate, &
      rm_thinfilm_interface_transmittance_propagate, &
      rm_thinfilm_film_reflection_propagate, &
      rm_thinfilm_film_transmission_propagate, &
      rm_thinfilm_film_reflectance_propagate, &
      rm_thinfilm_film_transmittance_propagate, &
      rm_thinfilm_internal_transmittance_propagate, &
      rm_thinfilm_cascade_reflectance_propagate, &
      rm_thinfilm_cascade_transmittance_propagate, &
      rm_thinfilm_slab_reflectance_propagate, &
      rm_thinfilm_slab_transmittance_propagate, &
      rm_thinfilm_pseudo_dielectric_propagate, &
      rm_thinfilm_quarter_wave_thickness_propagate, &
      rm_thinfilm_bragg_reflectance_propagate, &
      rm_thinfilm_bragg_bandwidth_propagate, &
      rm_thinfilm_ellipsometric_angles_propagate, &
      rm_thinfilm_rough_reflection_propagate, &
      rm_thinfilm_debye_waller_reflection_propagate, &
      rm_thinfilm_rough_transmission_propagate, &
      rm_thinfilm_rough_interface_reflectance_propagate, &
      rm_thinfilm_film_phase_thickness_propagate, &
      rm_thinfilm_film_extremum_wavelength_propagate, &
      rm_thinfilm_film_thickness_from_fringes_propagate, &
      rm_thinfilm_ideal_ar_index_propagate, &
      rm_thinfilm_quarter_wave_ar_reflectance_propagate, &
      rm_thinfilm_v_coat_thicknesses_propagate, &
      rm_thinfilm_rho_from_angles_propagate, &
      rm_thinfilm_ellipsometric_nsc_propagate, &
      rm_thinfilm_pseudo_dielectric_from_angles_propagate, &
      rm_thinfilm_tir_phase_shifts_propagate, &
      rm_thinfilm_tir_phase_difference_propagate, &
      rm_thinfilm_penetration_depth_propagate

  interface
    function rm_thinfilm_uncertain_note_text(note) result(text) &
        bind(C, name='rm_thinfilm_uncertain_note_text')
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: note
      type(c_ptr) :: text
    end function rm_thinfilm_uncertain_note_text

    function rm_thinfilm_brewster_angle_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_brewster_angle_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_brewster_angle_propagate

    function rm_thinfilm_critical_angle_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_critical_angle_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_critical_angle_propagate

    function rm_thinfilm_refraction_angle_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_refraction_angle_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_refraction_angle_propagate

    function rm_thinfilm_normal_index_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_normal_index_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_normal_index_propagate

    function rm_thinfilm_fresnel_reflection_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_fresnel_reflection_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_fresnel_reflection_propagate

    function rm_thinfilm_fresnel_transmission_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_fresnel_transmission_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_fresnel_transmission_propagate

    function rm_thinfilm_interface_reflectance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_interface_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_interface_reflectance_propagate

    function rm_thinfilm_interface_transmittance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_interface_transmittance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_interface_transmittance_propagate

    function rm_thinfilm_film_reflection_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_reflection_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_reflection_propagate

    function rm_thinfilm_film_transmission_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_transmission_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_transmission_propagate

    function rm_thinfilm_film_reflectance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_reflectance_propagate

    function rm_thinfilm_film_transmittance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_transmittance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_transmittance_propagate

    function rm_thinfilm_internal_transmittance_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_internal_transmittance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_internal_transmittance_propagate

    function rm_thinfilm_cascade_reflectance_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_cascade_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cascade_reflectance_propagate

    function rm_thinfilm_cascade_transmittance_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_cascade_transmittance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_cascade_transmittance_propagate

    function rm_thinfilm_slab_reflectance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_slab_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_slab_reflectance_propagate

    function rm_thinfilm_slab_transmittance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_slab_transmittance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_slab_transmittance_propagate

    function rm_thinfilm_pseudo_dielectric_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_pseudo_dielectric_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_pseudo_dielectric_propagate

    function rm_thinfilm_quarter_wave_thickness_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_quarter_wave_thickness_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_quarter_wave_thickness_propagate

    function rm_thinfilm_bragg_reflectance_propagate( &
        pairs, value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, &
        detail) result(status) &
        bind(C, name='rm_thinfilm_bragg_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: pairs
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_bragg_reflectance_propagate

    function rm_thinfilm_bragg_bandwidth_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_bragg_bandwidth_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_bragg_bandwidth_propagate

    function rm_thinfilm_ellipsometric_angles_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_ellipsometric_angles_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ellipsometric_angles_propagate

    function rm_thinfilm_rough_reflection_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_rough_reflection_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_reflection_propagate

    function rm_thinfilm_debye_waller_reflection_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_debye_waller_reflection_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_debye_waller_reflection_propagate

    function rm_thinfilm_rough_transmission_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_rough_transmission_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_transmission_propagate

    function rm_thinfilm_rough_interface_reflectance_propagate( &
        polarization, value, std_dev, correlation, out_value, out_std_dev, out_note, &
        gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_rough_interface_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      integer(c_int32_t), value :: polarization
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rough_interface_reflectance_propagate

    function rm_thinfilm_film_phase_thickness_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_phase_thickness_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_phase_thickness_propagate

    function rm_thinfilm_film_extremum_wavelength_propagate( &
        order, value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, &
        detail) result(status) &
        bind(C, name='rm_thinfilm_film_extremum_wavelength_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), value :: order
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_extremum_wavelength_propagate

    function rm_thinfilm_film_thickness_from_fringes_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_film_thickness_from_fringes_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_film_thickness_from_fringes_propagate

    function rm_thinfilm_ideal_ar_index_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_ideal_ar_index_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ideal_ar_index_propagate

    function rm_thinfilm_quarter_wave_ar_reflectance_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_quarter_wave_ar_reflectance_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_quarter_wave_ar_reflectance_propagate

    function rm_thinfilm_v_coat_thicknesses_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_v_coat_thicknesses_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_v_coat_thicknesses_propagate

    function rm_thinfilm_rho_from_angles_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_rho_from_angles_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_rho_from_angles_propagate

    function rm_thinfilm_ellipsometric_nsc_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_ellipsometric_nsc_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_ellipsometric_nsc_propagate

    function rm_thinfilm_pseudo_dielectric_from_angles_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_pseudo_dielectric_from_angles_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_pseudo_dielectric_from_angles_propagate

    function rm_thinfilm_tir_phase_shifts_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_tir_phase_shifts_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_tir_phase_shifts_propagate

    function rm_thinfilm_tir_phase_difference_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_tir_phase_difference_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_tir_phase_difference_propagate

    function rm_thinfilm_penetration_depth_propagate( &
        value, std_dev, correlation, out_value, out_std_dev, out_note, gradient, detail) result(status) &
        bind(C, name='rm_thinfilm_penetration_depth_propagate')
      import :: c_int32_t, c_double, c_ptr, rm_error_detail
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: correlation
      real(c_double), intent(out) :: out_value(*), out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      type(c_ptr), value :: gradient
      type(rm_error_detail), intent(out) :: detail
      integer(c_int32_t) :: status
    end function rm_thinfilm_penetration_depth_propagate

  end interface
end module ricemath_thinfilm_uncertain_c
