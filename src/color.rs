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

/// True for `+0` and `-0` only. Ordered so it does not use float equality.
fn is_zero<T: Float>(v: T) -> bool {
    v.abs() <= T::ZERO
}

fn finite_slice<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
    for &v in values {
        check_finite(name, v)?;
    }
    Ok(())
}

fn check_weights<T: Float>(name: &'static str, weights: &[T], n: usize) -> Result<(), Error> {
    if weights.len() != n {
        return Err(invalid(name, "must have the same length as the spectrum"));
    }
    finite_slice(name, weights)
}

fn check_tristimulus<T: Float>(
    spectrum: &[T],
    x_weights: &[T],
    y_weights: &[T],
    z_weights: &[T],
) -> Result<(), Error> {
    if spectrum.is_empty() {
        return Err(invalid("spectrum", "must not be empty"));
    }
    finite_slice("spectrum", spectrum)?;
    let n = spectrum.len();
    check_weights("x_weights", x_weights, n)?;
    check_weights("y_weights", y_weights, n)?;
    check_weights("z_weights", z_weights, n)
}

fn check_xyz_finite<T: Float>(xyz: [T; 3]) -> Result<(), Error> {
    let [x, y, z] = xyz;
    check_finite("xyz", x)?;
    check_finite("xyz", y)?;
    check_finite("xyz", z)
}

fn check_xyz_non_negative<T: Float>(xyz: [T; 3]) -> Result<(), Error> {
    let [x, y, z] = xyz;
    check_non_negative("xyz", x)?;
    check_non_negative("xyz", y)?;
    check_non_negative("xyz", z)
}

fn check_white<T: Float>(white: [T; 3]) -> Result<(), Error> {
    let [x, y, z] = white;
    check_positive("white", x)?;
    check_positive("white", y)?;
    check_positive("white", z)
}

/// Sums in the module-doc order: `sx`, `sy`, `sz`, then `w = sum(y)`.
fn sums<T: Float>(spectrum: &[T], x_weights: &[T], y_weights: &[T], z_weights: &[T]) -> [T; 4] {
    let mut sx = T::ZERO;
    let mut sy = T::ZERO;
    let mut sz = T::ZERO;
    let mut w = T::ZERO;
    for (&sample, (&x, (&y, &z))) in spectrum
        .iter()
        .zip(x_weights.iter().zip(y_weights.iter().zip(z_weights)))
    {
        sx = sx + sample * x;
        sy = sy + sample * y;
        sz = sz + sample * z;
        w = w + y;
    }
    [sx, sy, sz, w]
}

fn lab_f<T: Float>(t: T, d3: T, c1: T, c2: T) -> T {
    if t > d3 { t.cbrt() } else { t * c1 + c2 }
}

/// Linear difference when both samples are in the segment, so the two offsets cancel.
fn lab_diff<T: Float>(t1: T, t2: T, d3: T, c1: T, c2: T) -> T {
    if t1 <= d3 && t2 <= d3 {
        (t1 - t2) * c1
    } else {
        lab_f(t1, d3, c1, c2) - lab_f(t2, d3, c1, c2)
    }
}

/// The CIE tristimulus values `[X, Y, Z]` of `spectrum` with caller weights.
///
/// `X = 100 * sum(s_i * x_i) / sum(y_i)`, and the same for `Y` and `Z` with `y_i` and `z_i`.
/// `spectrum` is a reflectance or a transmittance (dimensionless). Each weight is a
/// colour-matching value times an illuminant times the wavelength step; that unit cancels.
/// `X`, `Y` and `Z` are on the CIE scale: a perfect reflector (every sample 1) has `Y = 100`.
/// The crate holds no CIE table. The caller supplies the weights.
///
/// The slices are checked in argument order. `spectrum` must be non-empty and finite.
/// Each weight slice must have the same length and finite values.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"spectrum"` when the spectrum is empty or not finite;
/// `"x_weights"`, `"y_weights"` or `"z_weights"` when that slice differs in length or is not
/// finite (the first argument that fails). [`Error::NoValue`] when the sum of the `y` weights
/// is 0, or a result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::color::tristimulus;
/// // One sample and made-up weights (no CIE table): X = 50, Y = 100, Z = 25 exactly.
/// let xyz = tristimulus(&[1.0_f64], &[2.0], &[4.0], &[1.0]).unwrap();
/// assert!((xyz[0] - 50.0).abs() < 1e-12 && (xyz[1] - 100.0).abs() < 1e-12);
/// assert!((xyz[2] - 25.0).abs() < 1e-12);
/// ```
pub fn tristimulus<T: Float>(
    spectrum: &[T],
    x_weights: &[T],
    y_weights: &[T],
    z_weights: &[T],
) -> Result<[T; 3], Error> {
    check_tristimulus(spectrum, x_weights, y_weights, z_weights)?;
    let [sx, sy, sz, w] = sums(spectrum, x_weights, y_weights, z_weights);
    if is_zero(w) {
        return Err(no_value("the sum of the y weights is 0"));
    }
    let k = T::from_f64(100.0) / w;
    Ok([value(sx * k)?, value(sy * k)?, value(sz * k)?])
}

