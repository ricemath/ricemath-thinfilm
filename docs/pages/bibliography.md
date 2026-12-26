# Sources of the functions

Made by `tools/bibliography.py --write`. Do not edit by hand.

147 functions have an entry; 126 are complete; 21 are in the list of functions with a missing source or method (`docs/missing-citations.txt`).

## azzambashara

Azzam, R. M. A.; Bashara, N. M., (missing), Ellipsometry and Polarized Light

Publication data checked: no.

- `ellipsometric_angles`: see-also; locator missing; not read; the entry names the work only.
- `pseudo_dielectric`: formula; locator missing; not read; the entry names the work only.
- `pseudo_dielectric_from_angles`: formula; locator missing; not read; the entry names the work only.
- `rho_from_angles`: see-also; locator missing; not read; the entry names the work only.

## bornwolf

Born, M.; Wolf, E., (missing), Principles of Optics

Publication data checked: no.

- `brewster_angle`: see-also; locator missing; not read; the entry names the work only.
- `critical_angle`: see-also; locator missing; not read; the entry names the work only.
- `debye_waller_reflection`: formula; locator missing; not read; the entry names the work only.
- `film_extremum_wavelength`: see-also; locator missing; not read; the entry names the work only.
- `film_phase_thickness`: see-also; locator missing; not read; the entry names the work only.
- `film_reflectance`: formula; locator missing; not read; the entry names the work only.
- `film_reflection`: formula; locator missing; not read; the entry names the work only.
- `film_thickness_from_fringes`: see-also; locator missing; not read; the entry names the work only.
- `film_transmission`: formula; locator missing; not read; the entry names the work only.
- `film_transmittance`: formula; locator missing; not read; the entry names the work only.
- `fresnel_reflection`: formula; locator missing; not read; the entry names the work only.
- `fresnel_transmission`: formula; locator missing; not read; the entry names the work only.
- `interface_reflectance`: formula; locator missing; not read; the entry names the work only.
- `interface_transmittance`: formula; locator missing; not read; the entry names the work only.
- `internal_transmittance`: see-also; locator missing; not read; the entry names the work only.
- `normal_index`: see-also; locator missing; not read; the entry names the work only.
- `penetration_depth`: see-also; locator missing; not read; the entry names the work only.
- `refraction_angle`: see-also; locator missing; not read; the entry names the work only.
- `rough_interface_reflectance`: formula; locator missing; not read; the entry names the work only.
- `rough_reflection`: formula; locator missing; not read; the entry names the work only.
- `rough_transmission`: formula; locator missing; not read; the entry names the work only.
- `stack_reflectance`: formula; locator missing; not read; the entry names the work only.
- `stack_reflection`: formula; locator missing; not read; the entry names the work only.
- `stack_transmission`: formula; locator missing; not read; the entry names the work only.
- `stack_transmittance`: formula; locator missing; not read; the entry names the work only.
- `tir_phase_shifts`: see-also; locator missing; not read; the entry names the work only.

## nevot1980

Névot, L.; Croce, P., (1980), Caractérisation des surfaces par réflexion rasante de rayons X. Application à l'étude du polissage de quelques verres silicates, container Revue de Physique Appliquée, volume 15, issue 3, pages 761-779, doi:10.1051/rphysap:01980001503076100

Publication data checked: Crossref register, 2026-12-25 (publication data only).

- `rough_interface_reflectance`: see-also; locator missing; not read; the entry names the work only.
- `rough_reflection`: see-also; locator missing; not read; the entry names the work only.

## ohno2000

Ohno, Y., (2000), CIE Fundamentals for Color Measurements, publisher National Institute of Standards and Technology (NIST)

