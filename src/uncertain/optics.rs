//! Analytic derivatives of quarter-wave design and ellipsometry functions (forward mode, f64).
//! Nominal values always come from the plain functions; the dual type only gives slopes.
use super::film::{D, Z, seeds};
use super::{
    ComplexPropagated, ComplexUncertain, Field, Measured, Propagated, Unavailable, Uncertain,
    UncertainError, Warning, deviation, factor, output, unavailable, warn,
};
use crate::{Complex, Float};
use core::f64::consts::{FRAC_PI_2, PI};

impl<const N: usize> D<N> {
    fn scale(self, s: f64) -> Self {
        self.chain(self.v * s, s)
    }
    fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }
    fn tanh(self) -> Self {
        let t = libm::tanh(self.v);
        self.chain(t, 1.0 - t * t)
    }
    // atan2(self, x): self is the ordinate.
    fn atan2(self, x: Self) -> Self {
        let den = self.v * self.v + x.v * x.v;
        Self {
            v: libm::atan2(self.v, x.v),
            g: {
                let mut g = self.g;
                for (a, b) in g.iter_mut().zip(x.g) {
                    *a = (x.v * *a - self.v * b) / den;
                }
                g
            },
        }
    }
}

// Limits of the plain ranges: lower (open at 0) and an optional upper edge.
type Range<const N: usize> = ([bool; N], [Option<f64>; N]);
fn range_warn<T: Float, const N: usize>(
    v: [T; N],
    u: [T; N],
    names: [&'static str; N],
    range: Range<N>,
) -> Option<Warning> {
    let items = v.into_iter().zip(u).zip(range.0).zip(range.1).zip(names);
    for ((((x, sd), low), high), name) in items {
        let (x, sd) = (x.to_f64(), sd.to_f64());
        if sd > 0.0 && ((low && x - 2.0 * sd <= 0.0) || high.is_some_and(|h| x + 2.0 * sd >= h)) {
            return Some(warn(name));
        }
    }
    None
}
struct Run<T, const N: usize> {
    v: [T; N],
    u: [T; N],
    names: [&'static str; N],
    l: [[f64; N]; N],
    full: bool,
}
impl<T: Float, const N: usize> Run<T, N> {
    fn new(
        v: [T; N],
        u: [T; N],
        r: Option<[[T; N]; N]>,
        names: [&'static str; N],
        full: bool,
    ) -> Result<Self, UncertainError> {
        Ok(Self {
            v,
            u,
            names,
            l: factor(u, r, names)?,
            full,
        })
    }
    fn sd(&self, d: &D<N>) -> f64 {
        deviation(d.g, self.u, &self.l)
    }
    fn any_u(&self) -> bool {
        self.u.iter().any(|s| *s > T::ZERO)
    }
    fn range(&self, lo: [bool; N], hi: [Option<f64>; N]) -> Option<Warning> {
        range_warn(self.v, self.u, self.names, (lo, hi))
    }
    // True when d is within two standard deviations of zero.
    fn near_zero(&self, d: &D<N>) -> bool {
        self.any_u() && d.v.abs() <= 2.0 * self.sd(d)
    }
    fn real(
        &self,
        nominal: T,
        d: D<N>,
        w: Option<Warning>,
    ) -> Result<Propagated<T, N>, UncertainError> {
        Ok(output(
            nominal,
            d.g,
            self.u,
            &self.l,
            w,
            (self.full, self.names),
        )?)
    }
    fn complex(
        &self,
        nominal: Complex<T>,
        z: &Z<N>,
        w: Option<Warning>,
    ) -> Result<ComplexPropagated<T, N>, UncertainError> {
        let re = part(self.real(nominal.re, z.re, w))?;
        let im = part(self.real(nominal.im, z.im, w))?;
        if let (Err(a), Err(_)) = (re, im) {
            return Err(a.into());
        }
        Ok(ComplexPropagated { re, im })
    }
}
fn part<T, const N: usize>(
    x: Result<Propagated<T, N>, UncertainError>,
) -> Result<Result<Propagated<T, N>, Unavailable>, UncertainError> {
    match x {
        Ok(p) => Ok(Ok(p)),
        Err(UncertainError::Unavailable(a)) => Ok(Err(a)),
        Err(e) => Err(e),
    }
}
fn unc<T, const N: usize>(c: ComplexPropagated<T, N>) -> ComplexUncertain<T> {
    ComplexUncertain {
        re: c.re.map(|x| x.output),
        im: c.im.map(|x| x.output),
    }
}
fn vals<T: Float, const N: usize>(all: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (all.map(Measured::value), all.map(Measured::std_dev))
}

const QWT: [&str; 3] = ["index", "wavelength", "tangential_index"];
/// Uncertain form of [`crate::quarterwave::quarter_wave_thickness`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: index, wavelength, `tangential_index`.
/// A limit, or the edge where the index equals the tangential index, within two standard
/// deviations gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = quarter_wave_thickness_u(m(2.0_f64), m(550.0), m(0.0)).unwrap();
/// assert_eq!(r.value, 68.75);
/// ```
/// # See also
/// [`crate::quarterwave::quarter_wave_thickness`].
///
/// # References
///
/// Same method as `quarter_wave_thickness_propagate`.
pub fn quarter_wave_thickness_u<T: Float>(
    index: Measured<T>,
    wavelength: Measured<T>,
    tangential_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = vals([index, wavelength, tangential_index]);
    Ok(quarter_wave_thickness_propagate(v, u, None)?.output)
}
/// Lower-level form of [`quarter_wave_thickness_u`] with the full gradient.
/// # Usage
/// Order: index, wavelength, `tangential_index`. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = quarter_wave_thickness_propagate([2.0_f64, 550.0, 0.0], [0.01, 1.0, 0.0], None).unwrap();
/// assert!(r.gradient[0] < 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::quarter_wave_thickness`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#quarter_wave_thickness_propagate`.
pub fn quarter_wave_thickness_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [n, wl, xi] = values;
    let nominal = crate::quarterwave::quarter_wave_thickness(n, wl, xi)?;
    let run = Run::new(values, std_dev, correlation, QWT, true)?;
    let x = seeds(values);
    let gap = (x[0] - x[2]) * (x[0] + x[2]);
    let d = x[1] / gap.sqrt().scale(4.0);
    let w = run
        .range([true; 3], [None; 3])
        .or_else(|| run.near_zero(&gap).then(|| warn("tangential_index")));
    run.real(nominal, d, w)
}

const BRAGG: [&str; 4] = ["high", "low", "ambient", "substrate"];
/// Uncertain form of [`crate::quarterwave::bragg_reflectance`] with analytic derivatives.
/// # Usage
/// One measured number for each real input; the number of pairs stays an integer.
/// An index within two standard deviations of zero gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = bragg_reflectance_u(m(2.3_f64), m(1.45), 4, m(1.0), m(1.52)).unwrap();
/// assert!(r.value > 0.9);
/// ```
/// # See also
/// [`crate::quarterwave::bragg_reflectance`].
///
/// # References
///
/// Same method as `bragg_reflectance_propagate`.
pub fn bragg_reflectance_u<T: Float>(
    high: Measured<T>,
    low: Measured<T>,
    pairs: u32,
    ambient: Measured<T>,
    substrate: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = vals([high, low, ambient, substrate]);
    Ok(bragg_reflectance_propagate(pairs, v, u, None)?.output)
}
/// Lower-level form of [`bragg_reflectance_u`] with the full gradient.
/// # Usage
/// Order: high, low, ambient, substrate; `pairs` is exact and comes first. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = bragg_reflectance_propagate(4, [2.3_f64, 1.45, 1.0, 1.52], [0.01; 4], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::bragg_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#bragg_reflectance_propagate`.
pub fn bragg_reflectance_propagate<T: Float>(
    pairs: u32,
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [h, l, a, s] = values;
    let nominal = crate::quarterwave::bragg_reflectance(h, l, pairs, a, s)?;
    let run = Run::new(values, std_dev, correlation, BRAGG, true)?;
    let x = seeds(values);
    let d = if pairs == 0 {
        let q = (x[2] - x[3]) / (x[2] + x[3]);
        q * q
    } else {
        let g = (x[0] / x[1]).ln().scale(f64::from(pairs)) + (x[3] / x[2]).ln().scale(0.5);
        let t = g.tanh();
        t * t
    };
    run.real(nominal, d, run.range([true; 4], [None; 4]))
}

const AR: [&str; 2] = ["ambient", "substrate"];
/// Uncertain form of [`crate::quarterwave::ideal_ar_index`] with analytic derivatives.
/// # Usage
/// One measured index for each medium. An index within two standard deviations of zero gives
/// the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = ideal_ar_index_u(m(1.0_f64), m(2.25)).unwrap();
/// assert_eq!(r.value, 1.5);
/// ```
/// # See also
/// [`crate::quarterwave::ideal_ar_index`].
///
/// # References
///
/// Same method as `ideal_ar_index_propagate`.
pub fn ideal_ar_index_u<T: Float>(
    ambient: Measured<T>,
    substrate: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = vals([ambient, substrate]);
    Ok(ideal_ar_index_propagate(v, u, None)?.output)
}
/// Lower-level form of [`ideal_ar_index_u`] with the full gradient.
/// # Usage
/// Order: ambient, substrate. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = ideal_ar_index_propagate([1.0_f64, 2.25], [0.01; 2], None).unwrap();
/// assert!(r.gradient[1] > 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::ideal_ar_index`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#ideal_ar_index_propagate`.
pub fn ideal_ar_index_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let nominal = crate::quarterwave::ideal_ar_index(values[0], values[1])?;
    let run = Run::new(values, std_dev, correlation, AR, true)?;
    let x = seeds(values);
    run.real(
        nominal,
        x[0].sqrt() * x[1].sqrt(),
        run.range([true; 2], [None; 2]),
    )
}

const QAR: [&str; 3] = ["ambient", "film", "substrate"];
/// Uncertain form of [`crate::quarterwave::quarter_wave_ar_reflectance`] with analytic derivatives.
/// # Usage
/// One measured index for each of ambient, film and substrate. An index within two standard
/// deviations of zero gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = quarter_wave_ar_reflectance_u(m(1.0_f64), m(1.23), m(1.52)).unwrap();
/// assert!(r.value < 0.01);
/// ```
/// # See also
/// [`crate::quarterwave::quarter_wave_ar_reflectance`].
///
/// # References
///
/// Same method as `quarter_wave_ar_reflectance_propagate`.
pub fn quarter_wave_ar_reflectance_u<T: Float>(
    ambient: Measured<T>,
    film: Measured<T>,
    substrate: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = vals([ambient, film, substrate]);
    Ok(quarter_wave_ar_reflectance_propagate(v, u, None)?.output)
}
/// Lower-level form of [`quarter_wave_ar_reflectance_u`] with the full gradient.
/// # Usage
/// Order: ambient, film, substrate. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = quarter_wave_ar_reflectance_propagate([1.0_f64, 1.38, 1.52], [0.01; 3], None).unwrap();
/// assert!(r.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::quarter_wave_ar_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#quarter_wave_ar_reflectance_propagate`.
pub fn quarter_wave_ar_reflectance_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let nominal = crate::quarterwave::quarter_wave_ar_reflectance(values[0], values[1], values[2])?;
    let run = Run::new(values, std_dev, correlation, QAR, true)?;
    let x = seeds(values);
    let m = x[0].sqrt() * x[2].sqrt();
    let h = (m * m + x[1] * x[1]).sqrt();
    let r = ((m - x[1]) / h) * ((m + x[1]) / h);
    run.real(nominal, r * r, run.range([true; 3], [None; 3]))
}

