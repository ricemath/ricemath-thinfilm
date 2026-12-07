//! The functions of the core module `angles`, in the f64 and f32 forms.

use pyo3::prelude::*;

export!(brewster_angle, brewster_angle_f32, angles::brewster_angle, (incident: T, transmitted: T));
export!(critical_angle, critical_angle_f32, angles::critical_angle, (incident: T, transmitted: T));
export!(refraction_angle, refraction_angle_f32, angles::refraction_angle, (incident: T, transmitted: T, angle: T));
export!(tir_phase_shifts, tir_phase_shifts_f32, angles::tir_phase_shifts, (incident: T, transmitted: T, angle: T));
export!(tir_phase_difference, tir_phase_difference_f32, angles::tir_phase_difference, (incident: T, transmitted: T, angle: T));
export!(penetration_depth, penetration_depth_f32, angles::penetration_depth, (incident: T, transmitted: T, angle: T, wavelength: T));
@EXTRA@

/// Add the functions of `angles` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; brewster_angle, brewster_angle_f32, critical_angle, critical_angle_f32, refraction_angle, refraction_angle_f32, tir_phase_shifts, tir_phase_shifts_f32, tir_phase_difference, tir_phase_difference_f32, penetration_depth, penetration_depth_f32);
    Ok(())
}
