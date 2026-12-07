//! The functions of the core module `film`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(film_reflection, film_reflection_f32, film::film_reflection, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T));
export!(film_transmission, film_transmission_f32, film::film_transmission, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T));
export!(film_reflectance, film_reflectance_f32, film::film_reflectance, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T));
export!(film_transmittance, film_transmittance_f32, film::film_transmittance, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T));
export!(film_phase_thickness, film_phase_thickness_f32, film::film_phase_thickness, (ambient: T, film: Layer, wavelength: T, angle: T));
export!(film_extremum_wavelength, film_extremum_wavelength_f32, film::film_extremum_wavelength, (ambient: T, film_index: T, thickness: T, angle: T, order: T));
export!(film_thickness_from_fringes, film_thickness_from_fringes_f32, film::film_thickness_from_fringes, (ambient: T, film_index: T, angle: T, wavelength_1: T, wavelength_2: T));
@EXTRA@

/// Add the functions of `film` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; film_reflection, film_reflection_f32, film_transmission, film_transmission_f32, film_reflectance, film_reflectance_f32, film_transmittance, film_transmittance_f32, film_phase_thickness, film_phase_thickness_f32, film_extremum_wavelength, film_extremum_wavelength_f32, film_thickness_from_fringes, film_thickness_from_fringes_f32);
    Ok(())
}
