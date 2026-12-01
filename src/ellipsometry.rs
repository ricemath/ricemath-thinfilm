//! Ellipsometry: the ellipsometric angles `psi` and `delta` of a pair of reflection
//! coefficients, and the pseudo dielectric function of the two-phase model.
//!
//! Model: `rho = r_p / r_s = tan(psi) e^(i delta)`; `psi` in `[0, pi/2]`, `delta` in
//! `[-pi, pi]` (the sign of a zero imaginary part chooses `-pi` or `pi`). The coefficients use
//! the `p` convention of [`crate::interface`] (`r_p = -r_s` at normal incidence). The pseudo
//! dielectric function inverts `rho` of one bare substrate in the ambient medium (real index
//! `ambient`) at the angle of incidence `angle`:
//! `<eps> = ambient^2 sin^2(angle) (1 + tan^2(angle) ((1 - rho) / (1 + rho))^2)`.
//! [`ellipsometric_angles`] returns `[psi, delta]` in radians.
//!
//! Inputs, checked first in the order of the arguments: `r_p` and `r_s` with finite parts, else
//! [`Error::InvalidInput`] with the name; `ambient` finite and greater than 0; `angle` finite
//! with `0 < angle < pi/2`, else `"angle"`. [`Error::NoValue`] when `r_p` or `r_s` is 0
//! ([`ellipsometric_angles`]), when `r_s` is 0 or `rho = -1` ([`pseudo_dielectric`]), or for a
//! result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! angles: mp = r_p.re.hypot(r_p.im);  ms = r_s.re.hypot(r_s.im);  NoValue when mp or ms is 0
//!         psi = mp.atan2(ms)
//!         up = Complex::new(r_p.re / mp, r_p.im / mp);  us = Complex::new(r_s.re / ms, r_s.im / ms)
//!         w = up * us.conj();  delta = w.im.atan2(w.re)
//! pseudo: rho = r_p / r_s;  g = (one - rho) / (one + rho)     (one = Complex::real(T::ONE))
//!         s = angle.sin();  c = angle.cos();  st = s * ambient;  tan = s / c
//!         eps = (one + (g * g).scale(tan * tan)).scale(st * st)
//! ```
//!
//! The textbook `atan(sqrt(re^2 + im^2) / ...)` loses `psi` when the squares underflow: the
//! fixture has `r_p = 1e-25` (`f32`) and `r_p = 1e-160` (`f64`).

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_positive, invalid, no_value, value, value_complex};
use crate::float::Float;

/// Both parts of a reflection coefficient are finite.
fn check_coefficient<T: Float>(name: &'static str, coefficient: Complex<T>) -> Result<(), Error> {
    check_finite(name, coefficient.re)?;
    check_finite(name, coefficient.im)
}

/// `angle` is finite and `0 < angle < pi/2`.
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    check_finite("angle", angle)?;
    if angle > T::ZERO && angle < T::PI * T::HALF {
        Ok(())
    } else {
        Err(invalid(
            "angle",
            "must be greater than 0 and less than pi/2",
        ))
    }
}

/// The ellipsometric angles `[psi, delta]` of the reflection coefficients `r_p` and `r_s`, in
/// radians.
///
/// `rho = r_p / r_s = tan(psi) e^(i delta)`, with `psi` in `[0, pi/2]` and `delta` in
/// `[-pi, pi]`. The sign of a zero imaginary part of `rho` chooses `delta = pi` or
/// `delta = -pi`. The coefficients use the `p` convention of [`crate::interface`]
/// (`r_p = -r_s` at normal incidence). `psi` is `atan2(|r_p|, |r_s|)` with the modulus from
/// `hypot`, and `delta` is the argument of the product of the two unit vectors.
///
/// Both parts of `r_p` and of `r_s` must be finite. A coefficient of modulus 0 has no angle.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r_p"` or `"r_s"` when a part of that coefficient is not finite.
/// [`Error::NoValue`] when `r_p` or `r_s` is 0, or when a result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::ellipsometry::ellipsometric_angles;
/// use ricemath_thinfilm::Complex;
/// // Equal coefficients: psi is pi/4 and delta is 0, within 1e-15.
/// let r = Complex::new(0.5_f64, -0.25);
/// let [psi, delta] = ellipsometric_angles(r, r).unwrap();
/// assert!((psi - core::f64::consts::FRAC_PI_4).abs() < 1e-15 && delta.abs() < 1e-15);
/// ```
pub fn ellipsometric_angles<T: Float>(r_p: Complex<T>, r_s: Complex<T>) -> Result<[T; 2], Error> {
    check_coefficient("r_p", r_p)?;
    check_coefficient("r_s", r_s)?;
    // Operation order of the module doc. `hypot` keeps `psi` when `re^2 + im^2` underflows.
    let mp = r_p.re.hypot(r_p.im);
    let ms = r_s.re.hypot(r_s.im);
    if mp == T::ZERO || ms == T::ZERO {
        return Err(no_value("a reflection coefficient is 0"));
    }
    let psi = mp.atan2(ms);
    let up = Complex::new(r_p.re / mp, r_p.im / mp);
    let us = Complex::new(r_s.re / ms, r_s.im / ms);
    let w = up * us.conj();
    let delta = w.im.atan2(w.re);
    Ok([value(psi)?, value(delta)?])
}

/// The pseudo dielectric function of the two-phase model.
///
/// For the reflection coefficients `r_p` and `r_s` measured in an ambient medium of real
/// refractive index `ambient`, at the angle of incidence `angle` (radians from the normal):
/// `<eps> = ambient^2 sin^2(angle) (1 + tan^2(angle) ((1 - rho) / (1 + rho))^2)`,
/// with `rho = r_p / r_s`. `<eps>` has no unit. For the coefficients of one bare substrate it
/// equals the dielectric function `N^2` of that substrate.
///
/// Both parts of `r_p` and of `r_s` must be finite. `ambient` must be finite and greater than 0.
/// `angle` must be finite and satisfy `0 < angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r_p"` or `"r_s"` when a part of that coefficient is not finite;
/// `"ambient"` when it is not finite and greater than 0; `"angle"` when it is not finite and
/// strictly between 0 and `pi/2`. [`Error::NoValue`] when `r_s` is 0, when `rho = -1`, or when
/// the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::ellipsometry::pseudo_dielectric;
/// use ricemath_thinfilm::Complex;
/// // rho = 0, ambient 1, angle pi/4: <eps> is 1 within 1e-15.
/// let eps = pseudo_dielectric(
///     Complex::new(0.0_f64, 0.0),
///     Complex::new(1.0, 0.0),
///     1.0,
///     core::f64::consts::FRAC_PI_4,
/// )
/// .unwrap();
/// assert!((eps.re - 1.0).abs() < 1e-15 && eps.im.abs() < 1e-15);
/// ```
pub fn pseudo_dielectric<T: Float>(
    r_p: Complex<T>,
    r_s: Complex<T>,
    ambient: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    check_coefficient("r_p", r_p)?;
    check_coefficient("r_s", r_s)?;
    check_positive("ambient", ambient)?;
    check_angle(angle)?;
    // Operation order of the module doc.
    let one = Complex::real(T::ONE);
    let rho = r_p / r_s;
    let g = (one - rho) / (one + rho);
    let s = angle.sin();
    let c = angle.cos();
    let st = s * ambient;
    let tan = s / c;
    let eps = (one + (g * g).scale(tan * tan)).scale(st * st);
    value_complex(eps)
}
