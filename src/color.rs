//! Colour of a film: the CIE tristimulus values of a reflectance or transmittance spectrum with
//! caller weights, the chromaticity coordinates, and the CIELAB coordinates.
//!
//! Row `FILM-COLOR-TRISTIMULUS-AND-CIELAB`. Spec: `spec/color.yaml`.
//!
//! Signatures (kept exactly; the spec file holds the formula, the input rules, the citations
//! and the routes):
//!
//! ```text
//! pub fn tristimulus<T: Float>(spectrum: &[T], x_weights: &[T], y_weights: &[T], z_weights: &[T]) -> Result<[T; 3], Error>
//! pub fn chromaticity<T: Float>(xyz: [T; 3]) -> Result<[T; 2], Error>
//! pub fn cielab<T: Float>(xyz: [T; 3], white: [T; 3]) -> Result<[T; 3], Error>
//! ```
//!
//! Model: the crate holds no colour-matching table and no illuminant table (data of the CIE:
//! the caller gives them). The weights are the products of a colour-matching function, an
//! illuminant and the wavelength step at the sample wavelengths of `spectrum`:
//! `X = 100 sum(s_i x_i) / sum(y_i)` (so a perfect reflector has `Y = 100`), the same for `Y`
//! and `Z`. Chromaticity: `x = X / (X + Y + Z)`, `y = Y / (X + Y + Z)`. CIELAB with the white
//! point `white`: `L* = 116 f(Y/Yn) - 16`, `a* = 500 (f(X/Xn) - f(Y/Yn))`,
//! `b* = 200 (f(Y/Yn) - f(Z/Zn))`, `f(t) = cbrt(t)` for `t > (6/29)^3`, else
//! `t / (3 (6/29)^2) + 4/29`. Results in the order `[X, Y, Z]`, `[x, y]`, `[L*, a*, b*]`.
//!
//! Inputs, checked first in the order of the arguments: `spectrum` not empty with finite
//! values, else `Error::InvalidInput` `"spectrum"`; each weight slice of the same length as
//! `spectrum` with finite values, else its name; `xyz` finite (`chromaticity`) or finite and at
//! least 0 (`cielab`), else `"xyz"`; `white` finite and greater than 0, else `"white"` (write
//! these checks in this module). `Error::NoValue` when `sum(y_i) = 0`, when `X + Y + Z = 0`, or
//! for a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Constants by `T::from_f64`: `D3 = 216/24389`,
//! `KAPPA = 24389/27`, `C1 = 841/108`, `C2 = 4/29`:
//!
//! ```text
//! tristimulus: sx = sy = sz = w = 0; for each i in order: sx = sx + s_i * x_i;
//!              sy = sy + s_i * y_i;  sz = sz + s_i * z_i;  w = w + y_i
//!              k = T::from_f64(100.0) / w;  [sx * k, sy * k, sz * k]
//! chromaticity: sum = (X + Y) + Z;  [X / sum, Y / sum]
//! cielab: tx = X / Xn, ty = Y / Yn, tz = Z / Zn
//!         f(t) = t.cbrt() for t > D3, else t * C1 + C2
//!         diff(t1, t2) = (t1 - t2) * C1 when t1 <= D3 and t2 <= D3, else f(t1) - f(t2)
//!         L* = ty * KAPPA for ty <= D3, else 116 * ty.cbrt() - 16
//!         a* = 500 * diff(tx, ty);  b* = 200 * diff(ty, tz)
//! ```
//!
//! The linear-segment forms of `L*` and `diff` avoid the cancellation of `116 (t C1 + C2) - 16`
//! for a very dark colour (the fixture has `XYZ = 1e-30`).

use crate::error::{
    Error, check_finite, check_non_negative, check_positive, invalid, no_value, value,
};
use crate::float::Float;

// `Float` implements `Add` and not `AddAssign`.
fn add<T: Float>(left: T, right: T) -> T {
    left + right
}

fn finite<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
    for &v in values {
        check_finite(name, v)?;
    }
    Ok(())
}

fn same_len<T: Float>(name: &'static str, values: &[T], n: usize) -> Result<(), Error> {
    if values.len() == n {
        finite(name, values)
    } else {
        Err(invalid(name, "must have the same length as the spectrum"))
    }
}

