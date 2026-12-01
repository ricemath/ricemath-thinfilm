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
/// The formula is `transmitted.atan2(incident)`, equal to `atan(n2 / n1)`. At this angle the
/// reflectance of `p` polarization is 0. `incident` and `transmitted` are real refractive
/// indices (no unit) and must be finite and greater than 0. The result is in `(0, pi/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0. [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // Equal indices: the Brewster angle is pi/4 (within 1e-15).
/// let theta = ricemath_thinfilm::angles::brewster_angle(1.0_f64, 1.0).unwrap();
/// assert!((theta - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
/// ```
pub fn brewster_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error> {
    check_positive("incident", incident)?;
    check_positive("transmitted", transmitted)?;
    value(transmitted.atan2(incident))
}

/// The critical angle of total internal reflection, `asin(transmitted / incident)`, in radians
/// from the normal.
///
/// The formula is `transmitted.atan2(sqrt((n1 - n2) * (n1 + n2)))`, equal to `asin(n2 / n1)`
/// when `n2 < n1`. Above this angle a ray in the incident medium is totally reflected.
/// `incident` and `transmitted` are real refractive indices (no unit) and must be finite and
/// greater than 0. The result is in `(0, pi/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0. [`Error::NoValue`] when `transmitted >= incident` (the transmitted medium is
/// not rarer, so there is no total internal reflection) or the result is not finite.
///
/// # Example
///
/// ```
/// // n2 / n1 = 1/2: the critical angle is pi/6 (within 1e-12).
/// let theta = ricemath_thinfilm::angles::critical_angle(2.0_f64, 1.0).unwrap();
/// assert!((theta - core::f64::consts::PI / 6.0).abs() < 1e-12);
/// ```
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
/// With `s = (incident * sin(angle)) / transmitted`, the formula is
/// `s.atan2(sqrt((1 - s) * (1 + s)))`, equal to `asin(s)` when `s <= 1`. `incident` and
/// `transmitted` are real refractive indices (no unit). `angle` is the angle of incidence in
/// radians and must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"incident"` or `"transmitted"` when that index is not finite and
/// greater than 0; `"angle"` when the angle is not finite or is outside `[0, pi/2)`.
/// [`Error::NoValue`] when `s > 1` (total internal reflection) or the result is not finite.
///
/// # Example
///
/// ```
/// // Normal incidence: the angle of refraction is 0.
/// let theta = ricemath_thinfilm::angles::refraction_angle(1.5_f64, 1.0, 0.0).unwrap();
/// assert!(theta == 0.0);
/// ```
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
