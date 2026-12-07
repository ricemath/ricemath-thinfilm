//! The functions of the core module `ellipsometry`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(pseudo_dielectric, pseudo_dielectric_f32, ellipsometry::pseudo_dielectric, (r_p: Complex, r_s: Complex, ambient: T, angle: T));
export!(ellipsometric_angles, ellipsometric_angles_f32, ellipsometry::ellipsometric_angles, (r_p: Complex, r_s: Complex));
export!(rho_from_angles, rho_from_angles_f32, ellipsometry::rho_from_angles, (psi: T, delta: T));
export!(ellipsometric_nsc, ellipsometric_nsc_f32, ellipsometry::ellipsometric_nsc, (psi: T, delta: T));
export!(pseudo_dielectric_from_angles, pseudo_dielectric_from_angles_f32, ellipsometry::pseudo_dielectric_from_angles, (psi: T, delta: T, ambient: T, angle: T));

/// Inputs of `stack_ellipsometric_angles` in the order of the C call.
const STACK_ANGLES: &[&str] = &[
    "ambient",
    "layers",
    "layers_len",
    "substrate",
    "wavelength",
    "angle",
    "out",
];

macro_rules! stack_angles {
    ($name:ident, $t:ty) => {
        #[doc = concat!("The core function `ellipsometry::stack_ellipsometric_angles` in ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = (ambient, layers, substrate, wavelength, angle))]
        fn $name(
            py: Python<'_>,
            ambient: $t,
            layers: Bound<'_, PyAny>,
            substrate: Bound<'_, PyAny>,
            wavelength: $t,
            angle: $t,
        ) -> PyResult<Py<PyAny>> {
            let layers = crate::args::layers::<$t>(&layers)?;
            let substrate = crate::args::complex::<$t>(&substrate)?;
            crate::args::limit(py, layers.len())?;
            let value = py
                .detach(|| {
                    ricemath_thinfilm::ellipsometry::stack_ellipsometric_angles(
                        ambient, &layers, substrate, wavelength, angle,
                    )
                })
                .map_err(|e| crate::core_error(py, &e, STACK_ANGLES))?;
            crate::args::output(py, "stack_ellipsometric_angles", value)
        }
    };
}
stack_angles!(stack_ellipsometric_angles, f64);
stack_angles!(stack_ellipsometric_angles_f32, f32);


/// Add the functions of `ellipsometry` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; pseudo_dielectric, pseudo_dielectric_f32, ellipsometric_angles, ellipsometric_angles_f32, rho_from_angles, rho_from_angles_f32, ellipsometric_nsc, ellipsometric_nsc_f32, pseudo_dielectric_from_angles, pseudo_dielectric_from_angles_f32, stack_ellipsometric_angles, stack_ellipsometric_angles_f32);
    Ok(())
}
