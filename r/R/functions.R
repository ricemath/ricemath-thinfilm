# Written by r/tools/gen_r.py from r/tools/r_head.R and capi/include/ricemath_thinfilm.h.

.polarization <- function(polarization) {
  if (is.character(polarization) && length(polarization) == 1L) {
    p <- tolower(polarization)
    if (p == "s") return(0L)
    if (p == "p") return(1L)
    stop("polarization must be \"s\", \"p\", 0 or 1", call. = FALSE)
  }
  polarization
}

.rm_result <- function(result) {
  if (result$status != 0L) {
    stop(structure(
      class = c("ricemath_thinfilm_error", "error", "condition"),
      list(
        message = if (nzchar(result$reason)) result$reason else "the call failed",
        call = sys.call(-1L),
        status = result$status,
        kind = result$status %% 256L,
        position = result$status %/% 256L,
        field = result$field
      )
    ))
  }
  result$value
}

#' The version of the C library
#' @return A string.
#' @export
thinfilm_version <- function() .Call(C_thinfilm_version)

#' The name of an error kind
#' @param code A status code.
#' @return A string.
#' @export
error_kind_name <- function(code) .Call(C_error_kind_name, code)

normal_index <- function(index, tangential_index) {
  .rm_result(.Call(C_normal_index, index, tangential_index))
}

normal_index_f32 <- function(index, tangential_index) {
  .rm_result(.Call(C_normal_index_f32, index, tangential_index))
}

fresnel_reflection <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_fresnel_reflection, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_reflection_f32 <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_fresnel_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_transmission <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_fresnel_transmission, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_transmission_f32 <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_fresnel_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_reflectance <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_reflectance_f32 <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_transmittance <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_interface_transmittance, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_transmittance_f32 <- function(polarization, incident, transmitted, tangential_index) {
  .rm_result(.Call(C_interface_transmittance_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

brewster_angle <- function(incident, transmitted) {
  .rm_result(.Call(C_brewster_angle, incident, transmitted))
}

brewster_angle_f32 <- function(incident, transmitted) {
  .rm_result(.Call(C_brewster_angle_f32, incident, transmitted))
}

critical_angle <- function(incident, transmitted) {
  .rm_result(.Call(C_critical_angle, incident, transmitted))
}

critical_angle_f32 <- function(incident, transmitted) {
  .rm_result(.Call(C_critical_angle_f32, incident, transmitted))
}

refraction_angle <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_refraction_angle, incident, transmitted, angle))
}

refraction_angle_f32 <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_refraction_angle_f32, incident, transmitted, angle))
}

