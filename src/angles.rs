//! Angles of one interface between lossless media: the Brewster angle, the critical angle of
//! total internal reflection, and the angle of refraction (Snell's law).
//!
//! Model: real refractive indices `incident` (`n1`) and `transmitted` (`n2`); angles in radians
//! from the normal. Brewster: `atan(n2 / n1)`; critical: `asin(n2 / n1)` for `n2 < n1`;
//! refraction: `asin(n1 sin(angle) / n2)`.
//!
//! Inputs, checked first in the order of the arguments: `incident` and `transmitted` finite and
//! greater than 0; `angle` finite with `0 <= angle < pi/2`, else [`Error::InvalidInput`]
//! `"angle"`. [`Error::NoValue`] when `transmitted >= incident` (no total internal reflection)
//! or when `n1 sin(angle) / n2 > 1` (the incident ray is totally reflected).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). The `atan2` forms keep the accuracy near `pi/2`, where
//! `asin` of a value near 1 loses it:
//!
//! ```text
//! brewster:   transmitted.atan2(incident)
//! critical:   transmitted.atan2(((incident - transmitted) * (incident + transmitted)).sqrt())
//! refraction: s = (incident * angle.sin()) / transmitted;  NoValue when s > 1
//!             s.atan2(((T::ONE - s) * (T::ONE + s)).sqrt())
//! ```
//!
//! If the critical-angle gap overflows or underflows, divide its factors by `incident`
//! and use the normalized form instead:
//!
//! ```text
//! ratio = transmitted / incident
//! ratio.atan2((((incident - transmitted) / incident) * (1 + ratio)).sqrt())
//! ```

use crate::error::{Error, check_finite, check_positive, invalid, no_value, value};
use crate::float::Float;

/// `angle` is finite and `0 <= angle < pi/2`.
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    check_finite("angle", angle)?;
    if angle >= T::ZERO && angle < T::PI * T::HALF {
        Ok(())
    } else {
        Err(invalid("angle", "must be at least 0 and less than pi/2"))
    }
}

/// Tells you at which angle the light of one polarization (P) does not reflect at all from a
/// boundary. You need it to design a glass surface or a filter that passes one polarization.
///
/// The Brewster angle `atan(transmitted / incident)` of one interface, in radians from the
/// normal.
///
/// # Usage
///
/// Find the incidence angle where `p` reflection vanishes at a lossless interface.
/// Use [`critical_angle`] for the onset of total internal reflection instead.
/// `incident` and `transmitted` are dimensionless real indices, finite and greater than 0.
/// The result is in radians from the normal, in `(0, pi/2)`; do not interpret it as degrees.
/// Absorbing media require complex Fresnel coefficients rather than this lossless formula.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::brewster_angle;
/// // Equal indices: the Brewster angle is pi/4 (within 1e-15).
/// let theta = brewster_angle(1.0_f64, 1.0).unwrap();
/// assert!((theta - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`critical_angle`]: total internal reflection threshold.
/// - [`refraction_angle`]: transmitted ray direction.
///
/// # How it fits
///
/// Use [`critical_angle`] for the start of total internal reflection instead. Use
/// [`refraction_angle`] to find where the transmitted ray goes at the same boundary. The method is
/// explained in [Brewster's angle](https://en.wikipedia.org/wiki/Brewster%27s_angle).
///
/// # References
///
/// - Method: `docs/methods/angles.md#brewster_angle`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn brewster_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    value(transmitted.atan2(incident))
}