const BW: [&str; 2] = ["high", "low"];
/// Uncertain form of [`crate::quarterwave::bragg_bandwidth`] with analytic derivatives.
/// # Usage
/// One measured index for each material. At equal indices the formula has a corner: within two
/// standard deviations of it the result has the `near_limit` warning and the larger of the
/// one-sided deviations.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = bragg_bandwidth_u(m(2.3_f64), m(1.45)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::bragg_bandwidth`].
///
/// # References
///
/// Same method as `bragg_bandwidth_propagate`.
pub fn bragg_bandwidth_u<T: Float>(
    high: Measured<T>,
    low: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = vals([high, low]);
    Ok(bragg_bandwidth_propagate(v, u, None)?.output)
}
/// Lower-level form of [`bragg_bandwidth_u`] with the full gradient.
/// # Usage
/// Order: high, low. At the corner the gradient is that of the side with the larger deviation.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = bragg_bandwidth_propagate([2.3_f64, 1.45], [0.01; 2], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
/// # See also
/// [`crate::quarterwave::bragg_bandwidth`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#bragg_bandwidth_propagate`.
pub fn bragg_bandwidth_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let nominal = crate::quarterwave::bragg_bandwidth(values[0], values[1])?;
    let run = Run::new(values, std_dev, correlation, BW, true)?;
    let x = seeds(values);
    let den = (x[0].sqrt() * x[1].sqrt()).scale(2.0);
    let diff = x[0] - x[1];
    let side = |sign: f64| diff.scale(sign).atan2(den).scale(4.0 / PI);
    let (pos, neg) = (side(1.0), side(-1.0));
    // A seam within two standard deviations of the difference: the larger side gives u (step 0).
    let near = diff.v.abs() <= 2.0 * run.sd(&diff);
    let chosen = if near {
        if run.sd(&neg) > run.sd(&pos) {
            neg
        } else {
            pos
        }
    } else if diff.v > 0.0 {
        pos
    } else {
        neg
    };
    let w = run
        .range([true; 2], [None; 2])
        .or_else(|| (near && run.any_u()).then(|| warn("high")));
    run.real(nominal, chosen, w)
}