/// The chromaticity coordinates `[x, y]` of the tristimulus values `xyz`.
///
/// `x = X / ((X + Y) + Z)` and `y = Y / ((X + Y) + Z)`. Both are dimensionless. For
/// non-negative `X`, `Y` and `Z` that are not all 0, `x >= 0`, `y >= 0` and `x + y <= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"xyz"` when a component is not finite. [`Error::NoValue`] when
/// `X + Y + Z` is 0, or a result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::color::chromaticity;
/// // (3 + 1) + 0 = 4, so x = 0.75 and y = 0.25 exactly.
/// let xy = chromaticity([3.0_f64, 1.0, 0.0]).unwrap();
/// assert!((xy[0] - 0.75).abs() < 1e-15 && (xy[1] - 0.25).abs() < 1e-15);
/// ```
pub fn chromaticity<T: Float>(xyz: [T; 3]) -> Result<[T; 2], Error> {
    check_xyz_finite(xyz)?;
    let [x, y, z] = xyz;
    let sum = (x + y) + z;
    if is_zero(sum) {
        return Err(no_value("X + Y + Z is 0"));
    }
    Ok([value(x / sum)?, value(y / sum)?])
}

/// The CIELAB coordinates `[L*, a*, b*]` of `xyz` for the white point `white`.
///
/// `L* = 116 f(Y/Yn) - 16`, `a* = 500 (f(X/Xn) - f(Y/Yn))`, `b* = 200 (f(Y/Yn) - f(Z/Zn))`,
/// with `f(t) = cbrt(t)` when `t > (6/29)^3` and `f(t) = t / (3 (6/29)^2) + 4/29` otherwise.
/// On that linear segment the implementation uses `L* = (Y/Yn) * (24389/27)` and
/// `(t1 - t2) * (841/108)`, which equal the formulas above and do not cancel for a very dark
/// colour. `L*`, `a*` and `b*` are dimensionless. `L*` is 0 for black and 100 at the white
/// point. `xyz` and `white` are on the same CIE scale as [`tristimulus`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"xyz"` when a component is not finite or is negative; `"white"`
/// when a component is not finite or is not greater than 0 (xyz is checked first).
/// [`Error::NoValue`] when a result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::color::cielab;
/// let white = [95.047_f64, 100.0, 108.883];
/// let lab = cielab(white, white).unwrap();
/// assert!((lab[0] - 100.0).abs() <= 1e-12);
/// assert!(lab[1].abs() <= 1e-12 && lab[2].abs() <= 1e-12);
/// ```
pub fn cielab<T: Float>(xyz: [T; 3], white: [T; 3]) -> Result<[T; 3], Error> {
    check_xyz_non_negative(xyz)?;
    check_white(white)?;
    let [x, y, z] = xyz;
    let [xn, yn, zn] = white;
    let tx = x / xn;
    let ty = y / yn;
    let tz = z / zn;
    let d3 = T::from_f64(216.0 / 24_389.0);
    let kappa = T::from_f64(24_389.0 / 27.0);
    let c1 = T::from_f64(841.0 / 108.0);
    let c2 = T::from_f64(4.0 / 29.0);
    // `ty * KAPPA` equals `116 f(ty) - 16` on the linear segment, without the cancellation.
    let l_star = if ty <= d3 {
        ty * kappa
    } else {
        T::from_f64(116.0) * ty.cbrt() - T::from_f64(16.0)
    };
    let a_star = T::from_f64(500.0) * lab_diff(tx, ty, d3, c1, c2);
    let b_star = T::from_f64(200.0) * lab_diff(ty, tz, d3, c1, c2);
    Ok([value(l_star)?, value(a_star)?, value(b_star)?])
}
