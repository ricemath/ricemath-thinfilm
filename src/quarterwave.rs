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

/// Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it
/// when you start a coating design.
///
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
///
/// # How it fits
///
/// Use it first, to get a starting thickness. Then check the design with
/// [`film_reflectance`](crate::film::film_reflectance) or
/// [`stack_reflectance`](crate::stack::stack_reflectance). For a mirror, continue with
/// [`bragg_reflectance`]. The method is explained in [Optical
/// coating](https://en.wikipedia.org/wiki/Optical_coating).
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#quarter_wave_thickness`.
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

/// Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to
/// decide how many layer pairs a mirror needs.
///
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
///
/// # How it fits
///
/// Use it to decide how many pairs a mirror needs. [`bragg_bandwidth`] tells you how wide the band
/// is. Check a full design, away from the design wavelength, with
/// [`stack_reflectance`](crate::stack::stack_reflectance). The method is explained in [Distributed
/// Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector).
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#bragg_reflectance`.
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
    if pairs == 0 {
        // No layers: their index ratio must not enter the calculation.
        let scale = ambient.max(substrate);
        let a = ambient / scale;
        let s = substrate / scale;
        let r = (a - s) / (a + s);
        return value(r * r);
    }
    let g =
        T::from_f64(f64::from(pairs)) * (high / low).ln() + T::HALF * (substrate / ambient).ln();
    let r = g.tanh();
    value(r * r)
}

/// The film index of an ideal single-layer antireflection coating at normal incidence:
/// `sqrt(ambient) sqrt(substrate)`.
///
/// The indices are real and have no unit. A quarter-wave film of this index does not reflect.
///
/// # Usage
/// Choose the film index for a lossless quarter-wave coating at normal incidence.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"` or `"substrate"` when that argument is not finite and
/// greater than 0. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::quarterwave::ideal_ar_index;
/// let n = ideal_ar_index(1.0_f64, 4.0).unwrap();
/// assert!((n - 2.0).abs() == 0.0);
/// ```
///
/// # See also
/// [`quarter_wave_thickness`].
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#ideal_ar_index`.
pub fn ideal_ar_index<T: Float>(ambient: T, substrate: T) -> Result<T, Error> {
    check_positive("ambient", ambient)?;
    check_positive("substrate", substrate)?;
    value(ambient.sqrt() * substrate.sqrt())
}

/// The reflectance of a quarter-wave film on a substrate at normal incidence, at the design
/// wavelength.
///
/// With `m = sqrt(ambient) sqrt(substrate)` and the film index `film`,
/// `R = ((m - film)(m + film) / (m^2 + film^2))^2`. The indices are real and have no unit.
///
/// # Usage
/// Evaluate a lossless coating at its quarter-wave design wavelength and normal incidence.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"film"` or `"substrate"` when that argument is not
/// finite and greater than 0. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::quarterwave::quarter_wave_ar_reflectance;
/// // The ideal film index 2 between 1 and 4: no reflection.
/// let r = quarter_wave_ar_reflectance(1.0_f64, 2.0, 4.0).unwrap();
/// assert!(r.abs() == 0.0);
/// ```
///
/// # See also
/// [`ideal_ar_index`].
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#quarter_wave_ar_reflectance`.
pub fn quarter_wave_ar_reflectance<T: Float>(
    ambient: T,
    film: T,
    substrate: T,
) -> Result<T, Error> {
    check_positive("ambient", ambient)?;
    check_positive("film", film)?;
    check_positive("substrate", substrate)?;
    let m = ambient.sqrt() * substrate.sqrt();
    let h = m.hypot(film);
    let r = ((m - film) / h) * ((m + film) / h);
    value(r * r)
}

