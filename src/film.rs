//! One film on a substrate: the Airy formula of the amplitude coefficients, the reflectance
//! and the transmittance, for `s` and `p` polarization at any angle and for absorbing films and
//! substrates.
//!
//! Status: planned. Row `SINGLE-FILM-AIRY-FORMULA` writes this module and its test file
//! `tests/film.rs`, and sets `status: implemented` in `spec/film.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn film_reflection<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn film_transmission<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn film_reflectance<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! pub fn film_transmittance<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Model: the light comes from the lossless ambient medium (real index `ambient`) at the angle
//! of incidence `angle` (radians), passes the film (`Layer`: complex index and thickness) and
//! goes into the substrate (complex index, semi-infinite). The thickness and the wavelength (in
//! vacuum) are in the same length unit. Conventions of `crate::interface` (time factor
//! `exp(-i omega t)`, normal index `q`, the `p` convention). Airy formula:
//! `r = (r01 + r12 e^(2 i beta)) / (1 + r01 r12 e^(2 i beta))`,
//! `t = t01 t12 e^(i beta) / (1 + r01 r12 e^(2 i beta))`, `beta = 2 pi d q1 / lambda`;
//! `R = |r|^2`; `T = |t|^2 f_s / f_0` (the flux factors of `crate::interface`).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `ambient`
//! finite and greater than 0 (`check_positive`); `film`: its index valid (`check_index`) and its
//! thickness finite and at least 0, else `Error::InvalidInput` `"film"`; `substrate` valid
//! (`check_index`); `wavelength` finite and greater than 0; `angle` finite with
//! `0 <= angle < T::PI * T::HALF`, else `Error::InvalidInput` `"angle"` (write this check in
//! this module). A result that is not finite gives `Error::NoValue`
//! (`crate::error::value`, `value_complex`); the transmittance gives `Error::NoValue` as
//! `crate::interface::power_transmittance` does.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Use the crate-internal helpers `coefficients`, `q_of`
//! and `power_transmittance` of `crate::interface` and the operations of `Complex`:
//!
//! ```text
//! xi = ambient * angle.sin();  n0 = Complex::real(ambient)
//! (r01, t01) = coefficients(polarization, n0, film.index, xi)
//! (r12, t12) = coefficients(polarization, film.index, substrate, xi)
//! beta = q_of(film.index, xi).scale((T::PI * T::TWO) * (film.thickness / wavelength))
//! e1 = beta.cis();  e2 = e1 * e1
//! x = r12 * e2;  den = Complex::real(T::ONE) + r01 * x
//! r = (r01 + x) / den;  t = ((t01 * t12) * e1) / den
//! R = r.norm_sqr();  T = power_transmittance(polarization, t, n0, substrate, xi)
//! ```
//!
//! This form is stable for a thick absorbing film (`|e^(i beta)| <= 1`): the textbook
//! characteristic matrix holds `e^(-i beta)`, which overflows for a gold film of 100 um at
//! 550 nm (`f64`) and of 3 um (`f32`); the fixture has these rows.

use crate::error::{
    check_index, check_non_negative, check_positive, invalid, value, value_complex,
};
use crate::interface::{coefficients, power_transmittance, q_of};
use crate::{Complex, Error, Float, Layer, Polarization};

fn amplitudes<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<(Complex<T>, Complex<T>), Error> {
    check_positive("ambient", ambient)?;
    check_index("film", film.index)?;
    check_non_negative("film", film.thickness)?;
    check_index("substrate", substrate)?;
    check_positive("wavelength", wavelength)?;
    if !angle.is_finite() || angle < T::ZERO || angle >= T::PI * T::HALF {
        return Err(invalid("angle", "must be finite and in [0, pi/2)"));
    }
    let xi = ambient * angle.sin();
    let n0 = Complex::real(ambient);
    let (r01, t01) = coefficients(polarization, n0, film.index, xi);
    let (r12, t12) = coefficients(polarization, film.index, substrate, xi);
    let beta = q_of(film.index, xi).scale((T::PI * T::TWO) * (film.thickness / wavelength));
    let e1 = beta.cis();
    let e2 = e1 * e1;
    let x = r12 * e2;
    let den = Complex::real(T::ONE) + r01 * x;
    Ok(((r01 + x) / den, ((t01 * t12) * e1) / den))
}

