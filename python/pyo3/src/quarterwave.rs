//! The functions of the core module `quarterwave`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(quarter_wave_thickness, quarter_wave_thickness_f32, quarterwave::quarter_wave_thickness, (index: T, wavelength: T, tangential_index: T));
export!(bragg_reflectance, bragg_reflectance_f32, quarterwave::bragg_reflectance, (high: T, low: T, pairs: u32, ambient: T, substrate: T));
export!(bragg_bandwidth, bragg_bandwidth_f32, quarterwave::bragg_bandwidth, (high: T, low: T));
export!(ideal_ar_index, ideal_ar_index_f32, quarterwave::ideal_ar_index, (ambient: T, substrate: T));
export!(quarter_wave_ar_reflectance, quarter_wave_ar_reflectance_f32, quarterwave::quarter_wave_ar_reflectance, (ambient: T, film: T, substrate: T));
export!(v_coat_thicknesses, v_coat_thicknesses_f32, quarterwave::v_coat_thicknesses, (ambient: T, outer: T, inner: T, substrate: T, wavelength: T));
@EXTRA@

/// Add the functions of `quarterwave` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; quarter_wave_thickness, quarter_wave_thickness_f32, bragg_reflectance, bragg_reflectance_f32, bragg_bandwidth, bragg_bandwidth_f32, ideal_ar_index, ideal_ar_index_f32, quarter_wave_ar_reflectance, quarter_wave_ar_reflectance_f32, v_coat_thicknesses, v_coat_thicknesses_f32);
    Ok(())
}