const VC: [&str; 5] = ["ambient", "outer", "inner", "substrate", "wavelength"];
/// The two layer thicknesses of a V coating, each available on its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thicknesses<T> {
    /// Thickness of the outer layer.
    pub outer: Field<T>,
    /// Thickness of the inner layer.
    pub inner: Field<T>,
}
/// The two V-coat thicknesses with their full gradients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThicknessesPropagated<T> {
    /// Outer thickness and gradient.
    pub outer: Result<Propagated<T, 5>, Unavailable>,
    /// Inner thickness and gradient.
    pub inner: Result<Propagated<T, 5>, Unavailable>,
}
/// Uncertain form of [`crate::quarterwave::v_coat_thicknesses`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: ambient, outer, inner, substrate, wavelength.
/// A solution boundary within two standard deviations gives the `near_limit` warning. The
/// point where all four indices are equal has no single slope: within two standard deviations
/// of it, with an uncertain index, both outputs are unavailable and the call is an error.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, or when no output is available.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = v_coat_thicknesses_u(m(1.0_f64), m(1.7), m(2.1), m(1.52), m(550.0));
/// assert!(r.is_ok() || r.is_err());
/// ```
/// # See also
/// [`crate::quarterwave::v_coat_thicknesses`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#v_coat_thicknesses_u`.
pub fn v_coat_thicknesses_u<T: Float>(
    ambient: Measured<T>,
    outer: Measured<T>,
    inner: Measured<T>,
    substrate: Measured<T>,
    wavelength: Measured<T>,
) -> Result<Thicknesses<T>, UncertainError> {
    let (v, u) = vals([ambient, outer, inner, substrate, wavelength]);
    let r = v_coat_run(v, u, None, false)?;
    Ok(Thicknesses {
        outer: r.outer.map(|p| p.output),
        inner: r.inner.map(|p| p.output),
    })
}
/// Lower-level form of [`v_coat_thicknesses_u`] with the full gradients.
/// # Usage
/// Order: ambient, outer, inner, substrate, wavelength. The correlation is optional. At the
/// all-equal point the derivative depends on the direction, so both outputs are unavailable.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or when no output is available.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = v_coat_thicknesses_propagate([1.0_f64, 1.7, 2.1, 1.52, 550.0], [0.001; 5], None);
/// assert!(r.is_ok() || r.is_err());
/// ```
/// # See also
/// [`crate::quarterwave::v_coat_thicknesses`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#v_coat_thicknesses_propagate`.
pub fn v_coat_thicknesses_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<ThicknessesPropagated<T>, UncertainError> {
    v_coat_run(values, std_dev, correlation, true)
}
fn v_coat_run<T: Float>(
    values: [T; 5],
    u: [T; 5],
    r: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<ThicknessesPropagated<T>, UncertainError> {
    let [a0, o0, i0, s0, wl0] = values;
    let nominal = crate::quarterwave::v_coat_thicknesses(a0, o0, i0, s0, wl0)?;
    let run = Run::new(values, u, r, VC, full)?;
    let x = seeds(values);
    let x0 = x.first().copied().unwrap_or(D::c(f64::NAN));
    let uncertain_index = u.iter().take(4).any(|s| *s > T::ZERO);
    let equal4 = a0 == o0 && o0 == i0 && i0 == s0;
    let near_equal = uncertain_index
        && x.iter().skip(1).take(3).all(|xk| {
            let d = *xk - x0;
            d.v.abs() <= 2.0 * run.sd(&d)
        });
    if near_equal {
        return Err(unavailable(
            "ambient, outer, inner, substrate: equal point has no single slope",
        )
        .into());
    }
    let (t1, t2, w);
    if equal4 {
        let mut g1 = [f64::NAN; 5];
        let mut g2 = [f64::NAN; 5];
        g1[4] = 1.0 / (4.0 * o0.to_f64());
        g2[4] = 1.0 / (4.0 * i0.to_f64());
        t1 = D {
            v: nominal[0].to_f64(),
            g: g1,
        };
        t2 = D {
            v: nominal[1].to_f64(),
            g: g2,
        };
        w = None;
    } else {
        let sqrt_abs = |q: D<5>| if q.v < 0.0 { (-q).sqrt() } else { q.sqrt() };
        let m = x[0].sqrt() * x[3].sqrt();
        let (a, b, c) = (x[3] - x[0], x[2] - m, m - x[1]);
        let (p, q) = (x[1] * x[3].sqrt(), x[2] * x[0].sqrt());
        let e = p - q;
        let sa = sqrt_abs(a);
        let sb = sqrt_abs(b) * (x[2] + m).sqrt();
        let sc = sqrt_abs(c) * (m + x[1]).sqrt();
        let se = sqrt_abs(e) * (p + q).sqrt();
        let two_pi = D::c(2.0 * PI);
        let p1 = (x[1] * (sa * sb)).atan2(se * sc);
        let p2 = (x[2] * (sa * sc)).atan2(se * sb);
        t1 = p1 / (two_pi * x[1]) * x[4];
        t2 = p2 / (two_pi * x[2]) * x[4];
        w = run.range([true; 5], [None; 5]).or_else(|| {
            [
                (a, "substrate - ambient"),
                (b, "inner - sqrt(ambient substrate)"),
                (c, "sqrt(ambient substrate) - outer"),
                (e, "outer sqrt(substrate) - inner sqrt(ambient)"),
            ]
            .into_iter()
            .find_map(|(d, name)| run.near_zero(&d).then(|| warn(name)))
        });
    }
    let (outer, inner) = (
        part(run.real(nominal[0], t1, w))?,
        part(run.real(nominal[1], t2, w))?,
    );
    if let (Err(a), Err(_)) = (outer, inner) {
        return Err(a.into());
    }
    Ok(ThicknessesPropagated { outer, inner })
}

// Ellipsometry.
// eps = (1 + g^2 tan^2(angle)) (ambient sin(angle))^2 with g = (1 - rho)/(1 + rho).
fn eps_of<const N: usize>(rho: Z<N>, ambient: D<N>, angle: D<N>) -> Z<N> {
    let one = Z::one();
    let g = (one - rho) / (one + rho);
    let (s, c) = (angle.sin(), angle.cos());
    let st = s * ambient;
    let tan = s / c;
    (one + (g * g).scale(tan * tan)).scale(st * st)
}
fn rho_of<const N: usize>(psi: D<N>, delta: D<N>) -> Z<N> {
    let tan = psi.sin() / psi.cos();
    Z {
        re: tan * delta.cos(),
        im: tan * delta.sin(),
    }
}
fn z_near_zero<T: Float, const N: usize>(run: &Run<T, N>, z: &Z<N>) -> bool {
    run.any_u() && libm::hypot(z.re.v, z.im.v) <= 2.0 * libm::hypot(run.sd(&z.re), run.sd(&z.im))
}
const ANG: [&str; 2] = ["psi", "delta"];
/// Uncertain form of [`crate::ellipsometry::rho_from_angles`] with analytic derivatives.
/// # Usage
/// One measured angle in radians for each of psi and delta. Real and imaginary parts report
/// availability independently. A psi within two standard deviations of 0 or pi/2 gives the
/// `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = rho_from_angles_u(m(0.5_f64), m(1.0)).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::rho_from_angles`].
///
/// # References
///
/// Same method as `rho_from_angles_propagate`.
pub fn rho_from_angles_u<T: Float>(
    psi: Measured<T>,
    delta: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let (v, u) = vals([psi, delta]);
    Ok(unc(rho_from_angles_propagate(v, u, None)?))
}
/// Lower-level form of [`rho_from_angles_u`] with full gradients.
/// # Usage
/// Order: psi, delta. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = rho_from_angles_propagate([0.5_f64, 1.0], [0.01; 2], None).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::rho_from_angles`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#rho_from_angles_propagate`.
pub fn rho_from_angles_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<ComplexPropagated<T, 2>, UncertainError> {
    let nominal = crate::ellipsometry::rho_from_angles(values[0], values[1])?;
    let run = Run::new(values, std_dev, correlation, ANG, true)?;
    let x = seeds(values);
    let w = run.range([true, false], [Some(FRAC_PI_2), None]);
    run.complex(nominal, &rho_of(x[0], x[1]), w)
}

/// Uncertain form of [`crate::ellipsometry::ellipsometric_nsc`] with analytic derivatives.
/// # Usage
/// One measured angle in radians for each of psi and delta. The outputs N, S and C are
/// available independently. A psi within two standard deviations of 0 or pi/2 gives the
/// `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let [n, s, c] = ellipsometric_nsc_u(m(0.5_f64), m(1.0)).unwrap();
/// assert!(n.is_ok() && s.is_ok() && c.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::ellipsometric_nsc`].
///
/// # References
///
/// Same method as `ellipsometric_nsc_propagate`.
pub fn ellipsometric_nsc_u<T: Float>(
    psi: Measured<T>,
    delta: Measured<T>,
) -> Result<[Field<T>; 3], UncertainError> {
    let (v, u) = vals([psi, delta]);
    Ok(ellipsometric_nsc_propagate(v, u, None)?.map(|f| f.map(|p| p.output)))
}
/// Lower-level form of [`ellipsometric_nsc_u`] with full gradients.
/// # Usage
/// Order: psi, delta. The correlation is optional. The outputs are N, S, C.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let [n, _, _] = ellipsometric_nsc_propagate([0.5_f64, 1.0], [0.01; 2], None).unwrap();
/// assert!(n.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::ellipsometric_nsc`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#ellipsometric_nsc_propagate`.
pub fn ellipsometric_nsc_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 3], UncertainError> {
    let nominal = crate::ellipsometry::ellipsometric_nsc(values[0], values[1])?;
    let run = Run::new(values, std_dev, correlation, ANG, true)?;
    let x = seeds(values);
    let twice = x[0].scale(2.0);
    let (s, c) = (twice.sin(), twice.cos());
    let w = run.range([true, false], [Some(FRAC_PI_2), None]);
    let ds = [c, s * x[1].cos(), s * x[1].sin()];
    let mut out = [Err(unavailable("no output")); 3];
    for ((slot, nom), d) in out.iter_mut().zip(nominal).zip(ds) {
        *slot = part(run.real(nom, d, w))?;
    }
    if let [Err(a), Err(_), Err(_)] = out {
        return Err(a.into());
    }
    Ok(out)
}

