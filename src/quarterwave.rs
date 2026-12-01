//! Quarter-wave design: the quarter-wave thickness of a layer, the reflectance of a quarter-wave
//! mirror (Bragg mirror) at its design wavelength, and the width of its high-reflectance band.
//!
//! Model: lossless media, real indices. The quarter-wave thickness of a layer of index `n` at the
//! tangential index `xi` (the wavelength and the thickness are in one length unit of the caller):
//! `d = lambda / (4 sqrt(n^2 - xi^2))`.
//!
//! A Bragg mirror `(H L)^pairs` stands between the ambient and the substrate, the high-index layer
//! next to the ambient, at normal incidence and at the design wavelength. Its reflectance is
//! `R = ((ambient - Y) / (ambient + Y))^2` with `Y = (high / low)^(2 pairs) substrate`.
//!
//! The full width of the high-reflectance band, in `g = lambda0 / lambda`, is
//! `(4 / pi) asin(|high - low| / (high + low))`.
//!
//! Inputs, checked first in the order of the arguments: `index`, `wavelength`, `high`, `low`,
//! `ambient` and `substrate` finite and greater than 0; `tangential_index` finite and at least 0.
//! [`Error::NoValue`] when `tangential_index >= index` (no propagating wave) or when a result is
//! not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured for
//! it, `tools/oracle/mirror.py`). The textbook power overflows for 2000 pairs, and the textbook
//! `asin` loses accuracy when `|high - low| / (high + low)` is near 1, so the code uses these
//! forms. `(ambient - Y) / (ambient + Y) = -tanh(ln(Y / ambient) / 2)`, and
//! `asin(x) = atan2(|high - low|, 2 sqrt(high) sqrt(low))` with `x = |high - low| / (high + low)`:
//!
//! ```text
//! quarter:   c = ((index - xi) * (index + xi)).sqrt();  wavelength / (c * (T::TWO * T::TWO))
//! bragg:     g = T::from_f64(f64::from(pairs)) * (high / low).ln()
//!                + T::HALF * (substrate / ambient).ln()
//!            r = g.tanh();  r * r
//! bandwidth: T::from_f64(4 / pi) * (high - low).abs().atan2(T::TWO * (high.sqrt() * low.sqrt()))
//! ```

use crate::error::{Error, check_non_negative, check_positive, no_value, value};
use crate::float::Float;

/// The quarter-wave thickness of a layer of refractive index `index` at wavelength `wavelength`
/// and tangential index `tangential_index`.
///
/// # Usage
///
/// Use this to size a lossless layer with quarter-wave optical thickness;
/// use [`bragg_reflectance`] for a complete mirror at its design wavelength.
/// `index` and `wavelength` must be finite and `> 0`; the index is dimensionless.
/// The returned thickness uses the same length unit as `wavelength`.
/// `tangential_index = n0 sin(theta0)` is dimensionless, finite and `>= 0`;
/// use 0 at normal incidence. Do not pass an angle in its place.
/// Require `tangential_index < index`: an evanescent wave has no quarter-wave thickness.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `index` or `wavelength` unless finite and `> 0`,
/// or for `tangential_index` unless finite and `>= 0`. [`Error::NoValue`] when
/// `tangential_index >= index` or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::quarter_wave_thickness;
/// // Glass at normal incidence, with wavelength and thickness in nm.
/// let d = quarter_wave_thickness(1.5_f64, 600.0, 0.0).unwrap();
/// assert_eq!(d.to_bits(), 100.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`bragg_reflectance`] gives mirror reflectance at the design wavelength;
/// [`bragg_bandwidth`] gives its relative band width;
/// [`crate::film_reflectance`] evaluates a film at a chosen wavelength and angle.
pub fn quarter_wave_thickness<T: Float>(
    index: T,
    wavelength: T,
    tangential_index: T,
) -> Result<T, Error> {
    check_positive("index", index)?;
    check_positive("wavelength", wavelength)?;
    check_non_negative("tangential_index", tangential_index)?;
    if tangential_index >= index {
        return Err(no_value("no propagating wave"));
    }
    let c = ((index - tangential_index) * (index + tangential_index)).sqrt();
    value(wavelength / (c * (T::TWO * T::TWO)))
}

/// The reflectance of a quarter-wave mirror `(high low)^pairs` at its design wavelength, between
/// the ambient index `ambient` and the substrate index `substrate`.
///
/// # Usage
///
/// Use this for a lossless quarter-wave mirror at normal incidence and its design
/// wavelength; use [`crate::stack_reflectance`] for other wavelengths or angles.
/// `high`, `low`, `ambient` and `substrate` are dimensionless, finite and `> 0`.
/// `pairs` is a `u32` count of high/low pairs, with the high-index layer next to
/// the ambient. Zero pairs gives the bare substrate; equal layer indices do too.
/// The dimensionless result is in `0..=1`. The `tanh` form avoids overflow of
/// the textbook power for large pair counts.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `high`, `low`, `ambient` or `substrate` unless finite
/// and `> 0`. [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::bragg_reflectance;
/// let r = bragg_reflectance(2.0_f64, 1.5, 5, 1.0, 1.5).unwrap();
/// let bare = bragg_reflectance(2.0_f64, 1.5, 0, 1.0, 1.5).unwrap();
/// assert!(r > bare && r <= 1.0);
/// ```
///
/// # See also
///
/// [`quarter_wave_thickness`] sizes each layer; [`bragg_bandwidth`] gives the relative
/// band width; [`crate::stack_reflectance`] evaluates an explicit layer slice.
pub fn bragg_reflectance<T: Float>(
    high: T,
    low: T,
    pairs: u32,
    ambient: T,
    substrate: T,
) -> Result<T, Error> {
    check_positive("high", high)?;
    check_positive("low", low)?;
    check_positive("ambient", ambient)?;
    check_positive("substrate", substrate)?;
    let g =
        T::from_f64(f64::from(pairs)) * (high / low).ln() + T::HALF * (substrate / ambient).ln();
    let r = g.tanh();
    value(r * r)
}

/// The full width of the high-reflectance band of a quarter-wave mirror, in `g = lambda0 / lambda`.
///
/// # Usage
///
/// Use this for the relative band width of a lossless quarter-wave mirror at normal
/// incidence; use [`bragg_reflectance`] for reflectance at its design wavelength.
/// `high` and `low` are dimensionless layer indices, both finite and `> 0`.
/// The result is dimensionless in `g = lambda0 / lambda`, not a width in nm.
/// Swapping the indices leaves the width unchanged; equal indices give 0.
/// The `atan2` form handles nearly equal indices and large index ratios.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `high` or `low` unless finite and `> 0`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::bragg_bandwidth;
/// let width = bragg_bandwidth(2.0_f64, 1.5).unwrap();
/// let reversed = bragg_bandwidth(1.5_f64, 2.0).unwrap();
/// assert!(width > 0.0);
/// assert_eq!(width.to_bits(), reversed.to_bits());
/// ```
///
/// # See also
///
/// [`bragg_reflectance`] gives reflectance at the design wavelength;
/// [`quarter_wave_thickness`] sizes a layer for that wavelength.
pub fn bragg_bandwidth<T: Float>(high: T, low: T) -> Result<T, Error> {
    check_positive("high", high)?;
    check_positive("low", low)?;
    value(
        T::from_f64(4.0 / <f64 as Float>::PI)
            * (high - low)
                .abs()
                .atan2(T::TWO * (high.sqrt() * low.sqrt())),
    )
}