/// Tells you at which angle the light stays fully inside a dense material and does not come out.
/// You need it for prisms, fibres and light guides.
///
/// The critical angle of total internal reflection, `asin(transmitted / incident)`, in radians
/// from the normal.
///
/// # Usage
///
/// Find the onset of total internal reflection from a denser lossless medium.
/// Use [`refraction_angle`] for the transmitted ray at a specified incidence angle.
/// `incident` and `transmitted` are dimensionless real indices, finite and greater than 0;
/// `transmitted` must be less than `incident` for a critical angle to exist.
/// The result is in radians from the normal, in `(0, pi/2)`, not degrees.
/// Equal indices have no critical angle.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0. [`Error::NoValue`] when `transmitted >= incident` (the transmitted medium is
/// not rarer, so there is no total internal reflection) or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::critical_angle;
/// // n2 / n1 = 1/2: the critical angle is pi/6.
/// let theta = critical_angle(2.0_f64, 1.0).unwrap();
/// assert!((theta - core::f64::consts::PI / 6.0).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`brewster_angle`]: zero p reflection angle.
/// - [`refraction_angle`]: transmitted ray below the threshold.
///
/// # How it fits
///
/// Below this angle, [`refraction_angle`] gives the direction of the bent ray. Above it,
/// [`refraction_angle`] fails because the ray is totally reflected. Use [`brewster_angle`] for the
/// angle where P light does not reflect. The method is explained in [Total internal
/// reflection](https://en.wikipedia.org/wiki/Total_internal_reflection).
///
/// # References
///
/// - Method: `docs/methods/angles.md#critical_angle`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn critical_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    if transmitted >= incident {
        return Err(no_value("no total internal reflection"));
    }
    let gap = ((incident - transmitted) * (incident + transmitted)).sqrt();
    if gap.is_finite() && gap > T::ZERO {
        value(transmitted.atan2(gap))
    } else {
        let ratio = transmitted / incident;
        let scaled_gap = (((incident - transmitted) / incident) * (T::ONE + ratio)).sqrt();
        value(ratio.atan2(scaled_gap))
    }
}

/// Tells you in which direction the light goes after it crosses a boundary. You need it to follow a
/// ray through glass or water.
///
/// The angle of refraction `asin(n1 sin(angle) / n2)` of one interface, in radians from the
/// normal.
///
/// # Usage
///
/// Find the transmitted ray direction at a lossless interface using Snell's law.
/// Use [`critical_angle`] to find the limit beyond which no real transmitted ray exists.
/// `incident` and `transmitted` are dimensionless real indices, finite and greater than 0.
/// `angle` is finite in `[0, pi/2)` radians from the normal; the result is also in radians.
/// Do not pass degrees or expect a real angle under total internal reflection.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0; `"angle"` when the angle is not finite or is outside `[0, pi/2)`.
/// [`Error::NoValue`] when `s > 1` (total internal reflection) or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::refraction_angle;
/// // Normal incidence: the angle of refraction is 0.
/// let theta = refraction_angle(1.5_f64, 1.0, 0.0).unwrap();
/// assert_eq!(theta.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`critical_angle`]: total internal reflection threshold.
/// - [`brewster_angle`]: zero p reflection angle.
///
/// # How it fits
///
/// Call [`critical_angle`] first if you want to know where the bending stops. In a stack, the
/// tangential index `n sin(angle)` stays the same in every layer, and the stack functions use it
/// for you. The method is explained in [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law).
///
/// # References
///
/// - Method: `docs/methods/angles.md#refraction_angle`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn refraction_angle<T: Float>(incident: T, transmitted: T, angle: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    check_angle(angle)?;
    let s = (incident * angle.sin()) / transmitted;
    if s > T::ONE {
        return Err(no_value("total internal reflection"));
    }
    value(s.atan2(((T::ONE - s) * (T::ONE + s)).sqrt()))
}

