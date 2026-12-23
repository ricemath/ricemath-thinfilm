//! Lower-level `_propagate` exports: value, standard deviation and optional row-major
//! correlation arrays in, value, standard deviation and note arrays out, optional gradient.
//! Every check runs before the first output write, so an error leaves all outputs unchanged.
use super::{
    Fault, RM_THINFILM_NULL_POINTER, RmThinfilmErrorDetail, argument_code, fault_of, finish,
    invoke, polarization,
};
use core::ffi::c_char;
use ricemath_thinfilm::uncertain::{
    ComplexPropagated, Propagated, Unavailable, UncertainError, WarningKind,
};
use ricemath_thinfilm::{Complex, Float, Polarization, uncertain};

/// A standard deviation is negative, infinite or NaN; position + 1 in the high bytes.
pub const RM_THINFILM_BAD_STD_DEV: i32 = 6;
/// The correlation matrix is not finite, symmetric, unit-diagonal or positive semidefinite.
pub const RM_THINFILM_BAD_CORRELATION: i32 = 7;
/// No output is available (a jump at every output).
pub const RM_THINFILM_UNAVAILABLE: i32 = 8;
/// Note kind: the two-standard-deviation interval reaches a limit or seam.
pub const RM_THINFILM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (NaN value and standard deviation).
pub const RM_THINFILM_NOTE_UNAVAILABLE: i32 = 2;

type Res<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

fn one<T, const N: usize>(p: Propagated<T, N>) -> [Res<T, N>; 1] {
    [Ok(p)]
}
fn cx<T, const N: usize>(c: ComplexPropagated<T, N>) -> [Res<T, N>; 2] {
    [c.re, c.im]
}
fn pol_of(code: i32) -> Result<Polarization, Fault> {
    polarization(code).ok_or_else(|| Fault::new(257, "polarization", "the code is not 0 or 1"))
}
fn slot(names: &[&str], text: &str) -> usize {
    names
        .iter()
        .position(|n| *n == text)
        .or_else(|| names.iter().position(|n| text.contains(n)))
        .unwrap_or(0)
}
fn note_of(kind: i32, position: usize) -> i32 {
    kind + 256 * i32::try_from(position + 1).unwrap_or(0)
}

/// Raw pointers of one call.
struct Args<T> {
    value: *const T,
    std_dev: *const T,
    correlation: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    gradient: *mut T,
}

fn map_error<const N: usize>(e: &UncertainError, names: &[&'static str; N]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault::new(
            RM_THINFILM_BAD_STD_DEV + 256 * i32::try_from(slot(names, input) + 1).unwrap_or(0),
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            Fault::new(RM_THINFILM_BAD_CORRELATION, "correlation", reason)
        }
        UncertainError::Unavailable(u) => Fault::new(RM_THINFILM_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault::new(5, "", "unknown uncertainty error"),
    }
}

