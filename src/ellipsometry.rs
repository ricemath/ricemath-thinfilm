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
use crate::stack::stack_reflection;
use crate::types::{Layer, Polarization};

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
/// # Usage
///
/// Convert complex reflection amplitudes to `[psi, delta]` in radians, with
/// `psi` in `[0, pi/2]` and `delta` in `[-pi, pi]` (the signed zero chooses the endpoint).
/// Use [`pseudo_dielectric`] to infer the two-phase dielectric function instead.
/// `r_p` and `r_s` are dimensionless with finite parts and nonzero modulus, using
/// this crate's polarization convention (`r_p = -r_s` at normal incidence).
/// Pass amplitudes, not reflectances; a zero coefficient has no defined phase.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r_p"` or `"r_s"` when a part of that coefficient is not finite.
/// [`Error::NoValue`] when `r_p` or `r_s` is 0, or when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::ellipsometric_angles;
/// use ricemath_thinfilm::Complex;
/// // Equal coefficients: psi is pi/4 and delta is 0, within 1e-15.
/// let r = Complex::new(0.5_f64, -0.25);
/// let [psi, delta] = ellipsometric_angles(r, r).unwrap();
/// assert!((psi - core::f64::consts::FRAC_PI_4).abs() < 1e-15 && delta.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`pseudo_dielectric`]: infer the two-phase dielectric function.
/// - [`film_reflection`](crate::film_reflection): compute one polarization amplitude.
/// - [`fresnel_reflection`](crate::fresnel_reflection): compute a bare-interface amplitude.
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
/// # Usage
///
/// Infer the dimensionless two-phase dielectric function from complex reflection
/// amplitudes; for a bare substrate this equals its `N^2`. Use [`ellipsometric_angles`]
/// for `[psi, delta]` instead. `r_p` and `r_s` have finite, dimensionless parts in
/// this crate's polarization convention; `r_s` must be nonzero and `r_p / r_s != -1`.
/// `ambient` is a finite positive real index; `angle` is finite in `(0, pi/2)` radians
/// from the normal. Normal incidence is excluded; pass amplitudes, not reflectances.
/// A coated sample gives a pseudo dielectric function, not necessarily a material's `N^2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r_p"` or `"r_s"` when a part of that coefficient is not finite;
/// `"ambient"` when it is not finite and greater than 0; `"angle"` when it is not finite and
/// strictly between 0 and `pi/2`. [`Error::NoValue`] when `r_s` is 0, when `rho = -1`, or when
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::pseudo_dielectric;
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
///
/// # See also
///
/// - [`ellipsometric_angles`]: report psi and delta.
/// - [`fresnel_reflection`](crate::fresnel_reflection): compute bare-substrate input amplitudes.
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

/// Ellipsometric angles `[psi, delta]` of a coherent layer stack, in radians.
/// # Usage
/// Pass a positive real ambient index, passive layer and substrate indices, thicknesses
/// and positive wavelength in one unit, and incidence angle in `[0, pi/2)` radians.
/// Uses the P and S amplitudes of [`stack_reflection`] with `rho = r_p / r_s`.
/// # Errors
/// Propagates [`stack_reflection`] input errors in argument order. [`Error::NoValue`]
/// when either reflection coefficient is zero or the angles have no finite value.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, ellipsometry::stack_ellipsometric_angles};
/// let angles = stack_ellipsometric_angles(1.0_f64, &[], Complex::real(1.5), 633.0, 0.7)?;
/// assert!(angles[0] > 0.0);
/// # Ok::<(), ricemath_thinfilm::Error>(())
/// ```
/// # See also
/// [`ellipsometric_angles`], [`ellipsometric_nsc`].
pub fn stack_ellipsometric_angles<T: Float>(
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<[T; 2], Error> {
    let rp = stack_reflection(
        Polarization::P,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
    )?;
    let rs = stack_reflection(
        Polarization::S,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
    )?;
    ellipsometric_angles(rp, rs)
}

/// Validate angle conversion inputs in argument order.
fn check_angles<T: Float>(psi: T, delta: T) -> Result<(), Error> {
    check_finite("psi", psi)?;
    if psi < T::ZERO || psi >= T::PI * T::HALF {
        return Err(invalid("psi", "must be in [0, pi/2)"));
    }
    check_finite("delta", delta)
}

/// Reflection ratio `rho = tan(psi) exp(i delta)`.
/// # Usage
/// Pass `psi` in `[0, pi/2)` and any finite `delta`, in radians.
/// Zero `psi` gives zero rho; its phase cannot be recovered.
/// # Errors
/// [`Error::InvalidInput`] `"psi"` outside its finite range, or `"delta"` when not finite.
/// [`Error::NoValue`] when the result is not finite.
/// # Examples
/// ```
/// use ricemath_thinfilm::ellipsometry::rho_from_angles;
/// assert!(rho_from_angles(0.5_f64, 0.0)?.re > 0.0);
/// # Ok::<(), ricemath_thinfilm::Error>(())
/// ```
/// # See also
/// [`ellipsometric_angles`], [`pseudo_dielectric_from_angles`].
pub fn rho_from_angles<T: Float>(psi: T, delta: T) -> Result<Complex<T>, Error> {
    check_angles(psi, delta)?;
    let tangent = psi.sin() / psi.cos();
    value_complex(Complex::new(tangent * delta.cos(), tangent * delta.sin()))
}

/// Normalized ellipsometric `[N, C, S]` values.
/// # Usage
/// Returns `[cos(2 psi), sin(2 psi) cos(delta), sin(2 psi) sin(delta)]`.
/// Pass `psi` in `[0, pi/2)` and finite `delta`, in radians. Some instruments flip S's sign.
/// # Errors
/// [`Error::InvalidInput`] `"psi"` outside its finite range, or `"delta"` when not finite.
/// # Examples
/// ```
/// use ricemath_thinfilm::ellipsometry::ellipsometric_nsc;
/// assert!(ellipsometric_nsc(0.5_f64, 0.0)?[1] > 0.0);
/// # Ok::<(), ricemath_thinfilm::Error>(())
/// ```
/// # See also
/// [`rho_from_angles`], [`stack_ellipsometric_angles`].
pub fn ellipsometric_nsc<T: Float>(psi: T, delta: T) -> Result<[T; 3], Error> {
    check_angles(psi, delta)?;
    let twice = T::TWO * psi;
    let sine = twice.sin();
    Ok([twice.cos(), sine * delta.cos(), sine * delta.sin()])
}

/// Two-phase pseudo dielectric function from measured angles.
/// # Usage
/// Pass `psi` in `[0, pi/2)`, finite `delta`, positive ambient index and
/// incidence angle in `(0, pi/2)`, all angles in radians. A bare substrate returns its index squared.
/// # Errors
/// Propagates [`rho_from_angles`] then [`pseudo_dielectric`] errors in argument order.
/// # Examples
/// ```
/// use ricemath_thinfilm::ellipsometry::pseudo_dielectric_from_angles;
/// assert!(pseudo_dielectric_from_angles(0.0_f64, 0.0, 1.0, 0.7)?.re > 0.0);
/// # Ok::<(), ricemath_thinfilm::Error>(())
/// ```
/// # See also
/// [`pseudo_dielectric`], [`rho_from_angles`].
pub fn pseudo_dielectric_from_angles<T: Float>(
    psi: T,
    delta: T,
    ambient: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    pseudo_dielectric(
        rho_from_angles(psi, delta)?,
        Complex::real(T::ONE),
        ambient,
        angle,
    )
}