/// Total-internal-reflection Fresnel phase shifts `[s, p]`, in radians.
///
/// The phases use the argument of `interface::fresnel_reflection` with the crate's p convention
/// (`r_p = -r_s` at normal incidence). Indices are finite and positive; angle is radians in
/// `[0, pi/2)`. The transmitted index must be less than the incident index and angle must exceed
/// the critical angle.
///
/// # Usage
///
/// Use when calculating Fresnel rhomb retardance or the phase of total reflection.
///
/// # Errors
///
/// Returns `InvalidInput` for invalid indices or angle, and `NoValue` if total internal
/// reflection does not occur or a result is nonfinite.
///
/// # See also
///
/// [`tir_phase_difference`] returns p minus s; [`penetration_depth`] returns evanescent depth.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::angles::tir_phase_shifts;
/// let [s, p] = tir_phase_shifts(1.5_f64, 1.0, 1.0).unwrap();
/// assert!(s < 0.0 && p < 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/angles.md#tir_phase_shifts`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn tir_phase_shifts<T: Float>(incident: T, transmitted: T, angle: T) -> Result<[T; 2], Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    check_angle(angle)?;
    if transmitted >= incident {
        return Err(no_value("no total internal reflection"));
    }
    let n = transmitted / incident;
    let sin = angle.sin();
    let cos = angle.cos();
    let w2 = sin * sin - n * n;
    if w2 <= T::ZERO {
        return Err(no_value("angle is not beyond the critical angle"));
    }
    let w = w2.sqrt();
    let s = -(w.atan2(cos) * T::TWO);
    let p = -(w.atan2(n * n * cos) * T::TWO);
    value(s)?;
    value(p)?;
    Ok([s, p])
}

/// Total-internal-reflection p-minus-s phase difference, in radians.
///
/// See [`tir_phase_shifts`] for phase convention and input domain.
///
/// # Usage
///
/// Use for retardance between p and s reflected fields.
///
/// # Errors
///
/// Returns the errors of [`tir_phase_shifts`].
///
/// # See also
///
/// [`tir_phase_shifts`] returns both phases.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::angles::tir_phase_difference;
/// let d = tir_phase_difference(1.5_f64, 1.0, 1.0).unwrap();
/// assert!(d.is_finite());
/// ```
///
/// # References
///
/// - Method: `docs/methods/angles.md#tir_phase_difference`.
pub fn tir_phase_difference<T: Float>(incident: T, transmitted: T, angle: T) -> Result<T, Error> {
    let [s, p] = tir_phase_shifts(incident, transmitted, angle)?;
    value(p - s)
}

/// Field 1/e penetration depth of the evanescent transmitted wave.
///
/// Indices are dimensionless, angle is radians, and wavelength and result use the same length
/// unit. Requires total internal reflection and positive finite wavelength.
///
/// # Usage
///
/// Use to estimate decay distance of the evanescent electric field.
///
/// # Errors
///
/// Returns `InvalidInput` for invalid inputs and `NoValue` when total internal reflection does
/// not occur or result is nonfinite.
///
/// # See also
///
/// [`tir_phase_shifts`] gives phase of reflected fields.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::angles::penetration_depth;
/// let d = penetration_depth(1.5_f64, 1.0, 1.0, 550.0).unwrap();
/// assert!(d > 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/angles.md#penetration_depth`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn penetration_depth<T: Float>(
    incident: T,
    transmitted: T,
    angle: T,
    wavelength: T,
) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    check_angle(angle)?;
    check_positive("wavelength", wavelength)?;
    if transmitted >= incident {
        return Err(no_value("no total internal reflection"));
    }
    let s = angle.sin();
    let gap = s * s - (transmitted / incident) * (transmitted / incident);
    if gap <= T::ZERO {
        return Err(no_value("angle is not beyond the critical angle"));
    }
    let denominator = T::TWO * T::PI * incident * gap.sqrt();
    value(wavelength / denominator)
}

// Uncertainty entry points share the plain module namespace.
pub use crate::uncertain::{
    brewster_angle_propagate, brewster_angle_u, critical_angle_propagate, critical_angle_u,
    penetration_depth_propagate, penetration_depth_u, refraction_angle_propagate,
    refraction_angle_u, tir_phase_difference_propagate, tir_phase_difference_u,
    tir_phase_shifts_propagate, tir_phase_shifts_u,
};

#[rustfmt::skip]
#[path = "generated/angles.rs"]
mod forms;
pub use forms::*;
