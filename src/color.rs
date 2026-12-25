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

/// Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know
/// what colour a coating has to the eye.
///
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
/// assert_eq!(xyz.map(f64::to_bits), [50.0_f64, 100.0, 25.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// - [`chromaticity`]: normalize XYZ.
/// - [`cielab`]: convert XYZ relative to a white.
///
/// # How it fits
///
/// Make the spectrum with [`stack_reflectance`](crate::stack::stack_reflectance) or
/// [`film_reflectance`](crate::film::film_reflectance) at many wavelengths. Then pass the result to
/// [`chromaticity`] for the colour apart from brightness, or to [`cielab`] for a perceptual colour.
/// The method is explained in [CIE 1931 color
/// space](https://en.wikipedia.org/wiki/CIE_1931_color_space).
///
/// # References
///
/// - Method: `docs/methods/color.md#tristimulus`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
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

/// Tells you the colour of a light apart from its brightness. You need it to place a colour on a
/// colour chart.
///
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
/// assert_eq!(xy.map(f64::to_bits), [0.75_f64, 0.25].map(f64::to_bits));
/// ```
///
/// # See also
///
/// - [`tristimulus`]: integrate a spectrum into XYZ.
/// - [`cielab`]: retain lightness relative to a white.
///
/// # How it fits
///
/// Take the XYZ values from [`tristimulus`]. Use [`cielab`] when you also need lightness and a
/// reference white. Use [`chromaticity_batch`](crate::batch::chromaticity_batch) for a long list of
/// colours. The method is explained in [Chromaticity](https://en.wikipedia.org/wiki/Chromaticity).
///
/// # References
///
/// - Method: `docs/methods/color.md#chromaticity`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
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

/// Tells you a colour in the CIELAB system, where the distance between two colours is close to what
/// the eye sees. You need it to say how much two coatings differ in colour.
///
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
/// assert_eq!(lab.map(f64::to_bits), [100.0_f64, 0.0, 0.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// - [`tristimulus`]: integrate a spectrum into XYZ.
/// - [`chromaticity`]: normalize XYZ without a white.
///
/// # How it fits
///
/// Take the XYZ values from [`tristimulus`]. To compare two colours, use [`delta_e76`] on two
/// CIELAB results. Use [`chromaticity`] when you do not need a reference white. The method is
/// explained in [CIELAB color space](https://en.wikipedia.org/wiki/CIELAB_color_space).
///
/// # References
///
/// - Method: `docs/methods/color.md#cielab`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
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

fn check_lab<T: Float>(name: &'static str, lab: [T; 3]) -> Result<(), Error> {
    for v in lab {
        check_finite(name, v)?;
    }
    Ok(())
}

/// The CIE tristimulus values `[X, Y, Z]` of the CIELAB coordinates `lab` for the white point `white`.
///
/// The inverse of [`cielab`]: `fy = (L* + 16) / 116`, `fx = fy + a* / 500`, `fz = fy - b* / 200`;
/// `finv(f) = f^3` for `f > 6/29`, else `3 (6/29)^2 (f - 4/29)`; `X = Xn finv(fx)`, and the same
/// for `Y` and `Z`. `lab` must be finite and `white` finite and above 0.
///
/// # Usage
/// Convert CIELAB coordinates back to XYZ using the original reference white.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lab"` when a coordinate is not finite; `"white"` when a component is
/// not finite or not above 0. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// let white = [95.047_f64, 100.0, 108.883];
/// let xyz = ricemath_thinfilm::color::xyz_from_cielab([100.0, 0.0, 0.0], white).unwrap();
/// assert!((xyz[1] - 100.0).abs() < 1e-9 && (xyz[0] - 95.047).abs() < 1e-9);
/// ```
///
/// # See also
/// [`cielab`].
///
/// # References
///
/// - Method: `docs/methods/color.md#xyz_from_cielab`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn xyz_from_cielab<T: Float>(lab: [T; 3], white: [T; 3]) -> Result<[T; 3], Error> {
    check_lab("lab", lab)?;
    for w in white {
        check_positive("white", w)?;
    }
    let [l, a, b] = lab;
    let fy = (l + T::from_f64(16.0)) / T::from_f64(116.0);
    let fx = fy + a / T::from_f64(500.0);
    let fz = fy - b / T::from_f64(200.0);
    let edge = T::from_f64(6.0 / 29.0);
    let c1 = T::from_f64(3.0 * (6.0 / 29.0) * (6.0 / 29.0));
    let c2 = T::from_f64(4.0 / 29.0);
    let inv = |f: T| if f > edge { f * f * f } else { c1 * (f - c2) };
    Ok([
        value(white[0] * inv(fx))?,
        value(white[1] * inv(fy))?,
        value(white[2] * inv(fz))?,
    ])
}

