/* Uncertainty propagation exports. Hand-maintained; includes the unchanged plain header. */
#ifndef RICEMATH_THINFILM_UNCERTAIN_H
#define RICEMATH_THINFILM_UNCERTAIN_H
#include "ricemath_thinfilm.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Calling convention of every *_propagate function (and *_propagate_f32 for float):
 *   [lead,] value[n_in], std_dev[n_in], correlation (NULL or n_in*n_in row-major),
 *   out_value[n_out], out_std_dev[n_out], out_note[n_out] (int32_t),
 *   gradient (NULL or n_out*n_in row-major, outputs by inputs), detail.
 * Inputs are the real components in plain signature order: a complex value is re then im,
 * a layer is index.re, index.im, thickness. The lead parameter is the polarization code,
 * the exact pair count or the exact order. Exact inputs have std_dev 0; their derivatives
 * are still written. Standard deviations and the optional correlation are validated and
 * every result computed before the first output write: an error leaves all outputs unchanged.
 * Status: 0 success (also with notes), else kind + 256 * (position + 1). New kinds:
 * 6 bad_std_dev (position = offending std_dev entry), 7 bad_correlation, 8 unavailable
 * (no output remains). Existing kinds 1 to 5 are unchanged.
 * Note per output: 0 none; otherwise kind + 256 * (input position + 1) with kind 1 near_limit
 * and kind 2 unavailable. An unavailable output has NaN value, std_dev and gradient row,
 * while the call returns 0 when another output remains. */
#define RM_THINFILM_BAD_STD_DEV 6
#define RM_THINFILM_BAD_CORRELATION 7
#define RM_THINFILM_UNAVAILABLE 8
#define RM_THINFILM_NOTE_NEAR_LIMIT 1
#define RM_THINFILM_NOTE_UNAVAILABLE 2
/* Static text for a note code (low byte is the kind). Never freed. */
const char *rm_thinfilm_uncertain_note_text(int32_t note);

