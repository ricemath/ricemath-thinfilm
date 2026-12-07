//! The functions of the core module `color`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(chromaticity, chromaticity_f32, color::chromaticity, (xyz: In3));
export!(cielab, cielab_f32, color::cielab, (xyz: In3, white: In3));
export!(xyz_from_cielab, xyz_from_cielab_f32, color::xyz_from_cielab, (lab: In3, white: In3));
export!(cielch, cielch_f32, color::cielch, (lab: In3));
export!(delta_e76, delta_e76_f32, color::delta_e76, (lab1: In3, lab2: In3));
export!(delta_e2000, delta_e2000_f32, color::delta_e2000, (lab1: In3, lab2: In3));

/// Inputs of `tristimulus` in the order of the C call.
const TRISTIMULUS: &[&str] = &[
    "spectrum",
    "x_weights",
    "y_weights",
    "z_weights",
    "len",
    "out",
];

macro_rules! tristimulus {
    ($name:ident, $t:ty) => {
        #[doc = concat!("The core function `color::tristimulus` in ", stringify!($t), "; arrays come through the buffer protocol.")]
        #[pyfunction]
        #[pyo3(signature = (spectrum, x_weights, y_weights, z_weights))]
        fn $name(
            py: Python<'_>,
            spectrum: Bound<'_, PyAny>,
            x_weights: Bound<'_, PyAny>,
            y_weights: Bound<'_, PyAny>,
            z_weights: Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let spectrum = crate::args::array::<$t>(&spectrum)?;
            let x = crate::args::array::<$t>(&x_weights)?;
            let y = crate::args::array::<$t>(&y_weights)?;
            let z = crate::args::array::<$t>(&z_weights)?;
            let value = py
                .detach(|| ricemath_thinfilm::color::tristimulus(&spectrum, &x, &y, &z))
                .map_err(|e| crate::core_error(py, &e, TRISTIMULUS))?;
            crate::args::output(py, "tristimulus", value)
        }
    };
}
tristimulus!(tristimulus, f64);
tristimulus!(tristimulus_f32, f32);

/// Add the functions of `color` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; chromaticity, chromaticity_f32, cielab, cielab_f32, xyz_from_cielab, xyz_from_cielab_f32, cielch, cielch_f32, delta_e76, delta_e76_f32, delta_e2000, delta_e2000_f32, tristimulus, tristimulus_f32);
    Ok(())
}