/// CIE tristimulus values `[X, Y, Z]` of a reflectance or transmittance `spectrum`.
///
/// # Usage
///
/// Integrate a reflectance or transmittance spectrum into `[X, Y, Z]` with `Y = 100`
/// for a perfect reflector; use [`chromaticity`] for normalized colour coordinates afterward.
/// `spectrum` is nonempty, finite and dimensionless; all weight slices are finite and match
/// its length. Each weight is colour-matching value times illuminant times wavelength step;
/// the weight unit cancels. No sign or `[0, 1]` restriction is imposed on these inputs.
/// Supply weights at the spectrum's sample wavelengths; the crate supplies no CIE tables.
/// Do not omit the wavelength step for uneven sampling or use weights whose y sum is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"spectrum"` when the spectrum is empty or not finite; `"x_weights"`,
/// `"y_weights"` or `"z_weights"` for the first slice whose length differs or that is not finite.
/// [`Error::NoValue`] when `sum(y_i)` is 0, or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::tristimulus;
/// // Made-up weights, one sample: X = 50, Y = 100 and Z = 25 exactly.
/// let xyz = tristimulus(&[1.0_f64], &[2.0], &[4.0], &[1.0]).unwrap();
/// assert!((xyz[0] - 50.0).abs() < 1e-12 && (xyz[1] - 100.0).abs() < 1e-12);
/// assert!((xyz[2] - 25.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`chromaticity`](crate::chromaticity): normalize XYZ.
/// - [`cielab`](crate::cielab): convert XYZ relative to a white.
pub fn tristimulus<T: Float>(
    spectrum: &[T],
    x_weights: &[T],
    y_weights: &[T],
    z_weights: &[T],
) -> Result<[T; 3], Error> {
    if spectrum.is_empty() {
        return Err(invalid("spectrum", "must not be empty"));
    }
    finite("spectrum", spectrum)?;
    let n = spectrum.len();
    same_len("x_weights", x_weights, n)?;
    same_len("y_weights", y_weights, n)?;
    same_len("z_weights", z_weights, n)?;
    let (mut sx, mut sy, mut sz, mut w) = (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for (&sample, (&x, (&y, &z))) in spectrum
        .iter()
        .zip(x_weights.iter().zip(y_weights.iter().zip(z_weights)))
    {
        sx = add(sx, sample * x);
        sy = add(sy, sample * y);
        sz = add(sz, sample * z);
        w = add(w, y);
    }
    if w.abs() <= T::ZERO {
        return Err(no_value("the sum of the y weights is 0"));
    }
    let k = T::from_f64(100.0) / w;
    Ok([value(sx * k)?, value(sy * k)?, value(sz * k)?])
}

/// Chromaticity coordinates `[x, y]` of the tristimulus values `xyz`.
///
/// # Usage
///
/// Convert finite tristimulus values `[X, Y, Z]` to dimensionless `[x, y]`.
/// Use [`cielab`] when lightness and a reference white are needed.
/// The XYZ components share one scale; negative values are accepted, but the sum must
/// be nonzero. Nonnegative XYZ gives `x >= 0`, `y >= 0` and `x + y <= 1`.
/// Black (`[0, 0, 0]`) has no chromaticity; normalization discards brightness.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"xyz"` when a component is not finite. [`Error::NoValue`] when
/// `X + Y + Z` is 0, or a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::chromaticity;
/// // (3 + 1) + 0 = 4, so x = 0.75 and y = 0.25 exactly.
/// let xy = chromaticity([3.0_f64, 1.0, 0.0]).unwrap();
/// assert!((xy[0] - 0.75).abs() < 1e-15 && (xy[1] - 0.25).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`tristimulus`](crate::tristimulus): integrate a spectrum into XYZ.
/// - [`cielab`](crate::cielab): retain lightness relative to a white.
pub fn chromaticity<T: Float>(xyz: [T; 3]) -> Result<[T; 2], Error> {
    let [x, y, z] = xyz;
    check_finite("xyz", x)?;
    check_finite("xyz", y)?;
    check_finite("xyz", z)?;
    let sum = (x + y) + z;
    if sum.abs() <= T::ZERO {
        return Err(no_value("X + Y + Z is 0"));
    }
    Ok([value(x / sum)?, value(y / sum)?])
}

/// CIELAB coordinates `[L*, a*, b*]` of `xyz` relative to the white point `white`.
///
/// # Usage
///
/// Convert nonnegative, finite `[X, Y, Z]` to dimensionless `[L*, a*, b*]` relative
/// to `white = [Xn, Yn, Zn]`, whose components must be finite and greater than 0.
/// Use [`chromaticity`] when only normalized colour coordinates are needed.
/// XYZ and white must share a scale: [`tristimulus`] uses `Y = 100` for a perfect reflector.
/// Do not mix a white normalized to 1 with XYZ normalized to 100, or use a zero white.
/// Black XYZ is valid; the linear segment preserves very dark colours.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"xyz"` when a component is not finite or is negative; `"white"` when a
/// component is not finite or is not above 0 (`xyz` is checked first). [`Error::NoValue`] when a
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::cielab;
/// let white = [95.047_f64, 100.0, 108.883];
/// let lab = cielab(white, white).unwrap();
/// assert!((lab[0] - 100.0).abs() <= 1e-12);
/// assert!(lab[1].abs() <= 1e-12 && lab[2].abs() <= 1e-12);
/// ```
///
/// # See also
///
/// - [`tristimulus`](crate::tristimulus): integrate a spectrum into XYZ.
/// - [`chromaticity`](crate::chromaticity): normalize XYZ without a white.
pub fn cielab<T: Float>(xyz: [T; 3], white: [T; 3]) -> Result<[T; 3], Error> {
    let [x, y, z] = xyz;
    check_non_negative("xyz", x)?;
    check_non_negative("xyz", y)?;
    check_non_negative("xyz", z)?;
    let [xn, yn, zn] = white;
    check_positive("white", xn)?;
    check_positive("white", yn)?;
    check_positive("white", zn)?;
    let (tx, ty, tz) = (x / xn, y / yn, z / zn);
    let d3 = T::from_f64(216.0 / 24_389.0);
    let c1 = T::from_f64(841.0 / 108.0);
    let c2 = T::from_f64(4.0 / 29.0);
    let f = |t: T| if t > d3 { t.cbrt() } else { t * c1 + c2 };
    let diff = |t1: T, t2: T| {
        if t1 <= d3 && t2 <= d3 {
            (t1 - t2) * c1
        } else {
            f(t1) - f(t2)
        }
    };
    let l_star = if ty <= d3 {
        ty * T::from_f64(24_389.0 / 27.0)
    } else {
        T::from_f64(116.0) * ty.cbrt() - T::from_f64(16.0)
    };
    let a_star = T::from_f64(500.0) * diff(tx, ty);
    let b_star = T::from_f64(200.0) * diff(ty, tz);
    Ok([value(l_star)?, value(a_star)?, value(b_star)?])
}