/* Measured layouts (frozen). Each type group has its own guard. */
#ifndef RM_THINFILM_MEASURED_F64_DEFINED
#define RM_THINFILM_MEASURED_F64_DEFINED
typedef struct rm_thinfilm_measured { double value; double std_dev; } rm_thinfilm_measured;
typedef struct rm_thinfilm_measured_complex { rm_thinfilm_measured re; rm_thinfilm_measured im; } rm_thinfilm_measured_complex;
typedef struct rm_thinfilm_measured_layer { rm_thinfilm_measured_complex index; rm_thinfilm_measured thickness; } rm_thinfilm_measured_layer;
#endif
#ifndef RM_THINFILM_MEASURED_F32_DEFINED
#define RM_THINFILM_MEASURED_F32_DEFINED
typedef struct rm_thinfilm_measured_f32 { float value; float std_dev; } rm_thinfilm_measured_f32;
typedef struct rm_thinfilm_measured_complex_f32 { rm_thinfilm_measured_f32 re; rm_thinfilm_measured_f32 im; } rm_thinfilm_measured_complex_f32;
typedef struct rm_thinfilm_measured_layer_f32 { rm_thinfilm_measured_complex_f32 index; rm_thinfilm_measured_f32 thickness; } rm_thinfilm_measured_layer_f32;
#endif
/* Brewster angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
int32_t rm_thinfilm_brewster_angle_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_brewster_angle_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Critical angle with uncertainty; inputs incident, transmitted. n_in=2, n_out=1. */
int32_t rm_thinfilm_critical_angle_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_critical_angle_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Refraction angle with uncertainty; inputs incident, transmitted, angle. n_in=3, n_out=1. */
int32_t rm_thinfilm_refraction_angle_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_refraction_angle_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Normal index [re, im]; inputs index.re, index.im, tangential_index. n_in=3, n_out=2. */
int32_t rm_thinfilm_normal_index_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_normal_index_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Fresnel reflection [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
int32_t rm_thinfilm_fresnel_reflection_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_reflection_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Fresnel transmission [re, im]; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=2. */
int32_t rm_thinfilm_fresnel_transmission_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_transmission_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Interface reflectance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
int32_t rm_thinfilm_interface_reflectance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_reflectance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Interface transmittance; inputs incident (2), transmitted (2), tangential_index. n_in=5, n_out=1. */
int32_t rm_thinfilm_interface_transmittance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_transmittance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film reflection [re, im]; inputs ambient, film.index (2), film.thickness, substrate (2), wavelength, angle. n_in=8, n_out=2. */
int32_t rm_thinfilm_film_reflection_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflection_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film transmission [re, im]; inputs as film reflection. n_in=8, n_out=2. */
int32_t rm_thinfilm_film_transmission_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmission_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film reflectance; inputs as film reflection. n_in=8, n_out=1. */
int32_t rm_thinfilm_film_reflectance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflectance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film transmittance; inputs as film reflection. n_in=8, n_out=1. */
int32_t rm_thinfilm_film_transmittance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmittance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Internal transmittance; inputs layer.index (2), layer.thickness, tangential_index, wavelength. n_in=5, n_out=1. */
int32_t rm_thinfilm_internal_transmittance_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_internal_transmittance_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Cascade reflectance; six scalar inputs in plain order. n_in=6, n_out=1. */
int32_t rm_thinfilm_cascade_reflectance_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_reflectance_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Cascade transmittance; five scalar inputs in plain order. n_in=5, n_out=1. */
int32_t rm_thinfilm_cascade_transmittance_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_transmittance_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Slab reflectance; inputs ambient, slab.index (2), slab.thickness, exit, wavelength, angle. n_in=7, n_out=1. */
int32_t rm_thinfilm_slab_reflectance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_reflectance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Slab transmittance; inputs as slab reflectance. n_in=7, n_out=1. */
int32_t rm_thinfilm_slab_transmittance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_transmittance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Pseudo dielectric function [re, im]; inputs r_p (2), r_s (2), ambient, angle. n_in=6, n_out=2. */
int32_t rm_thinfilm_pseudo_dielectric_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Quarter-wave thickness; inputs index, wavelength, tangential_index. n_in=3, n_out=1. */
int32_t rm_thinfilm_quarter_wave_thickness_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_thickness_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Bragg reflectance; exact pairs, then inputs high, low, ambient, substrate. n_in=4, n_out=1. */
int32_t rm_thinfilm_bragg_reflectance_propagate(uint32_t pairs, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_reflectance_propagate_f32(uint32_t pairs, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Bragg bandwidth; inputs high, low. n_in=2, n_out=1. */
int32_t rm_thinfilm_bragg_bandwidth_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_bandwidth_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Ellipsometric angles [psi, delta]; inputs r_p (2), r_s (2). Delta is unavailable at the phase wrap. n_in=4, n_out=2. */
int32_t rm_thinfilm_ellipsometric_angles_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_angles_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Rough reflection [re, im]; inputs incident (2), transmitted (2), tangential_index, wavelength, roughness. n_in=7, n_out=2. */
int32_t rm_thinfilm_rough_reflection_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_reflection_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Debye-Waller reflection [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
int32_t rm_thinfilm_debye_waller_reflection_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_debye_waller_reflection_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Rough transmission [re, im]; inputs as rough reflection. n_in=7, n_out=2. */
int32_t rm_thinfilm_rough_transmission_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_transmission_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Rough interface reflectance; inputs as rough reflection. n_in=7, n_out=1. */
int32_t rm_thinfilm_rough_interface_reflectance_propagate(int32_t polarization, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_interface_reflectance_propagate_f32(int32_t polarization, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film phase thickness [re, im]; inputs ambient, film.index (2), film.thickness, wavelength, angle. n_in=6, n_out=2. */
int32_t rm_thinfilm_film_phase_thickness_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_phase_thickness_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film extremum wavelength; exact order, then inputs ambient, film_index, thickness, angle. n_in=4, n_out=1. */
int32_t rm_thinfilm_film_extremum_wavelength_propagate(double order, const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_extremum_wavelength_propagate_f32(float order, const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Film thickness from fringes; inputs ambient, film_index, angle, wavelength_1, wavelength_2. n_in=5, n_out=1. */
int32_t rm_thinfilm_film_thickness_from_fringes_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_thickness_from_fringes_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Ideal anti-reflection index; inputs ambient, substrate. n_in=2, n_out=1. */
int32_t rm_thinfilm_ideal_ar_index_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ideal_ar_index_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Quarter-wave AR reflectance; inputs ambient, film, substrate. n_in=3, n_out=1. */
int32_t rm_thinfilm_quarter_wave_ar_reflectance_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* V-coat thicknesses [outer, inner]; inputs ambient, outer, inner, substrate, wavelength. n_in=5, n_out=2. */
int32_t rm_thinfilm_v_coat_thicknesses_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_v_coat_thicknesses_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Rho from angles [re, im]; inputs psi, delta. n_in=2, n_out=2. */
int32_t rm_thinfilm_rho_from_angles_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rho_from_angles_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Ellipsometric n, s, c; inputs psi, delta. n_in=2, n_out=3. */
int32_t rm_thinfilm_ellipsometric_nsc_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_nsc_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Pseudo dielectric from angles [re, im]; inputs psi, delta, ambient, angle. n_in=4, n_out=2. */
int32_t rm_thinfilm_pseudo_dielectric_from_angles_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* TIR phase shifts [s, p]; inputs incident, transmitted, angle. n_in=3, n_out=2. */
int32_t rm_thinfilm_tir_phase_shifts_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_shifts_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* TIR phase difference; inputs incident, transmitted, angle. n_in=3, n_out=1. */
int32_t rm_thinfilm_tir_phase_difference_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_difference_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);
/* Penetration depth; inputs incident, transmitted, angle, wavelength. n_in=4, n_out=1. */
int32_t rm_thinfilm_penetration_depth_propagate(const double *value, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *gradient, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_penetration_depth_propagate_f32(const float *value, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *gradient, rm_thinfilm_error_detail *detail);

/* Measured calls: rm_thinfilm_<name>_u (double) and rm_thinfilm_<name>_f32_u (float), for every
 * function that has a _propagate export. The parameter order is the plain order. Every real
 * input is one measured value passed by value; a complex input or a layer is a const pointer to
 * the measured complex or layer, as in the plain call. The polarization code, the exact pair
 * count and the exact order of film_extremum_wavelength stay plain (exact) arguments. The
 * output is one measured value, one measured complex, or one measured value per field of the
 * plain out array, in the plain order. After the output comes `note`, an int32_t array with one
 * entry per output field, then the trailing error detail.
 * Layouts (frozen): measured = { value, std_dev }; measured_complex = { re, im } of measured;
 * measured_layer = { index (measured_complex), thickness (measured) }. For double the sizes are
 * 16, 32 and 48 bytes; for float 8, 16 and 24 bytes.
 * Inputs are independent (no correlation). Status 0 is also returned with notes. You must
 * inspect `note` after every status 0: 0 means no note; otherwise kind + 256 * (input position
 * + 1) with kind 1 near_limit or kind 2 unavailable (NaN value and std_dev for that field).
 * Use rm_thinfilm_uncertain_note_text for the static text. A nonzero status writes no output
 * and no note; the codes are those of the propagate calls, and null required pointers
 * (including note) give kind 3 with the zero-based argument position of the measured call.
 * The nominal value has the bits of the plain call of the same precision. */
int32_t rm_thinfilm_brewster_angle_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_brewster_angle_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_critical_angle_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_critical_angle_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_refraction_angle_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_refraction_angle_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_normal_index_u(const rm_thinfilm_measured_complex *index, rm_thinfilm_measured tangential_index, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_normal_index_f32_u(const rm_thinfilm_measured_complex_f32 *index, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_reflection_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_reflection_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_transmission_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_fresnel_transmission_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_reflectance_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_reflectance_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_transmittance_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_interface_transmittance_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflection_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, const rm_thinfilm_measured_complex *substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflection_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *film, const rm_thinfilm_measured_complex_f32 *substrate, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmission_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, const rm_thinfilm_measured_complex *substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmission_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *film, const rm_thinfilm_measured_complex_f32 *substrate, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflectance_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, const rm_thinfilm_measured_complex *substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_reflectance_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *film, const rm_thinfilm_measured_complex_f32 *substrate, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmittance_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, const rm_thinfilm_measured_complex *substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_transmittance_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *film, const rm_thinfilm_measured_complex_f32 *substrate, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_internal_transmittance_u(const rm_thinfilm_measured_layer *layer, rm_thinfilm_measured tangential_index, rm_thinfilm_measured wavelength, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_internal_transmittance_f32_u(const rm_thinfilm_measured_layer_f32 *layer, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_reflectance_u(rm_thinfilm_measured front_reflectance, rm_thinfilm_measured front_transmittance, rm_thinfilm_measured front_reflectance_back, rm_thinfilm_measured front_transmittance_back, rm_thinfilm_measured back_reflectance, rm_thinfilm_measured internal, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_reflectance_f32_u(rm_thinfilm_measured_f32 front_reflectance, rm_thinfilm_measured_f32 front_transmittance, rm_thinfilm_measured_f32 front_reflectance_back, rm_thinfilm_measured_f32 front_transmittance_back, rm_thinfilm_measured_f32 back_reflectance, rm_thinfilm_measured_f32 internal, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_transmittance_u(rm_thinfilm_measured front_transmittance, rm_thinfilm_measured front_reflectance_back, rm_thinfilm_measured back_reflectance, rm_thinfilm_measured back_transmittance, rm_thinfilm_measured internal, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_cascade_transmittance_f32_u(rm_thinfilm_measured_f32 front_transmittance, rm_thinfilm_measured_f32 front_reflectance_back, rm_thinfilm_measured_f32 back_reflectance, rm_thinfilm_measured_f32 back_transmittance, rm_thinfilm_measured_f32 internal, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_reflectance_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *slab, rm_thinfilm_measured exit, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_reflectance_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *slab, rm_thinfilm_measured_f32 exit, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_transmittance_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *slab, rm_thinfilm_measured exit, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_slab_transmittance_f32_u(int32_t polarization, rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *slab, rm_thinfilm_measured_f32 exit, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_u(const rm_thinfilm_measured_complex *r_p, const rm_thinfilm_measured_complex *r_s, rm_thinfilm_measured ambient, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_f32_u(const rm_thinfilm_measured_complex_f32 *r_p, const rm_thinfilm_measured_complex_f32 *r_s, rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_thickness_u(rm_thinfilm_measured index, rm_thinfilm_measured wavelength, rm_thinfilm_measured tangential_index, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_thickness_f32_u(rm_thinfilm_measured_f32 index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_reflectance_u(rm_thinfilm_measured high, rm_thinfilm_measured low, uint32_t pairs, rm_thinfilm_measured ambient, rm_thinfilm_measured substrate, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_reflectance_f32_u(rm_thinfilm_measured_f32 high, rm_thinfilm_measured_f32 low, uint32_t pairs, rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 substrate, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_bandwidth_u(rm_thinfilm_measured high, rm_thinfilm_measured low, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_bragg_bandwidth_f32_u(rm_thinfilm_measured_f32 high, rm_thinfilm_measured_f32 low, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_angles_u(const rm_thinfilm_measured_complex *r_p, const rm_thinfilm_measured_complex *r_s, rm_thinfilm_measured out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_angles_f32_u(const rm_thinfilm_measured_complex_f32 *r_p, const rm_thinfilm_measured_complex_f32 *r_s, rm_thinfilm_measured_f32 out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_reflection_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured wavelength, rm_thinfilm_measured roughness, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_reflection_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 roughness, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_debye_waller_reflection_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured wavelength, rm_thinfilm_measured roughness, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_debye_waller_reflection_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 roughness, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_transmission_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured wavelength, rm_thinfilm_measured roughness, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_transmission_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 roughness, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_interface_reflectance_u(int32_t polarization, const rm_thinfilm_measured_complex *incident, const rm_thinfilm_measured_complex *transmitted, rm_thinfilm_measured tangential_index, rm_thinfilm_measured wavelength, rm_thinfilm_measured roughness, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rough_interface_reflectance_f32_u(int32_t polarization, const rm_thinfilm_measured_complex_f32 *incident, const rm_thinfilm_measured_complex_f32 *transmitted, rm_thinfilm_measured_f32 tangential_index, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 roughness, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_phase_thickness_u(rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_phase_thickness_f32_u(rm_thinfilm_measured_f32 ambient, const rm_thinfilm_measured_layer_f32 *film, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_extremum_wavelength_u(rm_thinfilm_measured ambient, rm_thinfilm_measured film_index, rm_thinfilm_measured thickness, rm_thinfilm_measured angle, double order, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_extremum_wavelength_f32_u(rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 film_index, rm_thinfilm_measured_f32 thickness, rm_thinfilm_measured_f32 angle, float order, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_thickness_from_fringes_u(rm_thinfilm_measured ambient, rm_thinfilm_measured film_index, rm_thinfilm_measured angle, rm_thinfilm_measured wavelength_1, rm_thinfilm_measured wavelength_2, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_film_thickness_from_fringes_f32_u(rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 film_index, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 wavelength_1, rm_thinfilm_measured_f32 wavelength_2, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ideal_ar_index_u(rm_thinfilm_measured ambient, rm_thinfilm_measured substrate, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ideal_ar_index_f32_u(rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 substrate, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_ar_reflectance_u(rm_thinfilm_measured ambient, rm_thinfilm_measured film, rm_thinfilm_measured substrate, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_quarter_wave_ar_reflectance_f32_u(rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 film, rm_thinfilm_measured_f32 substrate, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_v_coat_thicknesses_u(rm_thinfilm_measured ambient, rm_thinfilm_measured outer, rm_thinfilm_measured inner, rm_thinfilm_measured substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_v_coat_thicknesses_f32_u(rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 outer, rm_thinfilm_measured_f32 inner, rm_thinfilm_measured_f32 substrate, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rho_from_angles_u(rm_thinfilm_measured psi, rm_thinfilm_measured delta, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_rho_from_angles_f32_u(rm_thinfilm_measured_f32 psi, rm_thinfilm_measured_f32 delta, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_nsc_u(rm_thinfilm_measured psi, rm_thinfilm_measured delta, rm_thinfilm_measured out[3], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_ellipsometric_nsc_f32_u(rm_thinfilm_measured_f32 psi, rm_thinfilm_measured_f32 delta, rm_thinfilm_measured_f32 out[3], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_from_angles_u(rm_thinfilm_measured psi, rm_thinfilm_measured delta, rm_thinfilm_measured ambient, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_pseudo_dielectric_from_angles_f32_u(rm_thinfilm_measured_f32 psi, rm_thinfilm_measured_f32 delta, rm_thinfilm_measured_f32 ambient, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_complex_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_shifts_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured angle, rm_thinfilm_measured out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_shifts_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 out[2], int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_difference_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured angle, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_tir_phase_difference_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_penetration_depth_u(rm_thinfilm_measured incident, rm_thinfilm_measured transmitted, rm_thinfilm_measured angle, rm_thinfilm_measured wavelength, rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);
int32_t rm_thinfilm_penetration_depth_f32_u(rm_thinfilm_measured_f32 incident, rm_thinfilm_measured_f32 transmitted, rm_thinfilm_measured_f32 angle, rm_thinfilm_measured_f32 wavelength, rm_thinfilm_measured_f32 *out, int32_t *note, rm_thinfilm_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
