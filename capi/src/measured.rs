//! Measured `_u` and `_f32_u` exports: one measured value per real input, one measured
//! output per field, plus one note per output field. Each wrapper flattens the inputs, calls
//! the matching `_propagate` export with independent inputs and no gradient, and writes the
//! outputs and notes only after that call returned 0, so a failure leaves memory unchanged.
use super::uncertain::{
    rm_thinfilm_bragg_bandwidth_propagate, rm_thinfilm_bragg_bandwidth_propagate_f32,
    rm_thinfilm_bragg_reflectance_propagate, rm_thinfilm_bragg_reflectance_propagate_f32,
    rm_thinfilm_brewster_angle_propagate, rm_thinfilm_brewster_angle_propagate_f32,
    rm_thinfilm_cascade_reflectance_propagate, rm_thinfilm_cascade_reflectance_propagate_f32,
    rm_thinfilm_cascade_transmittance_propagate, rm_thinfilm_cascade_transmittance_propagate_f32,
    rm_thinfilm_critical_angle_propagate, rm_thinfilm_critical_angle_propagate_f32,
    rm_thinfilm_debye_waller_reflection_propagate,
    rm_thinfilm_debye_waller_reflection_propagate_f32, rm_thinfilm_ellipsometric_angles_propagate,
    rm_thinfilm_ellipsometric_angles_propagate_f32, rm_thinfilm_ellipsometric_nsc_propagate,
    rm_thinfilm_ellipsometric_nsc_propagate_f32, rm_thinfilm_film_extremum_wavelength_propagate,
    rm_thinfilm_film_extremum_wavelength_propagate_f32, rm_thinfilm_film_phase_thickness_propagate,
    rm_thinfilm_film_phase_thickness_propagate_f32, rm_thinfilm_film_reflectance_propagate,
    rm_thinfilm_film_reflectance_propagate_f32, rm_thinfilm_film_reflection_propagate,
    rm_thinfilm_film_reflection_propagate_f32, rm_thinfilm_film_thickness_from_fringes_propagate,
    rm_thinfilm_film_thickness_from_fringes_propagate_f32, rm_thinfilm_film_transmission_propagate,
    rm_thinfilm_film_transmission_propagate_f32, rm_thinfilm_film_transmittance_propagate,
    rm_thinfilm_film_transmittance_propagate_f32, rm_thinfilm_fresnel_reflection_propagate,
    rm_thinfilm_fresnel_reflection_propagate_f32, rm_thinfilm_fresnel_transmission_propagate,
    rm_thinfilm_fresnel_transmission_propagate_f32, rm_thinfilm_ideal_ar_index_propagate,
    rm_thinfilm_ideal_ar_index_propagate_f32, rm_thinfilm_interface_reflectance_propagate,
    rm_thinfilm_interface_reflectance_propagate_f32, rm_thinfilm_interface_transmittance_propagate,
    rm_thinfilm_interface_transmittance_propagate_f32,
    rm_thinfilm_internal_transmittance_propagate, rm_thinfilm_internal_transmittance_propagate_f32,
    rm_thinfilm_normal_index_propagate, rm_thinfilm_normal_index_propagate_f32,
    rm_thinfilm_penetration_depth_propagate, rm_thinfilm_penetration_depth_propagate_f32,
    rm_thinfilm_pseudo_dielectric_from_angles_propagate,
    rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32,
    rm_thinfilm_pseudo_dielectric_propagate, rm_thinfilm_pseudo_dielectric_propagate_f32,
    rm_thinfilm_quarter_wave_ar_reflectance_propagate,
    rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32,
    rm_thinfilm_quarter_wave_thickness_propagate, rm_thinfilm_quarter_wave_thickness_propagate_f32,
    rm_thinfilm_refraction_angle_propagate, rm_thinfilm_refraction_angle_propagate_f32,
    rm_thinfilm_rho_from_angles_propagate, rm_thinfilm_rho_from_angles_propagate_f32,
    rm_thinfilm_rough_interface_reflectance_propagate,
    rm_thinfilm_rough_interface_reflectance_propagate_f32, rm_thinfilm_rough_reflection_propagate,
    rm_thinfilm_rough_reflection_propagate_f32, rm_thinfilm_rough_transmission_propagate,
    rm_thinfilm_rough_transmission_propagate_f32, rm_thinfilm_slab_reflectance_propagate,
    rm_thinfilm_slab_reflectance_propagate_f32, rm_thinfilm_slab_transmittance_propagate,
    rm_thinfilm_slab_transmittance_propagate_f32, rm_thinfilm_tir_phase_difference_propagate,
    rm_thinfilm_tir_phase_difference_propagate_f32, rm_thinfilm_tir_phase_shifts_propagate,
    rm_thinfilm_tir_phase_shifts_propagate_f32, rm_thinfilm_v_coat_thicknesses_propagate,
    rm_thinfilm_v_coat_thicknesses_propagate_f32,
};
use super::{Fault, RM_THINFILM_NULL_POINTER, RmThinfilmErrorDetail, finish};
use core::ptr;