const ELL: [&str; 4] = ["r_p.re", "r_p.im", "r_s.re", "r_s.im"];
/// Uncertain form of [`crate::ellipsometry::ellipsometric_angles`] with analytic derivatives.
/// # Usage
/// One measured number for each real part, in the order `r_p` (re, im), `r_s` (re, im). The
/// outputs are psi and delta. A coefficient magnitude within two standard deviations of 0 gives
/// the `near_limit` warning. Delta wraps at the negative real axis of `r_p conj(r_s)`; within two
/// standard deviations of that axis the output carries the `near_limit` warning and the
/// propagated value is not a linear interval across the wrap.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations. A zero coefficient gives `NoValue`.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, uncertain::*};
/// let m = Measured::exact;
/// let [psi, delta] = ellipsometric_angles_u(Complex::new_u(m(-0.2_f64), m(0.1)), Complex::new_u(m(-0.4), m(0.05))).unwrap();
/// assert!(psi.is_ok() && delta.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::ellipsometric_angles`].
///
/// # References
///
/// Same method as `ellipsometric_angles_propagate`.
pub fn ellipsometric_angles_u<T: Float>(
    r_p: Complex<Measured<T>>,
    r_s: Complex<Measured<T>>,
) -> Result<[Field<T>; 2], UncertainError> {
    let (v, u) = vals([r_p.re, r_p.im, r_s.re, r_s.im]);
    Ok(ellipsometric_angles_propagate(v, u, None)?.map(|f| f.map(|p| p.output)))
}
/// Lower-level form of [`ellipsometric_angles_u`] with full gradients.
/// # Usage
/// Order: `r_p` re, `r_p` im, `r_s` re, `r_s` im. The correlation is optional. The outputs are
/// psi, delta.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let [psi, _] = ellipsometric_angles_propagate([-0.2_f64, 0.1, -0.4, 0.05], [0.001; 4], None).unwrap();
/// assert!(psi.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::ellipsometric_angles`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#ellipsometric_angles_propagate`.
pub fn ellipsometric_angles_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<[Result<Propagated<T, 4>, Unavailable>; 2], UncertainError> {
    let nominal = crate::ellipsometry::ellipsometric_angles(
        Complex::new(values[0], values[1]),
        Complex::new(values[2], values[3]),
    )?;
    let run = Run::new(values, std_dev, correlation, ELL, true)?;
    let x = seeds(values);
    // |r_p|, |r_s| and the phase of r_p conj(r_s); the plain call normalises by |r_p| |r_s|,
    // which leaves the phase unchanged.
    let mp = (x[0] * x[0] + x[1] * x[1]).sqrt();
    let ms = (x[2] * x[2] + x[3] * x[3]).sqrt();
    let z_re = x[0] * x[2] + x[1] * x[3];
    let z_im = x[1] * x[2] - x[0] * x[3];
    let psi = mp.atan2(ms);
    let delta = z_im.atan2(z_re);
    let mut w_psi = None;
    if run.near_zero(&mp) {
        w_psi = Some(warn("r_p"));
    } else if run.near_zero(&ms) {
        w_psi = Some(warn("r_s"));
    }
    let w_delta = (z_re.v < 0.0 && run.near_zero(&z_im)).then(|| warn("delta"));
    let mut out = [Err(unavailable("no output")); 2];
    out[0] = part(run.real(nominal[0], psi, w_psi))?;
    out[1] = part(run.real(nominal[1], delta, w_delta))?;
    if let [Err(a), Err(_)] = out {
        return Err(a.into());
    }
    Ok(out)
}