fn hue<T: Float>(b: T, a: T) -> T {
    let h = b.atan2(a);
    if h < T::ZERO { h + T::TWO * T::PI } else { h }
}

/// CIE `LCh` coordinates `[L*, C*, h]` of the CIELAB coordinates `lab`.
///
/// `C* = hypot(a*, b*)` and `h = atan2(b*, a*)` in radians in `[0, 2 pi)`; `h` is 0 for
/// `a* = b* = 0`. `lab` must be finite.
///
/// # Usage
/// Convert CIELAB to cylindrical coordinates with hue in radians.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lab"` when a coordinate is not finite. [`Error::NoValue`] when a
/// result is not finite.
///
/// # Examples
///
/// ```
/// let lch = ricemath_thinfilm::color::cielch([50.0_f64, 0.0, 3.0]).unwrap();
/// assert!((lch[1] - 3.0).abs() < 1e-12 && (lch[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
/// ```
///
/// # See also
/// [`cielab`].
///
/// # References
///
/// - Method: `docs/methods/color.md#cielch`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn cielch<T: Float>(lab: [T; 3]) -> Result<[T; 3], Error> {
    check_lab("lab", lab)?;
    let [l, a, b] = lab;
    Ok([value(l)?, value(a.hypot(b))?, value(hue(b, a))?])
}

/// The colour difference CIE 1976 `Delta E*ab` of two CIELAB colours: `hypot` of the differences.
///
/// `sqrt((L2 - L1)^2 + (a2 - a1)^2 + (b2 - b1)^2)`, as `hypot(hypot(dL, da), db)`. Symmetric, 0
/// for equal colours. Both inputs must be finite.
///
/// # Usage
/// Compare two CIELAB colours measured with the same reference white.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lab1"` or `"lab2"` (`lab1` first) when a coordinate is not finite.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// let d = ricemath_thinfilm::color::delta_e76([50.0_f64, 0.0, 0.0], [53.0, 4.0, 0.0]).unwrap();
/// assert!((d - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`delta_e2000`].
///
/// # References
///
/// - Method: `docs/methods/color.md#delta_e76`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn delta_e76<T: Float>(lab1: [T; 3], lab2: [T; 3]) -> Result<T, Error> {
    check_lab("lab1", lab1)?;
    check_lab("lab2", lab2)?;
    let (dl, da, db) = (lab2[0] - lab1[0], lab2[1] - lab1[1], lab2[2] - lab1[2]);
    value(dl.hypot(da).hypot(db))
}

fn pow7<T: Float>(x: T) -> T {
    let x2 = x * x;
    x2 * x2 * x2 * x
}