/// Convert every result to output arrays before any write.
fn convert<T: Float, const N: usize, const M: usize>(
    results: &[Res<T, N>; M],
    names: &[&'static str; N],
) -> ([T; M], [T; M], [i32; M], [[T; N]; M]) {
    let nan = T::from_f64(f64::NAN);
    let mut val = [nan; M];
    let mut sd = [nan; M];
    let mut note = [0_i32; M];
    let mut grad = [[nan; N]; M];
    let slots = val
        .iter_mut()
        .zip(sd.iter_mut())
        .zip(note.iter_mut())
        .zip(grad.iter_mut());
    for (res, (((v, s), n), g)) in results.iter().zip(slots) {
        match res {
            Ok(p) => {
                *v = p.output.value;
                *s = p.output.std_dev;
                *g = p.gradient;
                if let Some(WarningKind::NearLimit) = p.output.warning.map(|w| w.kind) {
                    let name = p.output.warning.map_or("", |w| w.input);
                    *n = note_of(RM_THINFILM_NOTE_NEAR_LIMIT, slot(names, name));
                }
            }
            Err(e) => *n = note_of(RM_THINFILM_NOTE_UNAVAILABLE, slot(names, e.reason)),
        }
    }
    (val, sd, note, grad)
}

fn run_prop<T: Float, const N: usize, const M: usize>(
    lead: Option<&'static str>,
    a: &Args<T>,
    names: [&'static str; N],
    call: impl FnOnce(
        [T; N],
        [T; N],
        Option<[[T; N]; N]>,
    ) -> Result<Result<[Res<T, N>; M], UncertainError>, Fault>,
) -> Result<(), Fault> {
    let all = [
        lead.unwrap_or("value"),
        "value",
        "std_dev",
        "correlation",
        "out_value",
        "out_std_dev",
        "out_note",
        "gradient",
    ];
    let inputs = all.get(usize::from(lead.is_none())..).unwrap_or(&all);
    let need = [
        (a.value.is_null(), "value"),
        (a.std_dev.is_null(), "std_dev"),
        (a.out_value.is_null(), "out_value"),
        (a.out_std_dev.is_null(), "out_std_dev"),
        (a.out_note.is_null(), "out_note"),
    ];
    for (null, name) in need {
        if null {
            return Err(Fault::new(
                argument_code(RM_THINFILM_NULL_POINTER, name, inputs),
                name,
                "the pointer is null",
            ));
        }
    }
    // SAFETY: null was rejected; the caller provides N aligned initialized values.
    let v = unsafe { a.value.cast::<[T; N]>().read() };
    // SAFETY: null was rejected; the caller provides N aligned initialized values.
    let u = unsafe { a.std_dev.cast::<[T; N]>().read() };
    let r = if a.correlation.is_null() {
        None
    } else {
        // SAFETY: non-null; the caller provides N*N aligned initialized values, row-major.
        Some(unsafe { a.correlation.cast::<[[T; N]; N]>().read() })
    };
    for (i, sd) in u.iter().enumerate() {
        if !sd.is_finite() || *sd < T::ZERO {
            return Err(Fault::new(
                RM_THINFILM_BAD_STD_DEV + 256 * i32::try_from(i + 1).unwrap_or(0),
                "std_dev",
                "std_dev is negative, infinite or NaN",
            ));
        }
    }
    let results = call(v, u, r)?.map_err(|e| map_error(&e, &names))?;
    if results.iter().all(Result::is_err) {
        let reason = results
            .iter()
            .find_map(|x| x.as_ref().err().map(|e| e.reason))
            .unwrap_or("no output");
        return Err(Fault::new(RM_THINFILM_UNAVAILABLE, "", reason));
    }
    let (val, sd, note, grad) = convert(&results, &names);
    // SAFETY: null was rejected; the caller provides M aligned writable values.
    unsafe { a.out_value.cast::<[T; M]>().write(val) };
    // SAFETY: as above, for the standard deviations.
    unsafe { a.out_std_dev.cast::<[T; M]>().write(sd) };
    // SAFETY: as above, for the notes.
    unsafe { a.out_note.cast::<[i32; M]>().write(note) };
    if !a.gradient.is_null() {
        // SAFETY: non-null; the caller provides M * N aligned writable values, row-major.
        unsafe { a.gradient.cast::<[[T; N]; M]>().write(grad) };
    }
    Ok(())
}

/// Static text for a note code (kind in the low byte); never freed by the caller.
#[unsafe(no_mangle)]
pub extern "C" fn rm_thinfilm_uncertain_note_text(note: i32) -> *const c_char {
    let text: &'static [u8] = match note & 255 {
        0 => b"ok\0",
        RM_THINFILM_NOTE_NEAR_LIMIT => {
            b"near_limit: the two-standard-deviation interval of an input reaches a limit or seam\0"
        }
        RM_THINFILM_NOTE_UNAVAILABLE => {
            b"unavailable: a jump at a seam leaves this output without a finite uncertainty\0"
        }
        _ => b"unknown note\0",
    };
    text.as_ptr().cast()
}

macro_rules! lead_ty {
    (i32, $t:ty) => {
        i32
    };
    (u32, $t:ty) => {
        u32
    };
    (real, $t:ty) => {
        $t
    };
}
macro_rules! prop_export {
    ($doc:literal, $f64:ident, $f32:ident, $n:literal, $m:literal, $names:expr,
     [$($lead:ident: $lt:ident),*], |$v:ident, $u:ident, $r:ident| $call:expr) => {
        prop_export!(@one $doc, $f64, f64, $n, $m, $names, [$($lead: $lt),*], |$v, $u, $r| $call);
        prop_export!(@one $doc, $f32, f32, $n, $m, $names, [$($lead: $lt),*], |$v, $u, $r| $call);
    };
    (@one $doc:literal, $name:ident, $t:ty, $n:literal, $m:literal, $names:expr,
     [$($lead:ident: $lt:ident),*], |$v:ident, $u:ident, $r:ident| $call:expr) => {
        #[doc = $doc]
        ///
        /// Arrays hold the real input components in plain signature order. `correlation`
        /// is null (independent) or `n * n` row-major; `gradient` is null or outputs-by-inputs.
        /// # Safety
        /// Non-null pointers are aligned and valid for the extents above; `detail` is null or
        /// writable and disjoint from every other argument. Outputs are written only on code 0.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($lead: lead_ty!($lt, $t),)*
            value: *const $t,
            std_dev: *const $t,
            correlation: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            gradient: *mut $t,
            detail: *mut RmThinfilmErrorDetail,
        ) -> i32 {
            let result = invoke(|| {
                let lead: Option<&'static str> = None$(.or(Some(stringify!($lead))))*;
                let args = Args { value, std_dev, correlation, out_value, out_std_dev, out_note, gradient };
                run_prop::<$t, $n, $m>(lead, &args, $names, |$v, $u, $r| $call)
            });
            finish(result, detail)
        }
    };
}