const PD: [&str; 6] = ["r_p.re", "r_p.im", "r_s.re", "r_s.im", "ambient", "angle"];
/// Uncertain form of [`crate::ellipsometry::pseudo_dielectric`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: `r_p` (re, im), `r_s` (re, im), ambient, angle.
/// Within two standard deviations of a pole (`r_s` = 0 or `r_p` + `r_s` = 0) or of a limit the
/// result carries the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, uncertain::*};
/// let m = Measured::exact;
/// let r = pseudo_dielectric_u(Complex::new_u(m(-0.2_f64), m(0.1)), Complex::new_u(m(-0.4), m(0.05)), m(1.0), m(1.0)).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::pseudo_dielectric`].
///
/// # References
///
/// Same method as `pseudo_dielectric_propagate`.
pub fn pseudo_dielectric_u<T: Float>(
    r_p: Complex<Measured<T>>,
    r_s: Complex<Measured<T>>,
    ambient: Measured<T>,
    angle: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let (v, u) = vals([r_p.re, r_p.im, r_s.re, r_s.im, ambient, angle]);
    Ok(unc(pseudo_dielectric_propagate(v, u, None)?))
}
/// Lower-level form of [`pseudo_dielectric_u`] with full gradients.
/// # Usage
/// Order: `r_p.re`, `r_p.im`, `r_s.re`, `r_s.im`, ambient, angle. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = pseudo_dielectric_propagate([-0.2_f64, 0.1, -0.4, 0.05, 1.0, 1.0], [0.001; 6], None).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::pseudo_dielectric`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pseudo_dielectric_propagate`.
pub fn pseudo_dielectric_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<ComplexPropagated<T, 6>, UncertainError> {
    let [pr, pi, sr, si, a, ang] = values;
    let nominal =
        crate::ellipsometry::pseudo_dielectric(Complex::new(pr, pi), Complex::new(sr, si), a, ang)?;
    let run = Run::new(values, std_dev, correlation, PD, true)?;
    let x = seeds(values);
    let (rp, rs) = (Z { re: x[0], im: x[1] }, Z { re: x[2], im: x[3] });
    let eps = eps_of(rp / rs, x[4], x[5]);
    let w = run
        .range(
            [false, false, false, false, true, true],
            [None, None, None, None, None, Some(FRAC_PI_2)],
        )
        .or_else(|| z_near_zero(&run, &rs).then(|| warn("r_s")))
        .or_else(|| z_near_zero(&run, &(rp + rs)).then(|| warn("r_p")));
    run.complex(nominal, &eps, w)
}