/// The Airy reflection amplitude `r = (r01 + r12 exp(2 i beta)) / den`, where
/// `den = 1 + r01 r12 exp(2 i beta)` and `beta = 2 pi d q1 / wavelength`.
///
/// # Usage
///
/// Compute the complex reflection amplitude `r` of one coherent film.
/// Use [`film_reflectance`] for the flux fraction, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: `ambient` and `wavelength`
/// must be finite and positive; film and substrate indices have finite positive real
/// and nonnegative imaginary parts; film thickness is finite and nonnegative;
/// `angle` is finite in `[0, pi/2)`. [`Error::NoValue`] means a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_reflection;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let r = film_reflection(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((r.re + 0.2).abs() < 1e-15 && r.im.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_reflectance`](crate::film_reflectance): reflected flux fraction.
/// - [`film_transmission`](crate::film_transmission): transmitted amplitude.
/// - [`stack_reflection`](crate::stack_reflection): multiple coherent layers.
/// - [`slab_reflectance`](crate::slab_reflectance): incoherent bare slab.
pub fn film_reflection<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    let (r, _) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value_complex(r)
}

/// The Airy transmission amplitude `t = t01 t12 exp(i beta) / den`, with `beta`
/// and `den` as in [`film_reflection`]. Thickness and vacuum wavelength share a
/// length unit; indices are dimensionless and the incidence angle is in radians.
///
/// # Usage
///
/// Compute the complex transmission amplitude `t` of one coherent film.
/// Use [`film_transmittance`] for the flux fraction, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] when the amplitude is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_transmission;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let t = film_transmission(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((t.re - 0.8).abs() < 1e-15 && t.im.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_transmittance`](crate::film_transmittance): transmitted flux fraction.
/// - [`film_reflection`](crate::film_reflection): reflected amplitude.
/// - [`stack_transmission`](crate::stack_transmission): multiple coherent layers.
pub fn film_transmission<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    let (_, t) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value_complex(t)
}

/// The dimensionless film reflectance `R = |r|^2`, using [`film_reflection`].
/// Thickness and vacuum wavelength share a length unit; the angle is in radians.
///
/// # Usage
///
/// Compute the dimensionless reflected flux fraction `R` of one coherent film.
/// Use [`film_reflection`] for the complex amplitude, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] when the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_reflectance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let r = film_reflectance(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((r - 0.04).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_reflection`](crate::film_reflection): complex reflected amplitude.
/// - [`film_transmittance`](crate::film_transmittance): transmitted flux fraction.
/// - [`stack_reflectance`](crate::stack_reflectance): multiple coherent layers.
/// - [`slab_reflectance`](crate::slab_reflectance): incoherent bare slab.
pub fn film_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let (r, _) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value(r.norm_sqr())
}

/// The dimensionless film transmittance `T = |t|^2 f_s / f_0`, using the flux
/// factors of [`crate::interface`]. Thickness and vacuum wavelength share a length
/// unit; indices are dimensionless and the incidence angle is in radians.
///
/// # Usage
///
/// Compute the dimensionless transmitted flux fraction `T` of one coherent film.
/// Use [`film_transmission`] for the complex amplitude, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] for nonpositive incident energy flux or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_transmittance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let t = film_transmittance(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((t - 0.96).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_transmission`](crate::film_transmission): complex transmitted amplitude.
/// - [`film_reflectance`](crate::film_reflectance): reflected flux fraction.
/// - [`stack_transmittance`](crate::stack_transmittance): multiple coherent layers.
/// - [`slab_transmittance`](crate::slab_transmittance): incoherent bare slab.
pub fn film_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let (_, t) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    power_transmittance(
        polarization,
        t,
        Complex::real(ambient),
        substrate,
        ambient * angle.sin(),
    )
}