film_reflection <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_reflection, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflection_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_reflection_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmission <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_transmission, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmission_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_transmission_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflectance <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_reflectance, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflectance_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_reflectance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmittance <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_transmittance, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmittance_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  .rm_result(.Call(C_film_transmittance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

internal_transmittance <- function(layer, tangential_index, wavelength) {
  .rm_result(.Call(C_internal_transmittance, layer, tangential_index, wavelength))
}

internal_transmittance_f32 <- function(layer, tangential_index, wavelength) {
  .rm_result(.Call(C_internal_transmittance_f32, layer, tangential_index, wavelength))
}

cascade_reflectance <- function(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal) {
  .rm_result(.Call(C_cascade_reflectance, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal))
}

cascade_reflectance_f32 <- function(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal) {
  .rm_result(.Call(C_cascade_reflectance_f32, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal))
}

cascade_transmittance <- function(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal) {
  .rm_result(.Call(C_cascade_transmittance, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal))
}

cascade_transmittance_f32 <- function(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal) {
  .rm_result(.Call(C_cascade_transmittance_f32, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal))
}

slab_reflectance <- function(polarization, ambient, slab, exit, wavelength, angle) {
  .rm_result(.Call(C_slab_reflectance, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_reflectance_f32 <- function(polarization, ambient, slab, exit, wavelength, angle) {
  .rm_result(.Call(C_slab_reflectance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_transmittance <- function(polarization, ambient, slab, exit, wavelength, angle) {
  .rm_result(.Call(C_slab_transmittance, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_transmittance_f32 <- function(polarization, ambient, slab, exit, wavelength, angle) {
  .rm_result(.Call(C_slab_transmittance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

pseudo_dielectric <- function(r_p, r_s, ambient, angle) {
  .rm_result(.Call(C_pseudo_dielectric, r_p, r_s, ambient, angle))
}

pseudo_dielectric_f32 <- function(r_p, r_s, ambient, angle) {
  .rm_result(.Call(C_pseudo_dielectric_f32, r_p, r_s, ambient, angle))
}

quarter_wave_thickness <- function(index, wavelength, tangential_index) {
  .rm_result(.Call(C_quarter_wave_thickness, index, wavelength, tangential_index))
}

quarter_wave_thickness_f32 <- function(index, wavelength, tangential_index) {
  .rm_result(.Call(C_quarter_wave_thickness_f32, index, wavelength, tangential_index))
}

bragg_reflectance <- function(high, low, pairs, ambient, substrate) {
  .rm_result(.Call(C_bragg_reflectance, high, low, pairs, ambient, substrate))
}

bragg_reflectance_f32 <- function(high, low, pairs, ambient, substrate) {
  .rm_result(.Call(C_bragg_reflectance_f32, high, low, pairs, ambient, substrate))
}

bragg_bandwidth <- function(high, low) {
  .rm_result(.Call(C_bragg_bandwidth, high, low))
}

bragg_bandwidth_f32 <- function(high, low) {
  .rm_result(.Call(C_bragg_bandwidth_f32, high, low))
}

ellipsometric_angles <- function(r_p, r_s) {
  .rm_result(.Call(C_ellipsometric_angles, r_p, r_s))
}

ellipsometric_angles_f32 <- function(r_p, r_s) {
  .rm_result(.Call(C_ellipsometric_angles_f32, r_p, r_s))
}

chromaticity <- function(xyz) {
  .rm_result(.Call(C_chromaticity, xyz))
}

chromaticity_f32 <- function(xyz) {
  .rm_result(.Call(C_chromaticity_f32, xyz))
}

cielab <- function(xyz, white) {
  .rm_result(.Call(C_cielab, xyz, white))
}

cielab_f32 <- function(xyz, white) {
  .rm_result(.Call(C_cielab_f32, xyz, white))
}

stack_reflection <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_reflection, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflection_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_reflection_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmission <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_transmission, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmission_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_transmission_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflectance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_reflectance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflectance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_reflectance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmittance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_transmittance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmittance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_transmittance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_absorptance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_absorptance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

tristimulus <- function(spectrum, x_weights, y_weights, z_weights) {
  .rm_result(.Call(C_tristimulus, spectrum, x_weights, y_weights, z_weights))
}

tristimulus_f32 <- function(spectrum, x_weights, y_weights, z_weights) {
  .rm_result(.Call(C_tristimulus_f32, spectrum, x_weights, y_weights, z_weights))
}

ideal_ar_index <- function(ambient, substrate) {
  .rm_result(.Call(C_ideal_ar_index, ambient, substrate))
}

ideal_ar_index_f32 <- function(ambient, substrate) {
  .rm_result(.Call(C_ideal_ar_index_f32, ambient, substrate))
}

quarter_wave_ar_reflectance <- function(ambient, film, substrate) {
  .rm_result(.Call(C_quarter_wave_ar_reflectance, ambient, film, substrate))
}

quarter_wave_ar_reflectance_f32 <- function(ambient, film, substrate) {
  .rm_result(.Call(C_quarter_wave_ar_reflectance_f32, ambient, film, substrate))
}

v_coat_thicknesses <- function(ambient, outer, inner, substrate, wavelength) {
  .rm_result(.Call(C_v_coat_thicknesses, ambient, outer, inner, substrate, wavelength))
}

v_coat_thicknesses_f32 <- function(ambient, outer, inner, substrate, wavelength) {
  .rm_result(.Call(C_v_coat_thicknesses_f32, ambient, outer, inner, substrate, wavelength))
}

rho_from_angles <- function(psi, delta) {
  .rm_result(.Call(C_rho_from_angles, psi, delta))
}

rho_from_angles_f32 <- function(psi, delta) {
  .rm_result(.Call(C_rho_from_angles_f32, psi, delta))
}

ellipsometric_nsc <- function(psi, delta) {
  .rm_result(.Call(C_ellipsometric_nsc, psi, delta))
}

ellipsometric_nsc_f32 <- function(psi, delta) {
  .rm_result(.Call(C_ellipsometric_nsc_f32, psi, delta))
}

pseudo_dielectric_from_angles <- function(psi, delta, ambient, angle) {
  .rm_result(.Call(C_pseudo_dielectric_from_angles, psi, delta, ambient, angle))
}

pseudo_dielectric_from_angles_f32 <- function(psi, delta, ambient, angle) {
  .rm_result(.Call(C_pseudo_dielectric_from_angles_f32, psi, delta, ambient, angle))
}

incoherent_stack_reflectance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_reflectance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_reflectance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_reflectance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_transmittance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_transmittance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_transmittance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_transmittance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_absorptance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_absorptance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_absorptance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  .rm_result(.Call(C_incoherent_stack_absorptance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

stack_layer_absorptance <- function(polarization, ambient, layers, substrate, wavelength, angle, layer) {
  .rm_result(.Call(C_stack_layer_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer))
}

stack_layer_absorptance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer) {
  .rm_result(.Call(C_stack_layer_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer))
}

stack_flux_at <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  .rm_result(.Call(C_stack_flux_at, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_flux_at_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  .rm_result(.Call(C_stack_flux_at_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_absorption_density <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  .rm_result(.Call(C_stack_absorption_density, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_absorption_density_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  .rm_result(.Call(C_stack_absorption_density_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_layer_absorptances <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_layer_absorptances, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_layer_absorptances_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_layer_absorptances_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_ellipsometric_angles <- function(ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_ellipsometric_angles, ambient, layers, substrate, wavelength, angle))
}

stack_ellipsometric_angles_f32 <- function(ambient, layers, substrate, wavelength, angle) {
  .rm_result(.Call(C_stack_ellipsometric_angles_f32, ambient, layers, substrate, wavelength, angle))
}

tir_phase_shifts <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_tir_phase_shifts, incident, transmitted, angle))
}

tir_phase_shifts_f32 <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_tir_phase_shifts_f32, incident, transmitted, angle))
}

tir_phase_difference <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_tir_phase_difference, incident, transmitted, angle))
}

tir_phase_difference_f32 <- function(incident, transmitted, angle) {
  .rm_result(.Call(C_tir_phase_difference_f32, incident, transmitted, angle))
}

penetration_depth <- function(incident, transmitted, angle, wavelength) {
  .rm_result(.Call(C_penetration_depth, incident, transmitted, angle, wavelength))
}

penetration_depth_f32 <- function(incident, transmitted, angle, wavelength) {
  .rm_result(.Call(C_penetration_depth_f32, incident, transmitted, angle, wavelength))
}

xyz_from_cielab <- function(lab, white) {
  .rm_result(.Call(C_xyz_from_cielab, lab, white))
}

xyz_from_cielab_f32 <- function(lab, white) {
  .rm_result(.Call(C_xyz_from_cielab_f32, lab, white))
}

cielch <- function(lab) {
  .rm_result(.Call(C_cielch, lab))
}

cielch_f32 <- function(lab) {
  .rm_result(.Call(C_cielch_f32, lab))
}

delta_e76 <- function(lab1, lab2) {
  .rm_result(.Call(C_delta_e76, lab1, lab2))
}

delta_e76_f32 <- function(lab1, lab2) {
  .rm_result(.Call(C_delta_e76_f32, lab1, lab2))
}

delta_e2000 <- function(lab1, lab2) {
  .rm_result(.Call(C_delta_e2000, lab1, lab2))
}

delta_e2000_f32 <- function(lab1, lab2) {
  .rm_result(.Call(C_delta_e2000_f32, lab1, lab2))
}

rough_reflection <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_reflection_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

debye_waller_reflection <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_debye_waller_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

debye_waller_reflection_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_debye_waller_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_transmission <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_transmission, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_transmission_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_interface_reflectance <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_interface_reflectance_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  .rm_result(.Call(C_rough_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

film_phase_thickness <- function(ambient, film, wavelength, angle) {
  .rm_result(.Call(C_film_phase_thickness, ambient, film, wavelength, angle))
}

film_phase_thickness_f32 <- function(ambient, film, wavelength, angle) {
  .rm_result(.Call(C_film_phase_thickness_f32, ambient, film, wavelength, angle))
}

film_extremum_wavelength <- function(ambient, film_index, thickness, angle, order) {
  .rm_result(.Call(C_film_extremum_wavelength, ambient, film_index, thickness, angle, order))
}

film_extremum_wavelength_f32 <- function(ambient, film_index, thickness, angle, order) {
  .rm_result(.Call(C_film_extremum_wavelength_f32, ambient, film_index, thickness, angle, order))
}

film_thickness_from_fringes <- function(ambient, film_index, angle, wavelength_1, wavelength_2) {
  .rm_result(.Call(C_film_thickness_from_fringes, ambient, film_index, angle, wavelength_1, wavelength_2))
}

film_thickness_from_fringes_f32 <- function(ambient, film_index, angle, wavelength_1, wavelength_2) {
  .rm_result(.Call(C_film_thickness_from_fringes_f32, ambient, film_index, angle, wavelength_1, wavelength_2))
}
