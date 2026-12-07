//! The functions of the core module `color`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(chromaticity, chromaticity_f32, color::chromaticity, (xyz: In3));
export!(cielab, cielab_f32, color::cielab, (xyz: In3, white: In3));
export!(xyz_from_cielab, xyz_from_cielab_f32, color::xyz_from_cielab, (lab: In3, white: In3));
export!(cielch, cielch_f32, color::cielch, (lab: In3));
export!(delta_e76, delta_e76_f32, color::delta_e76, (lab1: In3, lab2: In3));
export!(delta_e2000, delta_e2000_f32, color::delta_e2000, (lab1: In3, lab2: In3));
@EXTRA@

/// Add the functions of `color` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; chromaticity, chromaticity_f32, cielab, cielab_f32, xyz_from_cielab, xyz_from_cielab_f32, cielch, cielch_f32, delta_e76, delta_e76_f32, delta_e2000, delta_e2000_f32, tristimulus, tristimulus_f32);
    Ok(())
}