/// The colour difference CIEDE2000 of two CIELAB colours, with `kL = kC = kH = 1`.
///
/// The published equations: `G = (1 - sqrt(Cm^7 / (Cm^7 + 25^7))) / 2` with `Cm` the mean of the
/// two `C*ab`; `a' = (1 + G) a*`; `C'`, `h'` (radians in `[0, 2 pi)`, 0 when `a' = b* = 0`);
/// `dh'` is 0 when `C1' C2' = 0`, else `h2' - h1'` moved into `[-pi, pi]` by `2 pi`;
/// `dH' = 2 sqrt(C1' C2') sin(dh' / 2)`; the mean hue is `h1' + h2'` when `C1' C2' = 0`, else the
/// mean of the two, moved by `pi` when `|h1' - h2'| > pi`; then `T`, `dtheta`, `Rc`, `Sl`, `Sc`,
/// `Sh` and `Rt` as published. Symmetric; 0 for equal colours. Both inputs must be finite.
///
/// # Usage
/// Compare two CIELAB colours with perceptual weighting and a common reference white.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lab1"` or `"lab2"` (`lab1` first) when a coordinate is not finite.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// let d = ricemath_thinfilm::color::delta_e2000([50.0_f64, 2.6772, -79.7751], [50.0, 0.0, -82.7485])
///     .unwrap();
/// assert!((d - 2.0425).abs() < 1e-4);
/// ```
///
/// # See also
/// [`delta_e76`].
///
/// # References
///
/// - Method: `docs/methods/color.md#delta_e2000`.
/// - CIE, CIE 15, Colorimetry (a paid standard; the edition is not recorded); locator: missing; read: none; role: formula.
/// - Sharma, G.; Wu, W.; Dalal, E. N., The CIEDE2000 color-difference formula: Implementation notes, supplementary test data, and mathematical observations; locator: missing; read: none; role: see-also.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn delta_e2000<T: Float>(lab1: [T; 3], lab2: [T; 3]) -> Result<T, Error> {
    check_lab("lab1", lab1)?;
    check_lab("lab2", lab2)?;
    let two_pi = T::TWO * T::PI;
    let deg = T::from_f64(core::f64::consts::PI / 180.0);
    let p25 = T::from_f64(6_103_515_625.0); // 25^7
    let [l1, a1, b1] = lab1;
    let [l2, a2, b2] = lab2;
    let cm = (a1.hypot(b1) + a2.hypot(b2)) * T::HALF;
    let cm7 = pow7(cm);
    let g = (T::ONE - (cm7 / (cm7 + p25)).sqrt()) * T::HALF;
    let (ap1, ap2) = (a1 * (T::ONE + g), a2 * (T::ONE + g));
    let (c1, c2) = (ap1.hypot(b1), ap2.hypot(b2));
    let (h1, h2) = (hue(b1, ap1), hue(b2, ap2));
    let prod = c1 * c2;
    let zero = prod.abs() <= T::ZERO;
    let mut dh = h2 - h1;
    if dh > T::PI {
        dh = dh - two_pi;
    } else if dh < -T::PI {
        dh = dh + two_pi;
    }
    if zero {
        dh = T::ZERO;
    }
    let big_dh = T::TWO * prod.sqrt() * (dh * T::HALF).sin();
    let (dl, dc) = (l2 - l1, c2 - c1);
    let lm = (l1 + l2) * T::HALF;
    let cmp = (c1 + c2) * T::HALF;
    let hs = h1 + h2;
    let hm = if zero {
        hs
    } else if (h1 - h2).abs() <= T::PI {
        hs * T::HALF
    } else if hs < two_pi {
        (hs + two_pi) * T::HALF
    } else {
        (hs - two_pi) * T::HALF
    };
    let t = T::ONE - T::from_f64(0.17) * (hm - T::from_f64(30.0) * deg).cos()
        + T::from_f64(0.24) * (T::TWO * hm).cos()
        + T::from_f64(0.32) * (T::from_f64(3.0) * hm + T::from_f64(6.0) * deg).cos()
        - T::from_f64(0.20) * (T::from_f64(4.0) * hm - T::from_f64(63.0) * deg).cos();
    let z = (hm / deg - T::from_f64(275.0)) / T::from_f64(25.0);
    let dtheta = T::from_f64(30.0) * deg * (-(z * z)).exp();
    let cp7 = pow7(cmp);
    let rc = T::TWO * (cp7 / (cp7 + p25)).sqrt();
    let l50 = (lm - T::from_f64(50.0)) * (lm - T::from_f64(50.0));
    let sl = T::ONE + T::from_f64(0.015) * l50 / (T::from_f64(20.0) + l50).sqrt();
    let sc = T::ONE + T::from_f64(0.045) * cmp;
    let sh = T::ONE + T::from_f64(0.015) * cmp * t;
    let rt = -(T::TWO * dtheta).sin() * rc;
    let (x, y, w) = (dl / sl, dc / sc, big_dh / sh);
    let radicand = x * x + y * y + w * w + rt * y * w;
    let radicand = value(radicand)?;
    value(radicand.max(T::ZERO).sqrt())
}