prop_export!(
    "Brewster angle with uncertainty; inputs incident, transmitted.",
    rm_thinfilm_brewster_angle_propagate,
    rm_thinfilm_brewster_angle_propagate_f32,
    2,
    1,
    ["incident", "transmitted"],
    [],
    |v, u, r| Ok(uncertain::brewster_angle_propagate(v, u, r).map(one))
);
prop_export!(
    "Critical angle with uncertainty; inputs incident, transmitted.",
    rm_thinfilm_critical_angle_propagate,
    rm_thinfilm_critical_angle_propagate_f32,
    2,
    1,
    ["incident", "transmitted"],
    [],
    |v, u, r| Ok(uncertain::critical_angle_propagate(v, u, r).map(one))
);
prop_export!(
    "Refraction angle with uncertainty; inputs incident, transmitted, angle.",
    rm_thinfilm_refraction_angle_propagate,
    rm_thinfilm_refraction_angle_propagate_f32,
    3,
    1,
    ["incident", "transmitted", "angle"],
    [],
    |v, u, r| Ok(uncertain::refraction_angle_propagate(v, u, r).map(one))
);
prop_export!(
    "Normal index [re, im]; inputs index.re, index.im, tangential index.",
    rm_thinfilm_normal_index_propagate,
    rm_thinfilm_normal_index_propagate_f32,
    3,
    2,
    ["index", "index", "tangential_index"],
    [],
    |v, u, r| Ok(uncertain::normal_index_propagate(v, u, r).map(cx))
);
prop_export!("Fresnel reflection [re, im]; inputs incident (2), transmitted (2), tangential index.", rm_thinfilm_fresnel_reflection_propagate, rm_thinfilm_fresnel_reflection_propagate_f32, 5, 2, ["incident", "incident", "transmitted", "transmitted", "tangential_index"], [polarization: i32], |v, u, r| Ok(uncertain::fresnel_reflection_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Fresnel transmission [re, im]; inputs incident (2), transmitted (2), tangential index.", rm_thinfilm_fresnel_transmission_propagate, rm_thinfilm_fresnel_transmission_propagate_f32, 5, 2, ["incident", "incident", "transmitted", "transmitted", "tangential_index"], [polarization: i32], |v, u, r| Ok(uncertain::fresnel_transmission_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Interface reflectance; inputs incident (2), transmitted (2), tangential index.", rm_thinfilm_interface_reflectance_propagate, rm_thinfilm_interface_reflectance_propagate_f32, 5, 1, ["incident", "incident", "transmitted", "transmitted", "tangential_index"], [polarization: i32], |v, u, r| Ok(uncertain::interface_reflectance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!("Interface transmittance; inputs incident (2), transmitted (2), tangential index.", rm_thinfilm_interface_transmittance_propagate, rm_thinfilm_interface_transmittance_propagate_f32, 5, 1, ["incident", "incident", "transmitted", "transmitted", "tangential_index"], [polarization: i32], |v, u, r| Ok(uncertain::interface_transmittance_propagate(pol_of(polarization)?, v, u, r).map(one)));
const FILM: [&str; 8] = [
    "ambient",
    "film",
    "film",
    "film",
    "substrate",
    "substrate",
    "wavelength",
    "angle",
];
prop_export!("Film reflection [re, im]; inputs ambient, film.index (2), film.thickness, substrate (2), wavelength, angle.", rm_thinfilm_film_reflection_propagate, rm_thinfilm_film_reflection_propagate_f32, 8, 2, FILM, [polarization: i32], |v, u, r| Ok(uncertain::film_reflection_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Film transmission [re, im]; inputs as film reflection.", rm_thinfilm_film_transmission_propagate, rm_thinfilm_film_transmission_propagate_f32, 8, 2, FILM, [polarization: i32], |v, u, r| Ok(uncertain::film_transmission_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Film reflectance; inputs as film reflection.", rm_thinfilm_film_reflectance_propagate, rm_thinfilm_film_reflectance_propagate_f32, 8, 1, FILM, [polarization: i32], |v, u, r| Ok(uncertain::film_reflectance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!("Film transmittance; inputs as film reflection.", rm_thinfilm_film_transmittance_propagate, rm_thinfilm_film_transmittance_propagate_f32, 8, 1, FILM, [polarization: i32], |v, u, r| Ok(uncertain::film_transmittance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!(
    "Internal transmittance; inputs layer.index (2), layer.thickness, tangential index, wavelength.",
    rm_thinfilm_internal_transmittance_propagate,
    rm_thinfilm_internal_transmittance_propagate_f32,
    5,
    1,
    ["layer", "layer", "layer", "tangential_index", "wavelength"],
    [],
    |v, u, r| Ok(uncertain::internal_transmittance_propagate(v, u, r).map(one))
);
prop_export!(
    "Cascade reflectance; six scalar inputs in plain order.",
    rm_thinfilm_cascade_reflectance_propagate,
    rm_thinfilm_cascade_reflectance_propagate_f32,
    6,
    1,
    [
        "front_reflectance",
        "front_transmittance",
        "front_reflectance_back",
        "front_transmittance_back",
        "back_reflectance",
        "internal"
    ],
    [],
    |v, u, r| Ok(uncertain::cascade_reflectance_propagate(v, u, r).map(one))
);
prop_export!(
    "Cascade transmittance; five scalar inputs in plain order.",
    rm_thinfilm_cascade_transmittance_propagate,
    rm_thinfilm_cascade_transmittance_propagate_f32,
    5,
    1,
    [
        "front_transmittance",
        "front_reflectance_back",
        "back_reflectance",
        "back_transmittance",
        "internal"
    ],
    [],
    |v, u, r| Ok(uncertain::cascade_transmittance_propagate(v, u, r).map(one))
);
const SLAB: [&str; 7] = [
    "ambient",
    "slab",
    "slab",
    "slab",
    "exit",
    "wavelength",
    "angle",
];
prop_export!("Slab reflectance; inputs ambient, slab.index (2), slab.thickness, exit, wavelength, angle.", rm_thinfilm_slab_reflectance_propagate, rm_thinfilm_slab_reflectance_propagate_f32, 7, 1, SLAB, [polarization: i32], |v, u, r| Ok(uncertain::slab_reflectance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!("Slab transmittance; inputs as slab reflectance.", rm_thinfilm_slab_transmittance_propagate, rm_thinfilm_slab_transmittance_propagate_f32, 7, 1, SLAB, [polarization: i32], |v, u, r| Ok(uncertain::slab_transmittance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!(
    "Pseudo dielectric function [re, im]; inputs r p (2), r s (2), ambient, angle.",
    rm_thinfilm_pseudo_dielectric_propagate,
    rm_thinfilm_pseudo_dielectric_propagate_f32,
    6,
    2,
    ["r_p", "r_p", "r_s", "r_s", "ambient", "angle"],
    [],
    |v, u, r| Ok(uncertain::pseudo_dielectric_propagate(v, u, r).map(cx))
);
prop_export!(
    "Quarter-wave thickness; inputs index, wavelength, tangential index.",
    rm_thinfilm_quarter_wave_thickness_propagate,
    rm_thinfilm_quarter_wave_thickness_propagate_f32,
    3,
    1,
    ["index", "wavelength", "tangential_index"],
    [],
    |v, u, r| Ok(uncertain::quarter_wave_thickness_propagate(v, u, r).map(one))
);
prop_export!("Bragg reflectance; exact pairs, then inputs high, low, ambient, substrate.", rm_thinfilm_bragg_reflectance_propagate, rm_thinfilm_bragg_reflectance_propagate_f32, 4, 1, ["high", "low", "ambient", "substrate"], [pairs: u32], |v, u, r| Ok(uncertain::bragg_reflectance_propagate(pairs, v, u, r).map(one)));
prop_export!(
    "Bragg bandwidth; inputs high, low.",
    rm_thinfilm_bragg_bandwidth_propagate,
    rm_thinfilm_bragg_bandwidth_propagate_f32,
    2,
    1,
    ["high", "low"],
    [],
    |v, u, r| Ok(uncertain::bragg_bandwidth_propagate(v, u, r).map(one))
);

fn bad_correlation<T: Float, const N: usize>(r: &[[T; N]; N]) -> Option<&'static str> {
    for (i, row) in r.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            let other = r.get(j).and_then(|q| q.get(i)).copied()?;
            if !x.is_finite() {
                return Some("is not finite");
            }
            if *x != other {
                return Some("is not symmetric");
            }
            if i == j && *x != T::ONE {
                return Some("diagonal is not 1");
            }
            if x.abs() > T::ONE {
                return Some("is not positive semidefinite");
            }
        }
    }
    None
}

/// First-order propagation of `ellipsometric_angles`: inputs `r_p.re`, `r_p.im`, `r_s.re`, `r_s.im`.
/// Delta wraps at the negative real axis of `r_p conj(r_s)`; an interval that reaches the wrap
/// makes delta unavailable (jump). Psi is smooth.
fn ellipsometric_angles_prop<T: Float>(
    v: [T; 4],
    u: [T; 4],
    r: Option<[[T; 4]; 4]>,
) -> Result<[Res<T, 4>; 2], UncertainError> {
    let [a, b, c, d] = v;
    let [psi, delta] = ricemath_thinfilm::ellipsometry::ellipsometric_angles(
        Complex::new(a, b),
        Complex::new(c, d),
    )?;
    if let Some(reason) = r.as_ref().and_then(bad_correlation) {
        return Err(UncertainError::BadCorrelation { reason });
    }
    let (a, b, c, d) = (a.to_f64(), b.to_f64(), c.to_f64(), d.to_f64());
    let mp = T::from_f64(a).hypot(T::from_f64(b)).to_f64();
    let ms = T::from_f64(c).hypot(T::from_f64(d)).to_f64();
    let mut r2 = mp * mp + ms * ms;
    if !(r2.is_finite() && r2 > 0.0) {
        r2 = 1.0;
    }
    let (mp2, ms2) = (mp * mp, ms * ms);
    let gpsi = [
        ms / r2 * a / mp,
        ms / r2 * b / mp,
        -mp / r2 * c / ms,
        -mp / r2 * d / ms,
    ];
    let gdel = [-b / mp2, a / mp2, d / ms2, -c / ms2];
    let sds = u.map(Float::to_f64);
    let sd_of = |g: &[f64; 4]| {
        let mut var = 0.0;
        for i in 0..4 {
            for j in 0..4 {
                let rho = match (&r, i == j) {
                    (_, true) => 1.0,
                    (Some(m), false) => m.get(i).and_then(|q| q.get(j)).map_or(0.0, |x| x.to_f64()),
                    (None, false) => 0.0,
                };
                var += g.get(i).copied().unwrap_or(0.0)
                    * g.get(j).copied().unwrap_or(0.0)
                    * rho
                    * sds.get(i).copied().unwrap_or(0.0)
                    * sds.get(j).copied().unwrap_or(0.0);
            }
        }
        T::from_f64(var.max(0.0)).sqrt()
    };
    let to_t = |g: [f64; 4]| g.map(T::from_f64);
    let p_psi = Propagated {
        output: uncertain::Uncertain {
            value: psi,
            std_dev: sd_of(&gpsi),
            warning: None,
        },
        gradient: to_t(gpsi),
    };
    let sd_delta = sd_of(&gdel);
    let wrap = core::f64::consts::PI - delta.to_f64().abs();
    let jump = u.iter().any(|x| *x > T::ZERO) && 2.0 * sd_delta.to_f64() >= wrap;
    let p_delta = if jump {
        Err(Unavailable {
            reason: "r_p conj(r_s) crosses the negative real axis within two standard deviations",
        })
    } else {
        Ok(Propagated {
            output: uncertain::Uncertain {
                value: delta,
                std_dev: sd_delta,
                warning: None,
            },
            gradient: to_t(gdel),
        })
    };
    Ok([Ok(p_psi), p_delta])
}
prop_export!(
    "Ellipsometric angles [psi, delta]; inputs r p (2), r s (2). Delta is unavailable at the phase wrap.",
    rm_thinfilm_ellipsometric_angles_propagate,
    rm_thinfilm_ellipsometric_angles_propagate_f32,
    4,
    2,
    ["r_p", "r_p", "r_s", "r_s"],
    [],
    |v, u, r| Ok(ellipsometric_angles_prop(v, u, r))
);

const ROUGH: [&str; 7] = [
    "incident",
    "incident",
    "transmitted",
    "transmitted",
    "tangential_index",
    "wavelength",
    "roughness",
];
prop_export!("Rough reflection [re, im]; inputs incident (2), transmitted (2), tangential index, wavelength, roughness.", rm_thinfilm_rough_reflection_propagate, rm_thinfilm_rough_reflection_propagate_f32, 7, 2, ROUGH, [polarization: i32], |v, u, r| Ok(uncertain::rough_reflection_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Debye-Waller reflection [re, im]; inputs as rough reflection.", rm_thinfilm_debye_waller_reflection_propagate, rm_thinfilm_debye_waller_reflection_propagate_f32, 7, 2, ROUGH, [polarization: i32], |v, u, r| Ok(uncertain::debye_waller_reflection_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Rough transmission [re, im]; inputs as rough reflection.", rm_thinfilm_rough_transmission_propagate, rm_thinfilm_rough_transmission_propagate_f32, 7, 2, ROUGH, [polarization: i32], |v, u, r| Ok(uncertain::rough_transmission_propagate(pol_of(polarization)?, v, u, r).map(cx)));
prop_export!("Rough interface reflectance; inputs as rough reflection.", rm_thinfilm_rough_interface_reflectance_propagate, rm_thinfilm_rough_interface_reflectance_propagate_f32, 7, 1, ROUGH, [polarization: i32], |v, u, r| Ok(uncertain::rough_interface_reflectance_propagate(pol_of(polarization)?, v, u, r).map(one)));
prop_export!(
    "Film phase thickness [re, im]; inputs ambient, film.index (2), film.thickness, wavelength, angle.",
    rm_thinfilm_film_phase_thickness_propagate,
    rm_thinfilm_film_phase_thickness_propagate_f32,
    6,
    2,
    ["ambient", "film", "film", "film", "wavelength", "angle"],
    [],
    |v, u, r| Ok(uncertain::film_phase_thickness_propagate(v, u, r).map(cx))
);
prop_export!("Film extremum wavelength; exact order, then inputs ambient, film index, thickness, angle.", rm_thinfilm_film_extremum_wavelength_propagate, rm_thinfilm_film_extremum_wavelength_propagate_f32, 4, 1, ["ambient", "film_index", "thickness", "angle"], [order: real], |v, u, r| Ok(uncertain::film_extremum_wavelength_propagate(v, u, order, r).map(one)));
prop_export!(
    "Film thickness from fringes; inputs ambient, film index, angle, wavelength 1, wavelength 2.",
    rm_thinfilm_film_thickness_from_fringes_propagate,
    rm_thinfilm_film_thickness_from_fringes_propagate_f32,
    5,
    1,
    [
        "ambient",
        "film_index",
        "angle",
        "wavelength_1",
        "wavelength_2"
    ],
    [],
    |v, u, r| Ok(uncertain::film_thickness_from_fringes_propagate(v, u, r).map(one))
);
prop_export!(
    "Ideal anti-reflection index; inputs ambient, substrate.",
    rm_thinfilm_ideal_ar_index_propagate,
    rm_thinfilm_ideal_ar_index_propagate_f32,
    2,
    1,
    ["ambient", "substrate"],
    [],
    |v, u, r| Ok(uncertain::ideal_ar_index_propagate(v, u, r).map(one))
);
prop_export!(
    "Quarter-wave AR reflectance; inputs ambient, film, substrate.",
    rm_thinfilm_quarter_wave_ar_reflectance_propagate,
    rm_thinfilm_quarter_wave_ar_reflectance_propagate_f32,
    3,
    1,
    ["ambient", "film", "substrate"],
    [],
    |v, u, r| Ok(uncertain::quarter_wave_ar_reflectance_propagate(v, u, r).map(one))
);
prop_export!(
    "V-coat thicknesses [outer, inner]; inputs ambient, outer, inner, substrate, wavelength.",
    rm_thinfilm_v_coat_thicknesses_propagate,
    rm_thinfilm_v_coat_thicknesses_propagate_f32,
    5,
    2,
    ["ambient", "outer", "inner", "substrate", "wavelength"],
    [],
    |v, u, r| Ok(uncertain::v_coat_thicknesses_propagate(v, u, r).map(|t| [t.outer, t.inner]))
);
prop_export!(
    "Rho from angles [re, im]; inputs psi, delta.",
    rm_thinfilm_rho_from_angles_propagate,
    rm_thinfilm_rho_from_angles_propagate_f32,
    2,
    2,
    ["psi", "delta"],
    [],
    |v, u, r| Ok(uncertain::rho_from_angles_propagate(v, u, r).map(cx))
);
prop_export!(
    "Ellipsometric n, s, c; inputs psi, delta.",
    rm_thinfilm_ellipsometric_nsc_propagate,
    rm_thinfilm_ellipsometric_nsc_propagate_f32,
    2,
    3,
    ["psi", "delta"],
    [],
    |v, u, r| Ok(uncertain::ellipsometric_nsc_propagate(v, u, r))
);
prop_export!(
    "Pseudo dielectric from angles [re, im]; inputs psi, delta, ambient, angle.",
    rm_thinfilm_pseudo_dielectric_from_angles_propagate,
    rm_thinfilm_pseudo_dielectric_from_angles_propagate_f32,
    4,
    2,
    ["psi", "delta", "ambient", "angle"],
    [],
    |v, u, r| Ok(uncertain::pseudo_dielectric_from_angles_propagate(v, u, r).map(cx))
);
prop_export!(
    "TIR phase shifts [s, p]; inputs incident, transmitted, angle.",
    rm_thinfilm_tir_phase_shifts_propagate,
    rm_thinfilm_tir_phase_shifts_propagate_f32,
    3,
    2,
    ["incident", "transmitted", "angle"],
    [],
    |v, u, r| Ok(uncertain::tir_phase_shifts_propagate(v, u, r).map(|p| [p.s, p.p]))
);
prop_export!(
    "TIR phase difference; inputs incident, transmitted, angle.",
    rm_thinfilm_tir_phase_difference_propagate,
    rm_thinfilm_tir_phase_difference_propagate_f32,
    3,
    1,
    ["incident", "transmitted", "angle"],
    [],
    |v, u, r| Ok(uncertain::tir_phase_difference_propagate(v, u, r).map(one))
);
prop_export!(
    "Penetration depth; inputs incident, transmitted, angle, wavelength.",
    rm_thinfilm_penetration_depth_propagate,
    rm_thinfilm_penetration_depth_propagate_f32,
    4,
    1,
    ["incident", "transmitted", "angle", "wavelength"],
    [],
    |v, u, r| Ok(uncertain::penetration_depth_propagate(v, u, r).map(one))
);
