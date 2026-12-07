//! The functions of the core module `ellipsometry`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(pseudo_dielectric, pseudo_dielectric_f32, ellipsometry::pseudo_dielectric, (r_p: Complex, r_s: Complex, ambient: T, angle: T));
export!(ellipsometric_angles, ellipsometric_angles_f32, ellipsometry::ellipsometric_angles, (r_p: Complex, r_s: Complex));
export!(rho_from_angles, rho_from_angles_f32, ellipsometry::rho_from_angles, (psi: T, delta: T));
export!(ellipsometric_nsc, ellipsometric_nsc_f32, ellipsometry::ellipsometric_nsc, (psi: T, delta: T));
export!(pseudo_dielectric_from_angles, pseudo_dielectric_from_angles_f32, ellipsometry::pseudo_dielectric_from_angles, (psi: T, delta: T, ambient: T, angle: T));
@EXTRA@

/// Add the functions of `ellipsometry` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; pseudo_dielectric, pseudo_dielectric_f32, ellipsometric_angles, ellipsometric_angles_f32, rho_from_angles, rho_from_angles_f32, ellipsometric_nsc, ellipsometric_nsc_f32, pseudo_dielectric_from_angles, pseudo_dielectric_from_angles_f32, stack_ellipsometric_angles, stack_ellipsometric_angles_f32);
    Ok(())
}