Publication data checked: owner reading, 2026-12-25 (Eqs. 1 to 4 and 6 as given in the owner's task text).

- `chromaticity`: formula; locator Eqs. 1 to 4 and 6; read by the author of the specification.
- `delta_e76`: formula; locator Eqs. 1 to 4 and 6; read by the author of the specification.
- `tristimulus`: formula; locator Eqs. 1 to 4 and 6; read by the author of the specification.

## sharma2005

Sharma, G.; Wu, W.; Dalal, E. N., (2004), The CIEDE2000 color-difference formula: Implementation notes, supplementary test data, and mathematical observations, container Color Research & Application, volume 30, issue 1, pages 21-30, doi:10.1002/col.20070

Publication data checked: Crossref register, 2026-12-25 (publication data only).

- `delta_e2000`: formula; locator missing; not read; the entry names the work only.

## sharmatrussell1997

Sharma, G.; Trussell, H. J., (1997), Digital Color Imaging, container IEEE Transactions on Image Processing, volume 6, issue 7

Publication data checked: owner reading, 2026-12-25 (Eqs. 11, 14, 19 and 20 as given in the owner's task text).

- `cielab`: formula; locator Eqs. 11, 14, 19 and 20; read by the author of the specification.
- `cielch`: formula; locator Eqs. 11, 14, 19 and 20; read by the author of the specification.
- `xyz_from_cielab`: formula; locator Eqs. 11, 14, 19 and 20; read by the author of the specification.

## w3ccss4

W3C, (missing), CSS Color Module Level 4

Publication data checked: owner reading, 2026-12-25 (D65 white and the exact fractions 216/24389 and 24389/27).

- `cielab`: constants; locator exact fractions 216/24389 and 24389/27; read by the author of the specification.
- `xyz_from_cielab`: constants; locator exact fractions 216/24389 and 24389/27; read by the author of the specification.

## Functions with a method but no cited work

- `Complex::abs` (definition): see `docs/methods/complex.md#complexabs`.
- `Complex::cis` (derived): see `docs/methods/complex.md#complexcis`.
- `Complex::conj` (definition): see `docs/methods/complex.md#complexconj`.
- `Complex::is_finite` (definition): see `docs/methods/complex.md#complexis_finite`.
- `Complex::new` (definition): see `docs/methods/complex.md#complexnew`.
- `Complex::new_u` (definition): see `docs/methods/uncertain.md#complexnew_u`.
- `Complex::norm_sqr` (definition): see `docs/methods/complex.md#complexnorm_sqr`.
- `Complex::real` (definition): see `docs/methods/complex.md#complexreal`.
- `Complex::scale` (definition): see `docs/methods/complex.md#complexscale`.
- `Complex::sqrt` (derived): see `docs/methods/complex.md#complexsqrt`.
- `Layer::new` (definition): see `docs/methods/types.md#layernew`.
- `Layer::new_u` (definition): see `docs/methods/uncertain.md#layernew_u`.
- `Measured::exact` (definition): see `docs/methods/uncertain.md#measuredexact`.
- `Measured::new` (definition): see `docs/methods/uncertain.md#measurednew`.
- `Measured::std_dev` (definition): see `docs/methods/uncertain.md#measuredstd_dev`.
- `Measured::value` (definition): see `docs/methods/uncertain.md#measuredvalue`.
- `batch_kernel` (definition): see `docs/methods/batch_kernel.md#batch_kernel`.
- `bragg_bandwidth` (derived): see `docs/methods/quarterwave.md#bragg_bandwidth`.
- `bragg_bandwidth_propagate` (derived): see `docs/methods/uncertain.md#bragg_bandwidth_propagate`.
- `bragg_reflectance` (derived): see `docs/methods/quarterwave.md#bragg_reflectance`.
- `bragg_reflectance_propagate` (derived): see `docs/methods/uncertain.md#bragg_reflectance_propagate`.
- `brewster_angle_propagate` (derived): see `docs/methods/uncertain.md#brewster_angle_propagate`.
- `brewster_angle_u` (definition): see `docs/methods/uncertain.md#brewster_angle_u`.
- `cascade_reflectance` (derived): see `docs/methods/incoherent.md#cascade_reflectance`.
- `cascade_reflectance_propagate` (derived): see `docs/methods/uncertain.md#cascade_reflectance_propagate`.
- `cascade_transmittance` (derived): see `docs/methods/incoherent.md#cascade_transmittance`.
- `cascade_transmittance_propagate` (derived): see `docs/methods/uncertain.md#cascade_transmittance_propagate`.
- `critical_angle_propagate` (derived): see `docs/methods/uncertain.md#critical_angle_propagate`.
- `critical_angle_u` (definition): see `docs/methods/uncertain.md#critical_angle_u`.
- `debye_waller_reflection_propagate` (derived): see `docs/methods/uncertain.md#debye_waller_reflection_propagate`.
- `debye_waller_reflection_u` (definition): see `docs/methods/uncertain.md#debye_waller_reflection_u`.
- `ellipsometric_angles_propagate` (derived): see `docs/methods/uncertain.md#ellipsometric_angles_propagate`.
- `ellipsometric_nsc` (definition): see `docs/methods/ellipsometry.md#ellipsometric_nsc`.
- `ellipsometric_nsc_propagate` (derived): see `docs/methods/uncertain.md#ellipsometric_nsc_propagate`.
- `film_extremum_wavelength_propagate` (derived): see `docs/methods/uncertain.md#film_extremum_wavelength_propagate`.
- `film_phase_thickness_propagate` (derived): see `docs/methods/uncertain.md#film_phase_thickness_propagate`.
- `film_thickness_from_fringes_propagate` (derived): see `docs/methods/uncertain.md#film_thickness_from_fringes_propagate`.
- `force_scalar_kernel` (definition): see `docs/methods/batch_kernel.md#force_scalar_kernel`.
- `fresnel_reflection_propagate` (derived): see `docs/methods/uncertain.md#fresnel_reflection_propagate`.
- `fresnel_reflection_u` (definition): see `docs/methods/uncertain.md#fresnel_reflection_u`.
- `fresnel_transmission_propagate` (derived): see `docs/methods/uncertain.md#fresnel_transmission_propagate`.
- `fresnel_transmission_u` (definition): see `docs/methods/uncertain.md#fresnel_transmission_u`.
- `ideal_ar_index` (derived): see `docs/methods/quarterwave.md#ideal_ar_index`.
- `ideal_ar_index_propagate` (derived): see `docs/methods/uncertain.md#ideal_ar_index_propagate`.
- `incoherent_stack_absorptance` (derived): see `docs/methods/incoherent.md#incoherent_stack_absorptance`.
- `incoherent_stack_reflectance` (derived): see `docs/methods/incoherent.md#incoherent_stack_reflectance`.
- `incoherent_stack_transmittance` (derived): see `docs/methods/incoherent.md#incoherent_stack_transmittance`.
- `interface_reflectance_propagate` (derived): see `docs/methods/uncertain.md#interface_reflectance_propagate`.
- `interface_reflectance_u` (definition): see `docs/methods/uncertain.md#interface_reflectance_u`.
- `interface_transmittance_propagate` (derived): see `docs/methods/uncertain.md#interface_transmittance_propagate`.
- `interface_transmittance_u` (definition): see `docs/methods/uncertain.md#interface_transmittance_u`.
- `internal_transmittance_propagate` (derived): see `docs/methods/uncertain.md#internal_transmittance_propagate`.
- `normal_index_propagate` (derived): see `docs/methods/uncertain.md#normal_index_propagate`.
- `normal_index_u` (definition): see `docs/methods/uncertain.md#normal_index_u`.
- `penetration_depth_propagate` (derived): see `docs/methods/uncertain.md#penetration_depth_propagate`.
- `penetration_depth_u` (definition): see `docs/methods/uncertain.md#penetration_depth_u`.
- `pseudo_dielectric_from_angles_propagate` (derived): see `docs/methods/uncertain.md#pseudo_dielectric_from_angles_propagate`.
- `pseudo_dielectric_propagate` (derived): see `docs/methods/uncertain.md#pseudo_dielectric_propagate`.
- `quarter_wave_ar_reflectance` (derived): see `docs/methods/quarterwave.md#quarter_wave_ar_reflectance`.
- `quarter_wave_ar_reflectance_propagate` (derived): see `docs/methods/uncertain.md#quarter_wave_ar_reflectance_propagate`.
- `quarter_wave_thickness` (derived): see `docs/methods/quarterwave.md#quarter_wave_thickness`.
- `quarter_wave_thickness_propagate` (derived): see `docs/methods/uncertain.md#quarter_wave_thickness_propagate`.
- `refraction_angle_propagate` (derived): see `docs/methods/uncertain.md#refraction_angle_propagate`.
- `refraction_angle_u` (definition): see `docs/methods/uncertain.md#refraction_angle_u`.
- `rho_from_angles_propagate` (derived): see `docs/methods/uncertain.md#rho_from_angles_propagate`.
- `rough_interface_reflectance_propagate` (derived): see `docs/methods/uncertain.md#rough_interface_reflectance_propagate`.
- `rough_reflection_propagate` (derived): see `docs/methods/uncertain.md#rough_reflection_propagate`.
- `rough_reflection_u` (definition): see `docs/methods/uncertain.md#rough_reflection_u`.
- `rough_transmission_propagate` (derived): see `docs/methods/uncertain.md#rough_transmission_propagate`.
- `slab_reflectance` (derived): see `docs/methods/incoherent.md#slab_reflectance`.
- `slab_reflectance_propagate` (derived): see `docs/methods/uncertain.md#slab_reflectance_propagate`.
- `slab_transmittance` (derived): see `docs/methods/incoherent.md#slab_transmittance`.
- `slab_transmittance_propagate` (derived): see `docs/methods/uncertain.md#slab_transmittance_propagate`.
- `stack_absorptance` (definition): see `docs/methods/stack.md#stack_absorptance`.
- `stack_absorption_density` (algorithm): see `docs/methods/stack.md#stack_absorption_density`.
- `stack_ellipsometric_angles` (definition): see `docs/methods/ellipsometry.md#stack_ellipsometric_angles`.
- `stack_flux_at` (definition): see `docs/methods/stack.md#stack_flux_at`.
- `stack_layer_absorptance` (definition): see `docs/methods/stack.md#stack_layer_absorptance`.
- `stack_layer_absorptances` (definition): see `docs/methods/stack.md#stack_layer_absorptances`.
- `tir_phase_difference` (derived): see `docs/methods/angles.md#tir_phase_difference`.
- `tir_phase_difference_propagate` (derived): see `docs/methods/uncertain.md#tir_phase_difference_propagate`.
- `tir_phase_difference_u` (definition): see `docs/methods/uncertain.md#tir_phase_difference_u`.
- `tir_phase_shifts_propagate` (derived): see `docs/methods/uncertain.md#tir_phase_shifts_propagate`.
- `tir_phase_shifts_u` (definition): see `docs/methods/uncertain.md#tir_phase_shifts_u`.
- `v_coat_thicknesses` (algorithm): see `docs/methods/quarterwave.md#v_coat_thicknesses`.
- `v_coat_thicknesses_propagate` (derived): see `docs/methods/uncertain.md#v_coat_thicknesses_propagate`.
- `v_coat_thicknesses_u` (definition): see `docs/methods/uncertain.md#v_coat_thicknesses_u`.