/// The thicknesses `[d_outer, d_inner]` of a two-layer V-coat with zero reflectance at
/// `wavelength`, at normal incidence.
///
/// The layer `outer` is next to the ambient, the layer `inner` is next to the substrate. The
/// indices are real and have no unit. The thicknesses are in the unit of `wavelength`.
///
/// With the indices `n0` (ambient), `n1` (outer), `n2` (inner), `ns` (substrate) and the phases
/// `p_i = 2 pi n_i d_i / wavelength`, the characteristic matrix of a layer is
/// `[[cos p, -i sin p / n], [-i n sin p, cos p]]`. Zero reflectance is `n0 B = C` with
/// `[B, C] = M1 M2 [1, ns]`. With `t_i = tan p_i`, the real and imaginary parts are
///
/// ```text
/// t1 t2 (n1 ns / n2 - n0 n2 / n1) = ns - n0
/// t1 (n0 ns - n1^2) / n1 = t2 (n2^2 - n0 ns) / n2
/// ```
///
/// With `a = ns - n0`, `b = n2^2 - n0 ns`, `c = n0 ns - n1^2`, `e = n1^2 ns - n0 n2^2`:
///
/// ```text
/// tan^2 p1 = n1^2 a b / (e c)
/// tan^2 p2 = n2^2 a c / (e b)
/// ```
///
/// Both phases are in `(0, pi/2]` (`pi/2` when `e = 0`). Then both tangents are positive, so
/// `b / c > 0` and `a / e > 0` are necessary. A negative `tan^2` has no solution. Two positive
/// `tan^2` with `t1 t2 < 0` need one phase above `pi/2`: that is also [`Error::NoValue`]. An
/// example is a low index outside and a high index inside on glass.
/// When all four indices match, every phase is reflectionless; return two quarter waves.
///
/// # Usage
/// Design two lossless layers at normal incidence, in the wavelength length unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"outer"`, `"inner"`, `"substrate"` or `"wavelength"`
/// when that argument is not finite and greater than 0. [`Error::NoValue`] when no zero has
/// both phases in `(0, pi/2]` or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::quarterwave::v_coat_thicknesses;
/// let [outer, inner] = v_coat_thicknesses(1.0_f64, 2.2, 1.38, 4.0, 550.0).unwrap();
/// assert!(outer > 0.0 && inner > 0.0);
/// ```
///
/// # See also
/// [`quarter_wave_ar_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#v_coat_thicknesses`.
pub fn v_coat_thicknesses<T: Float>(
    ambient: T,
    outer: T,
    inner: T,
    substrate: T,
    wavelength: T,
) -> Result<[T; 2], Error> {
    check_positive("ambient", ambient)?;
    check_positive("outer", outer)?;
    check_positive("inner", inner)?;
    check_positive("substrate", substrate)?;
    check_positive("wavelength", wavelength)?;
    if ambient == outer && outer == inner && inner == substrate {
        // The general sign test divides out factors that vanish in this case.
        let thickness = value((wavelength * T::HALF) / outer * T::HALF)?;
        return Ok([thickness, thickness]);
    }
    let (root0, root_s) = (ambient.sqrt(), substrate.sqrt());
    let m = root0 * root_s;
    // The signs of a, b, c, e. The factored forms keep the digits of near-equal indices.
    let a = substrate - ambient;
    let b = inner - m;
    let c = m - outer;
    let e = outer * root_s - inner * root0;
    let zero = T::ZERO;
    let same_bc = (b > zero && c > zero) || (b < zero && c < zero);
    let opposite_ae = (a > zero && e < zero) || (a < zero && e > zero);
    if !same_bc || opposite_ae || a.abs() <= zero {
        return Err(no_value("no solution with both phases in (0, pi/2]"));
    }
    let sa = a.abs().sqrt();
    let sb = b.abs().sqrt() * (inner + m).sqrt();
    let sc = c.abs().sqrt() * (m + outer).sqrt();
    let se = e.abs().sqrt() * (outer * root_s + inner * root0).sqrt();
    let two_pi = T::TWO * T::from_f64(<f64 as Float>::PI);
    let p1 = (outer * (sa * sb)).atan2(se * sc);
    let p2 = (inner * (sa * sc)).atan2(se * sb);
    Ok([
        value(p1 / (two_pi * outer) * wavelength)?,
        value(p2 / (two_pi * inner) * wavelength)?,
    ])
}

/// Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to
/// choose the two materials for a mirror of a given width.
///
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
///
/// # How it fits
///
/// Use it with [`bragg_reflectance`] to choose the two materials and the number of pairs. To see
/// the real shape of the band, call [`stack_reflectance`](crate::stack::stack_reflectance) at many
/// wavelengths. The method is explained in [Distributed Bragg
/// reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector).
///
/// # References
///
/// - Method: `docs/methods/quarterwave.md#bragg_bandwidth`.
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

#[rustfmt::skip]
#[path = "generated/quarterwave.rs"]
mod forms;
pub use forms::*;