const PDA: [&str; 4] = ["psi", "delta", "ambient", "angle"];
/// Uncertain form of [`crate::ellipsometry::pseudo_dielectric_from_angles`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: psi, delta, ambient, angle. Within two standard
/// deviations of the pole rho = -1 or of a limit the result carries the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = pseudo_dielectric_from_angles_u(m(0.5_f64), m(1.0), m(1.0), m(1.0)).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::pseudo_dielectric_from_angles`].
///
/// # References
///
/// Same method as `pseudo_dielectric_from_angles_propagate`.
pub fn pseudo_dielectric_from_angles_u<T: Float>(
    psi: Measured<T>,
    delta: Measured<T>,
    ambient: Measured<T>,
    angle: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let (v, u) = vals([psi, delta, ambient, angle]);
    Ok(unc(pseudo_dielectric_from_angles_propagate(v, u, None)?))
}
/// Lower-level form of [`pseudo_dielectric_from_angles_u`] with full gradients.
/// # Usage
/// Order: psi, delta, ambient, angle. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = pseudo_dielectric_from_angles_propagate([0.5_f64, 1.0, 1.0, 1.0], [0.001; 4], None).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::ellipsometry::pseudo_dielectric_from_angles`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pseudo_dielectric_from_angles_propagate`.
pub fn pseudo_dielectric_from_angles_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<ComplexPropagated<T, 4>, UncertainError> {
    let nominal = crate::ellipsometry::pseudo_dielectric_from_angles(
        values[0], values[1], values[2], values[3],
    )?;
    let run = Run::new(values, std_dev, correlation, PDA, true)?;
    let x = seeds(values);
    let rho = rho_of(x[0], x[1]);
    let eps = eps_of(rho, x[2], x[3]);
    let w = run
        .range(
            [true, false, true, true],
            [Some(FRAC_PI_2), None, None, Some(FRAC_PI_2)],
        )
        .or_else(|| z_near_zero(&run, &(Z::one() + rho)).then(|| warn("psi")));
    run.complex(nominal, &eps, w)
}
