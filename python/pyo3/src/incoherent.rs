//! The functions of the core module `incoherent`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(internal_transmittance, internal_transmittance_f32, incoherent::internal_transmittance, (layer: Layer, tangential_index: T, wavelength: T));
export!(cascade_reflectance, cascade_reflectance_f32, incoherent::cascade_reflectance, (front_reflectance: T, front_transmittance: T, front_reflectance_back: T, front_transmittance_back: T, back_reflectance: T, internal: T));
export!(cascade_transmittance, cascade_transmittance_f32, incoherent::cascade_transmittance, (front_transmittance: T, front_reflectance_back: T, back_reflectance: T, back_transmittance: T, internal: T));
export!(slab_reflectance, slab_reflectance_f32, incoherent::slab_reflectance, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T));
export!(slab_transmittance, slab_transmittance_f32, incoherent::slab_transmittance, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T));
@EXTRA@

/// Add the functions of `incoherent` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; internal_transmittance, internal_transmittance_f32, cascade_reflectance, cascade_reflectance_f32, cascade_transmittance, cascade_transmittance_f32, slab_reflectance, slab_reflectance_f32, slab_transmittance, slab_transmittance_f32, incoherent_stack_reflectance, incoherent_stack_reflectance_f32, incoherent_stack_transmittance, incoherent_stack_transmittance_f32, incoherent_stack_absorptance, incoherent_stack_absorptance_f32);
    Ok(())
}
