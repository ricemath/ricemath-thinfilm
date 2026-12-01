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
/// - [`critical_angle`](crate::critical_angle): total internal reflection threshold.
/// - [`refraction_angle`](crate::refraction_angle): transmitted ray direction.
pub fn brewster_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    value(transmitted.atan2(incident))
}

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
/// // n2 / n1 = 1/2: the critical angle is pi/6 (within 1e-12).
/// let theta = critical_angle(2.0_f64, 1.0).unwrap();
/// assert!((theta - core::f64::consts::PI / 6.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`brewster_angle`](crate::brewster_angle): zero p reflection angle.
/// - [`refraction_angle`](crate::refraction_angle): transmitted ray below the threshold.
pub fn critical_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    if transmitted >= incident {
        return Err(no_value("no total internal reflection"));
    }
    let gap = ((incident - transmitted) * (incident + transmitted)).sqrt();
    value(transmitted.atan2(gap))
}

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
/// - [`critical_angle`](crate::critical_angle): total internal reflection threshold.
/// - [`brewster_angle`](crate::brewster_angle): zero p reflection angle.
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
