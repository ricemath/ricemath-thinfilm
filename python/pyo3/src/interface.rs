//! The functions of the core module `interface`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(normal_index, normal_index_f32, interface::normal_index, (index: Complex, tangential_index: T));
export!(fresnel_reflection, fresnel_reflection_f32, interface::fresnel_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T));
export!(fresnel_transmission, fresnel_transmission_f32, interface::fresnel_transmission, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T));
export!(interface_reflectance, interface_reflectance_f32, interface::interface_reflectance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T));
export!(interface_transmittance, interface_transmittance_f32, interface::interface_transmittance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T));
export!(rough_reflection, rough_reflection_f32, interface::rough_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T));
export!(debye_waller_reflection, debye_waller_reflection_f32, interface::debye_waller_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T));
export!(rough_transmission, rough_transmission_f32, interface::rough_transmission, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T));
export!(rough_interface_reflectance, rough_interface_reflectance_f32, interface::rough_interface_reflectance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T));
@EXTRA@

/// Add the functions of `interface` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; normal_index, normal_index_f32, fresnel_reflection, fresnel_reflection_f32, fresnel_transmission, fresnel_transmission_f32, interface_reflectance, interface_reflectance_f32, interface_transmittance, interface_transmittance_f32, rough_reflection, rough_reflection_f32, debye_waller_reflection, debye_waller_reflection_f32, rough_transmission, rough_transmission_f32, rough_interface_reflectance, rough_interface_reflectance_f32);
    Ok(())
}