/// A measured real: nominal value and standard deviation (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation; zero for an exact input.
    pub std_dev: T,
}
/// A measured complex number (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredComplex<T> {
    /// Real part.
    pub re: Measured<T>,
    /// Imaginary part.
    pub im: Measured<T>,
}
/// A measured layer (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredLayer<T> {
    /// Complex refractive index.
    pub index: MeasuredComplex<T>,
    /// Thickness.
    pub thickness: Measured<T>,
}

/// Measured `brewster_angle` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_brewster_angle_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [incident.value, transmitted.value];
    let s: [f64; 2] = [incident.std_dev, transmitted.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_brewster_angle_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `brewster_angle` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_brewster_angle_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [incident.value, transmitted.value];
    let s: [f32; 2] = [incident.std_dev, transmitted.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_brewster_angle_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `critical_angle` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_critical_angle_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [incident.value, transmitted.value];
    let s: [f64; 2] = [incident.std_dev, transmitted.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_critical_angle_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `critical_angle` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_critical_angle_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [incident.value, transmitted.value];
    let s: [f32; 2] = [incident.std_dev, transmitted.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_critical_angle_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `refraction_angle` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_refraction_angle_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f64; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_refraction_angle_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `refraction_angle` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_refraction_angle_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f32; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_refraction_angle_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `normal_index` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_normal_index_u(
    index: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (index.is_null(), 0, "index"),
        (out.is_null(), 2, "out"),
        (note.is_null(), 3, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let index = unsafe { index.read() };
    let v: [f64; 3] = [index.re.value, index.im.value, tangential_index.value];
    let s: [f64; 3] = [index.re.std_dev, index.im.std_dev, tangential_index.std_dev];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_normal_index_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `normal_index` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_normal_index_f32_u(
    index: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (index.is_null(), 0, "index"),
        (out.is_null(), 2, "out"),
        (note.is_null(), 3, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let index = unsafe { index.read() };
    let v: [f32; 3] = [index.re.value, index.im.value, tangential_index.value];
    let s: [f32; 3] = [index.re.std_dev, index.im.std_dev, tangential_index.std_dev];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_normal_index_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `fresnel_reflection` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_fresnel_reflection_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f64; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_fresnel_reflection_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `fresnel_reflection` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_fresnel_reflection_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f32; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_fresnel_reflection_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `fresnel_transmission` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_fresnel_transmission_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f64; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_fresnel_transmission_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `fresnel_transmission` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_fresnel_transmission_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f32; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_fresnel_transmission_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `interface_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_interface_reflectance_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f64; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_interface_reflectance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `interface_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_interface_reflectance_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f32; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_interface_reflectance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `interface_transmittance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_interface_transmittance_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f64; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_interface_transmittance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `interface_transmittance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_interface_transmittance_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 5] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
    ];
    let s: [f32; 5] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_interface_transmittance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_reflection` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_reflection_u(
    polarization: i32,
    ambient: Measured<f64>,
    film: *const MeasuredLayer<f64>,
    substrate: *const MeasuredComplex<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f64; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_reflection_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_reflection` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_reflection_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    film: *const MeasuredLayer<f32>,
    substrate: *const MeasuredComplex<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f32; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_reflection_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_transmission` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_transmission_u(
    polarization: i32,
    ambient: Measured<f64>,
    film: *const MeasuredLayer<f64>,
    substrate: *const MeasuredComplex<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f64; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_transmission_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_transmission` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_transmission_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    film: *const MeasuredLayer<f32>,
    substrate: *const MeasuredComplex<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f32; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_transmission_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_reflectance_u(
    polarization: i32,
    ambient: Measured<f64>,
    film: *const MeasuredLayer<f64>,
    substrate: *const MeasuredComplex<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f64; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_reflectance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_reflectance_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    film: *const MeasuredLayer<f32>,
    substrate: *const MeasuredComplex<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f32; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_reflectance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_transmittance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_transmittance_u(
    polarization: i32,
    ambient: Measured<f64>,
    film: *const MeasuredLayer<f64>,
    substrate: *const MeasuredComplex<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f64; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_transmittance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_transmittance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_transmittance_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    film: *const MeasuredLayer<f32>,
    substrate: *const MeasuredComplex<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 2, "film"),
        (substrate.is_null(), 3, "substrate"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let substrate = unsafe { substrate.read() };
    let v: [f32; 8] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        substrate.re.value,
        substrate.im.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 8] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        substrate.re.std_dev,
        substrate.im.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_transmittance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `internal_transmittance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_internal_transmittance_u(
    layer: *const MeasuredLayer<f64>,
    tangential_index: Measured<f64>,
    wavelength: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (layer.is_null(), 0, "layer"),
        (out.is_null(), 3, "out"),
        (note.is_null(), 4, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let layer = unsafe { layer.read() };
    let v: [f64; 5] = [
        layer.index.re.value,
        layer.index.im.value,
        layer.thickness.value,
        tangential_index.value,
        wavelength.value,
    ];
    let s: [f64; 5] = [
        layer.index.re.std_dev,
        layer.index.im.std_dev,
        layer.thickness.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_internal_transmittance_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `internal_transmittance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_internal_transmittance_f32_u(
    layer: *const MeasuredLayer<f32>,
    tangential_index: Measured<f32>,
    wavelength: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (layer.is_null(), 0, "layer"),
        (out.is_null(), 3, "out"),
        (note.is_null(), 4, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let layer = unsafe { layer.read() };
    let v: [f32; 5] = [
        layer.index.re.value,
        layer.index.im.value,
        layer.thickness.value,
        tangential_index.value,
        wavelength.value,
    ];
    let s: [f32; 5] = [
        layer.index.re.std_dev,
        layer.index.im.std_dev,
        layer.thickness.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_internal_transmittance_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `cascade_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_cascade_reflectance_u(
    front_reflectance: Measured<f64>,
    front_transmittance: Measured<f64>,
    front_reflectance_back: Measured<f64>,
    front_transmittance_back: Measured<f64>,
    back_reflectance: Measured<f64>,
    internal: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 6, "out"), (note.is_null(), 7, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 6] = [
        front_reflectance.value,
        front_transmittance.value,
        front_reflectance_back.value,
        front_transmittance_back.value,
        back_reflectance.value,
        internal.value,
    ];
    let s: [f64; 6] = [
        front_reflectance.std_dev,
        front_transmittance.std_dev,
        front_reflectance_back.std_dev,
        front_transmittance_back.std_dev,
        back_reflectance.std_dev,
        internal.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_cascade_reflectance_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `cascade_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_cascade_reflectance_f32_u(
    front_reflectance: Measured<f32>,
    front_transmittance: Measured<f32>,
    front_reflectance_back: Measured<f32>,
    front_transmittance_back: Measured<f32>,
    back_reflectance: Measured<f32>,
    internal: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 6, "out"), (note.is_null(), 7, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 6] = [
        front_reflectance.value,
        front_transmittance.value,
        front_reflectance_back.value,
        front_transmittance_back.value,
        back_reflectance.value,
        internal.value,
    ];
    let s: [f32; 6] = [
        front_reflectance.std_dev,
        front_transmittance.std_dev,
        front_reflectance_back.std_dev,
        front_transmittance_back.std_dev,
        back_reflectance.std_dev,
        internal.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_cascade_reflectance_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `cascade_transmittance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_cascade_transmittance_u(
    front_transmittance: Measured<f64>,
    front_reflectance_back: Measured<f64>,
    back_reflectance: Measured<f64>,
    back_transmittance: Measured<f64>,
    internal: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 5] = [
        front_transmittance.value,
        front_reflectance_back.value,
        back_reflectance.value,
        back_transmittance.value,
        internal.value,
    ];
    let s: [f64; 5] = [
        front_transmittance.std_dev,
        front_reflectance_back.std_dev,
        back_reflectance.std_dev,
        back_transmittance.std_dev,
        internal.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_cascade_transmittance_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `cascade_transmittance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_cascade_transmittance_f32_u(
    front_transmittance: Measured<f32>,
    front_reflectance_back: Measured<f32>,
    back_reflectance: Measured<f32>,
    back_transmittance: Measured<f32>,
    internal: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 5] = [
        front_transmittance.value,
        front_reflectance_back.value,
        back_reflectance.value,
        back_transmittance.value,
        internal.value,
    ];
    let s: [f32; 5] = [
        front_transmittance.std_dev,
        front_reflectance_back.std_dev,
        back_reflectance.std_dev,
        back_transmittance.std_dev,
        internal.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_cascade_transmittance_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `slab_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_slab_reflectance_u(
    polarization: i32,
    ambient: Measured<f64>,
    slab: *const MeasuredLayer<f64>,
    exit: Measured<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (slab.is_null(), 2, "slab"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let slab = unsafe { slab.read() };
    let v: [f64; 7] = [
        ambient.value,
        slab.index.re.value,
        slab.index.im.value,
        slab.thickness.value,
        exit.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 7] = [
        ambient.std_dev,
        slab.index.re.std_dev,
        slab.index.im.std_dev,
        slab.thickness.std_dev,
        exit.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_slab_reflectance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `slab_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_slab_reflectance_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    slab: *const MeasuredLayer<f32>,
    exit: Measured<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (slab.is_null(), 2, "slab"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let slab = unsafe { slab.read() };
    let v: [f32; 7] = [
        ambient.value,
        slab.index.re.value,
        slab.index.im.value,
        slab.thickness.value,
        exit.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 7] = [
        ambient.std_dev,
        slab.index.re.std_dev,
        slab.index.im.std_dev,
        slab.thickness.std_dev,
        exit.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_slab_reflectance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `slab_transmittance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_slab_transmittance_u(
    polarization: i32,
    ambient: Measured<f64>,
    slab: *const MeasuredLayer<f64>,
    exit: Measured<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (slab.is_null(), 2, "slab"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let slab = unsafe { slab.read() };
    let v: [f64; 7] = [
        ambient.value,
        slab.index.re.value,
        slab.index.im.value,
        slab.thickness.value,
        exit.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 7] = [
        ambient.std_dev,
        slab.index.re.std_dev,
        slab.index.im.std_dev,
        slab.thickness.std_dev,
        exit.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_slab_transmittance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `slab_transmittance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_slab_transmittance_f32_u(
    polarization: i32,
    ambient: Measured<f32>,
    slab: *const MeasuredLayer<f32>,
    exit: Measured<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (slab.is_null(), 2, "slab"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let slab = unsafe { slab.read() };
    let v: [f32; 7] = [
        ambient.value,
        slab.index.re.value,
        slab.index.im.value,
        slab.thickness.value,
        exit.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 7] = [
        ambient.std_dev,
        slab.index.re.std_dev,
        slab.index.im.std_dev,
        slab.thickness.std_dev,
        exit.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_slab_transmittance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `pseudo_dielectric` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_pseudo_dielectric_u(
    r_p: *const MeasuredComplex<f64>,
    r_s: *const MeasuredComplex<f64>,
    ambient: Measured<f64>,
    angle: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (r_p.is_null(), 0, "r_p"),
        (r_s.is_null(), 1, "r_s"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_p = unsafe { r_p.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_s = unsafe { r_s.read() };
    let v: [f64; 6] = [
        r_p.re.value,
        r_p.im.value,
        r_s.re.value,
        r_s.im.value,
        ambient.value,
        angle.value,
    ];
    let s: [f64; 6] = [
        r_p.re.std_dev,
        r_p.im.std_dev,
        r_s.re.std_dev,
        r_s.im.std_dev,
        ambient.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_pseudo_dielectric_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `pseudo_dielectric` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_pseudo_dielectric_f32_u(
    r_p: *const MeasuredComplex<f32>,
    r_s: *const MeasuredComplex<f32>,
    ambient: Measured<f32>,
    angle: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (r_p.is_null(), 0, "r_p"),
        (r_s.is_null(), 1, "r_s"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_p = unsafe { r_p.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_s = unsafe { r_s.read() };
    let v: [f32; 6] = [
        r_p.re.value,
        r_p.im.value,
        r_s.re.value,
        r_s.im.value,
        ambient.value,
        angle.value,
    ];
    let s: [f32; 6] = [
        r_p.re.std_dev,
        r_p.im.std_dev,
        r_s.re.std_dev,
        r_s.im.std_dev,
        ambient.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_pseudo_dielectric_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `quarter_wave_thickness` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_quarter_wave_thickness_u(
    index: Measured<f64>,
    wavelength: Measured<f64>,
    tangential_index: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 3] = [index.value, wavelength.value, tangential_index.value];
    let s: [f64; 3] = [index.std_dev, wavelength.std_dev, tangential_index.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_quarter_wave_thickness_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `quarter_wave_thickness` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_quarter_wave_thickness_f32_u(
    index: Measured<f32>,
    wavelength: Measured<f32>,
    tangential_index: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 3] = [index.value, wavelength.value, tangential_index.value];
    let s: [f32; 3] = [index.std_dev, wavelength.std_dev, tangential_index.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_quarter_wave_thickness_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `bragg_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_bragg_reflectance_u(
    high: Measured<f64>,
    low: Measured<f64>,
    pairs: u32,
    ambient: Measured<f64>,
    substrate: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 4] = [high.value, low.value, ambient.value, substrate.value];
    let s: [f64; 4] = [
        high.std_dev,
        low.std_dev,
        ambient.std_dev,
        substrate.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_bragg_reflectance_propagate(
            pairs,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `bragg_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_bragg_reflectance_f32_u(
    high: Measured<f32>,
    low: Measured<f32>,
    pairs: u32,
    ambient: Measured<f32>,
    substrate: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 4] = [high.value, low.value, ambient.value, substrate.value];
    let s: [f32; 4] = [
        high.std_dev,
        low.std_dev,
        ambient.std_dev,
        substrate.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_bragg_reflectance_propagate_f32(
            pairs,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `bragg_bandwidth` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_bragg_bandwidth_u(
    high: Measured<f64>,
    low: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [high.value, low.value];
    let s: [f64; 2] = [high.std_dev, low.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_bragg_bandwidth_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `bragg_bandwidth` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_bragg_bandwidth_f32_u(
    high: Measured<f32>,
    low: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [high.value, low.value];
    let s: [f32; 2] = [high.std_dev, low.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_bragg_bandwidth_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `ellipsometric_angles` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ellipsometric_angles_u(
    r_p: *const MeasuredComplex<f64>,
    r_s: *const MeasuredComplex<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (r_p.is_null(), 0, "r_p"),
        (r_s.is_null(), 1, "r_s"),
        (out.is_null(), 2, "out"),
        (note.is_null(), 3, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_p = unsafe { r_p.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_s = unsafe { r_s.read() };
    let v: [f64; 4] = [r_p.re.value, r_p.im.value, r_s.re.value, r_s.im.value];
    let s: [f64; 4] = [
        r_p.re.std_dev,
        r_p.im.std_dev,
        r_s.re.std_dev,
        r_s.im.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ellipsometric_angles_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f64>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `ellipsometric_angles` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ellipsometric_angles_f32_u(
    r_p: *const MeasuredComplex<f32>,
    r_s: *const MeasuredComplex<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (r_p.is_null(), 0, "r_p"),
        (r_s.is_null(), 1, "r_s"),
        (out.is_null(), 2, "out"),
        (note.is_null(), 3, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_p = unsafe { r_p.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let r_s = unsafe { r_s.read() };
    let v: [f32; 4] = [r_p.re.value, r_p.im.value, r_s.re.value, r_s.im.value];
    let s: [f32; 4] = [
        r_p.re.std_dev,
        r_p.im.std_dev,
        r_s.re.std_dev,
        r_s.im.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ellipsometric_angles_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f32>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rough_reflection` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_reflection_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    wavelength: Measured<f64>,
    roughness: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f64; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_reflection_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rough_reflection` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_reflection_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    wavelength: Measured<f32>,
    roughness: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f32; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_reflection_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `debye_waller_reflection` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_debye_waller_reflection_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    wavelength: Measured<f64>,
    roughness: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f64; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_debye_waller_reflection_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `debye_waller_reflection` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_debye_waller_reflection_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    wavelength: Measured<f32>,
    roughness: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f32; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_debye_waller_reflection_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rough_transmission` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_transmission_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    wavelength: Measured<f64>,
    roughness: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f64; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_transmission_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rough_transmission` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_transmission_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    wavelength: Measured<f32>,
    roughness: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f32; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_transmission_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rough_interface_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_interface_reflectance_u(
    polarization: i32,
    incident: *const MeasuredComplex<f64>,
    transmitted: *const MeasuredComplex<f64>,
    tangential_index: Measured<f64>,
    wavelength: Measured<f64>,
    roughness: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f64; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f64; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_interface_reflectance_propagate(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `rough_interface_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rough_interface_reflectance_f32_u(
    polarization: i32,
    incident: *const MeasuredComplex<f32>,
    transmitted: *const MeasuredComplex<f32>,
    tangential_index: Measured<f32>,
    wavelength: Measured<f32>,
    roughness: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (incident.is_null(), 1, "incident"),
        (transmitted.is_null(), 2, "transmitted"),
        (out.is_null(), 6, "out"),
        (note.is_null(), 7, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let incident = unsafe { incident.read() };
    // SAFETY: non-null and valid for one measured value per the contract.
    let transmitted = unsafe { transmitted.read() };
    let v: [f32; 7] = [
        incident.re.value,
        incident.im.value,
        transmitted.re.value,
        transmitted.im.value,
        tangential_index.value,
        wavelength.value,
        roughness.value,
    ];
    let s: [f32; 7] = [
        incident.re.std_dev,
        incident.im.std_dev,
        transmitted.re.std_dev,
        transmitted.im.std_dev,
        tangential_index.std_dev,
        wavelength.std_dev,
        roughness.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rough_interface_reflectance_propagate_f32(
            polarization,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_phase_thickness` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_phase_thickness_u(
    ambient: Measured<f64>,
    film: *const MeasuredLayer<f64>,
    wavelength: Measured<f64>,
    angle: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 1, "film"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    let v: [f64; 6] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f64; 6] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_phase_thickness_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_phase_thickness` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_phase_thickness_f32_u(
    ambient: Measured<f32>,
    film: *const MeasuredLayer<f32>,
    wavelength: Measured<f32>,
    angle: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [
        (film.is_null(), 1, "film"),
        (out.is_null(), 4, "out"),
        (note.is_null(), 5, "note"),
    ] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    // SAFETY: non-null and valid for one measured value per the contract.
    let film = unsafe { film.read() };
    let v: [f32; 6] = [
        ambient.value,
        film.index.re.value,
        film.index.im.value,
        film.thickness.value,
        wavelength.value,
        angle.value,
    ];
    let s: [f32; 6] = [
        ambient.std_dev,
        film.index.re.std_dev,
        film.index.im.std_dev,
        film.thickness.std_dev,
        wavelength.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_phase_thickness_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `film_extremum_wavelength` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_extremum_wavelength_u(
    ambient: Measured<f64>,
    film_index: Measured<f64>,
    thickness: Measured<f64>,
    angle: Measured<f64>,
    order: f64,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 4] = [
        ambient.value,
        film_index.value,
        thickness.value,
        angle.value,
    ];
    let s: [f64; 4] = [
        ambient.std_dev,
        film_index.std_dev,
        thickness.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_extremum_wavelength_propagate(
            order,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_extremum_wavelength` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_extremum_wavelength_f32_u(
    ambient: Measured<f32>,
    film_index: Measured<f32>,
    thickness: Measured<f32>,
    angle: Measured<f32>,
    order: f32,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 4] = [
        ambient.value,
        film_index.value,
        thickness.value,
        angle.value,
    ];
    let s: [f32; 4] = [
        ambient.std_dev,
        film_index.std_dev,
        thickness.std_dev,
        angle.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_extremum_wavelength_propagate_f32(
            order,
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_thickness_from_fringes` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_thickness_from_fringes_u(
    ambient: Measured<f64>,
    film_index: Measured<f64>,
    angle: Measured<f64>,
    wavelength_1: Measured<f64>,
    wavelength_2: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 5] = [
        ambient.value,
        film_index.value,
        angle.value,
        wavelength_1.value,
        wavelength_2.value,
    ];
    let s: [f64; 5] = [
        ambient.std_dev,
        film_index.std_dev,
        angle.std_dev,
        wavelength_1.std_dev,
        wavelength_2.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_thickness_from_fringes_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `film_thickness_from_fringes` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_film_thickness_from_fringes_f32_u(
    ambient: Measured<f32>,
    film_index: Measured<f32>,
    angle: Measured<f32>,
    wavelength_1: Measured<f32>,
    wavelength_2: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 5] = [
        ambient.value,
        film_index.value,
        angle.value,
        wavelength_1.value,
        wavelength_2.value,
    ];
    let s: [f32; 5] = [
        ambient.std_dev,
        film_index.std_dev,
        angle.std_dev,
        wavelength_1.std_dev,
        wavelength_2.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_film_thickness_from_fringes_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `ideal_ar_index` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ideal_ar_index_u(
    ambient: Measured<f64>,
    substrate: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [ambient.value, substrate.value];
    let s: [f64; 2] = [ambient.std_dev, substrate.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ideal_ar_index_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `ideal_ar_index` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ideal_ar_index_f32_u(
    ambient: Measured<f32>,
    substrate: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [ambient.value, substrate.value];
    let s: [f32; 2] = [ambient.std_dev, substrate.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ideal_ar_index_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `quarter_wave_ar_reflectance` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_quarter_wave_ar_reflectance_u(
    ambient: Measured<f64>,
    film: Measured<f64>,
    substrate: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 3] = [ambient.value, film.value, substrate.value];
    let s: [f64; 3] = [ambient.std_dev, film.std_dev, substrate.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_quarter_wave_ar_reflectance_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `quarter_wave_ar_reflectance` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_quarter_wave_ar_reflectance_f32_u(
    ambient: Measured<f32>,
    film: Measured<f32>,
    substrate: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 3] = [ambient.value, film.value, substrate.value];
    let s: [f32; 3] = [ambient.std_dev, film.std_dev, substrate.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `v_coat_thicknesses` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_v_coat_thicknesses_u(
    ambient: Measured<f64>,
    outer: Measured<f64>,
    inner: Measured<f64>,
    substrate: Measured<f64>,
    wavelength: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 5] = [
        ambient.value,
        outer.value,
        inner.value,
        substrate.value,
        wavelength.value,
    ];
    let s: [f64; 5] = [
        ambient.std_dev,
        outer.std_dev,
        inner.std_dev,
        substrate.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_v_coat_thicknesses_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f64>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `v_coat_thicknesses` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_v_coat_thicknesses_f32_u(
    ambient: Measured<f32>,
    outer: Measured<f32>,
    inner: Measured<f32>,
    substrate: Measured<f32>,
    wavelength: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 5, "out"), (note.is_null(), 6, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 5] = [
        ambient.value,
        outer.value,
        inner.value,
        substrate.value,
        wavelength.value,
    ];
    let s: [f32; 5] = [
        ambient.std_dev,
        outer.std_dev,
        inner.std_dev,
        substrate.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_v_coat_thicknesses_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f32>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rho_from_angles` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rho_from_angles_u(
    psi: Measured<f64>,
    delta: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [psi.value, delta.value];
    let s: [f64; 2] = [psi.std_dev, delta.std_dev];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rho_from_angles_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `rho_from_angles` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_rho_from_angles_f32_u(
    psi: Measured<f32>,
    delta: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [psi.value, delta.value];
    let s: [f32; 2] = [psi.std_dev, delta.std_dev];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_rho_from_angles_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `ellipsometric_nsc` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ellipsometric_nsc_u(
    psi: Measured<f64>,
    delta: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 2] = [psi.value, delta.value];
    let s: [f64; 2] = [psi.std_dev, delta.std_dev];
    let mut ov = [f64::NAN; 3];
    let mut os = [f64::NAN; 3];
    let mut on = [0_i32; 3];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ellipsometric_nsc_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 3];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f64>; 3]>().write(o);
    }
    // SAFETY: non-null and writable for 3 notes.
    unsafe { note.cast::<[i32; 3]>().write(on) };
    0
}
/// Measured `ellipsometric_nsc` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_ellipsometric_nsc_f32_u(
    psi: Measured<f32>,
    delta: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 2, "out"), (note.is_null(), 3, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 2] = [psi.value, delta.value];
    let s: [f32; 2] = [psi.std_dev, delta.std_dev];
    let mut ov = [f32::NAN; 3];
    let mut os = [f32::NAN; 3];
    let mut on = [0_i32; 3];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_ellipsometric_nsc_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 3];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f32>; 3]>().write(o);
    }
    // SAFETY: non-null and writable for 3 notes.
    unsafe { note.cast::<[i32; 3]>().write(on) };
    0
}
/// Measured `pseudo_dielectric_from_angles` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_pseudo_dielectric_from_angles_u(
    psi: Measured<f64>,
    delta: Measured<f64>,
    ambient: Measured<f64>,
    angle: Measured<f64>,
    out: *mut MeasuredComplex<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 4, "out"), (note.is_null(), 5, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 4] = [psi.value, delta.value, ambient.value, angle.value];
    let s: [f64; 4] = [psi.std_dev, delta.std_dev, ambient.std_dev, angle.std_dev];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_pseudo_dielectric_from_angles_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `pseudo_dielectric_from_angles` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_pseudo_dielectric_from_angles_f32_u(
    psi: Measured<f32>,
    delta: Measured<f32>,
    ambient: Measured<f32>,
    angle: Measured<f32>,
    out: *mut MeasuredComplex<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 4, "out"), (note.is_null(), 5, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 4] = [psi.value, delta.value, ambient.value, angle.value];
    let s: [f32; 4] = [psi.std_dev, delta.std_dev, ambient.std_dev, angle.std_dev];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [re, im] = o;
        out.write(MeasuredComplex { re, im });
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `tir_phase_shifts` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_tir_phase_shifts_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f64; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f64::NAN; 2];
    let mut os = [f64::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_tir_phase_shifts_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f64>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `tir_phase_shifts` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_tir_phase_shifts_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f32; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f32::NAN; 2];
    let mut os = [f32::NAN; 2];
    let mut on = [0_i32; 2];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_tir_phase_shifts_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 2];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        out.cast::<[Measured<f32>; 2]>().write(o);
    }
    // SAFETY: non-null and writable for 2 notes.
    unsafe { note.cast::<[i32; 2]>().write(on) };
    0
}
/// Measured `tir_phase_difference` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_tir_phase_difference_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    angle: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f64; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_tir_phase_difference_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `tir_phase_difference` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_tir_phase_difference_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    angle: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 3, "out"), (note.is_null(), 4, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 3] = [incident.value, transmitted.value, angle.value];
    let s: [f32; 3] = [incident.std_dev, transmitted.std_dev, angle.std_dev];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_tir_phase_difference_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `penetration_depth` (f64); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_penetration_depth_u(
    incident: Measured<f64>,
    transmitted: Measured<f64>,
    angle: Measured<f64>,
    wavelength: Measured<f64>,
    out: *mut Measured<f64>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 4, "out"), (note.is_null(), 5, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f64; 4] = [
        incident.value,
        transmitted.value,
        angle.value,
        wavelength.value,
    ];
    let s: [f64; 4] = [
        incident.std_dev,
        transmitted.std_dev,
        angle.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f64::NAN; 1];
    let mut os = [f64::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_penetration_depth_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f64::NAN,
        std_dev: f64::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
/// Measured `penetration_depth` (f32); see the header for the layouts and the note rule.
///
/// # Safety
/// Non-null pointers are aligned and valid for their extents; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_penetration_depth_f32_u(
    incident: Measured<f32>,
    transmitted: Measured<f32>,
    angle: Measured<f32>,
    wavelength: Measured<f32>,
    out: *mut Measured<f32>,
    note: *mut i32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    for (null, pos, name) in [(out.is_null(), 4, "out"), (note.is_null(), 5, "note")] {
        if null {
            return finish(
                Err(Fault::new(
                    RM_THINFILM_NULL_POINTER + 256 * (pos + 1),
                    name,
                    "the pointer is null",
                )),
                detail,
            );
        }
    }
    let v: [f32; 4] = [
        incident.value,
        transmitted.value,
        angle.value,
        wavelength.value,
    ];
    let s: [f32; 4] = [
        incident.std_dev,
        transmitted.std_dev,
        angle.std_dev,
        wavelength.std_dev,
    ];
    let mut ov = [f32::NAN; 1];
    let mut os = [f32::NAN; 1];
    let mut on = [0_i32; 1];
    // SAFETY: the local arrays have the extents of the propagate export; detail is the caller's.
    let code = unsafe {
        rm_thinfilm_penetration_depth_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            ptr::null_mut(),
            detail,
        )
    };
    if code != 0 {
        return code;
    }
    let mut o = [Measured {
        value: f32::NAN,
        std_dev: f32::NAN,
    }; 1];
    for (d, (a, s)) in o.iter_mut().zip(ov.iter().zip(os.iter())) {
        *d = Measured {
            value: *a,
            std_dev: *s,
        };
    }
    // SAFETY: non-null and writable for the declared extent.
    unsafe {
        let [m0] = o;
        out.write(m0);
    }
    // SAFETY: non-null and writable for 1 notes.
    unsafe { note.cast::<[i32; 1]>().write(on) };
    0
}
