//! Analytic derivatives of film, incoherent and cascade functions (forward mode, f64).
//! Nominal values always come from the plain functions; the private dual type only gives slopes.
use super::{
    ComplexPropagated, ComplexUncertain, Measured, Propagated, Uncertain, UncertainError, Warning,
    deviation, factor, limits, output, unavailable, warn,
};
use crate::{Complex, Float, Layer, Polarization};
use core::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub(super) struct D<const N: usize> {
    pub(super) v: f64,
    pub(super) g: [f64; N],
}
impl<const N: usize> D<N> {
    pub(super) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    pub(super) fn var(i: usize, v: f64) -> Self {
        Self {
            v,
            g: core::array::from_fn(|k| if k == i { 1.0 } else { 0.0 }),
        }
    }
    pub(super) fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: self.g.map(|x| x * slope),
        }
    }
    pub(super) fn exp(self) -> Self {
        let e = libm::exp(self.v);
        self.chain(e, e)
    }
    pub(super) fn sin(self) -> Self {
        self.chain(libm::sin(self.v), libm::cos(self.v))
    }
    pub(super) fn cos(self) -> Self {
        self.chain(libm::cos(self.v), -libm::sin(self.v))
    }
    pub(super) fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.chain(s, 0.5 / s)
    }
}
// Element-wise combination of two gradients.
fn zip<const N: usize>(a: [f64; N], b: [f64; N], f: impl Fn(f64, f64) -> f64) -> [f64; N] {
    let mut g = a;
    for (x, y) in g.iter_mut().zip(b) {
        *x = f(*x, y);
    }
    g
}
// Product rule, same operations and order as before.
fn mul_slope<const N: usize>(a: D<N>, o: D<N>) -> [f64; N] {
    let mut g = a.g;
    for (x, y) in g.iter_mut().zip(o.g) {
        *x = *x * o.v + a.v * y;
    }
    g
}
// Quotient rule, same operations and order as before.
fn div_slope<const N: usize>(a: D<N>, o: D<N>) -> [f64; N] {
    let mut g = a.g;
    for (x, y) in g.iter_mut().zip(o.g) {
        *x = (*x - a.v / o.v * y) / o.v;
    }
    g
}
impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            g: zip(self.g, o.g, |a, b| a + b),
        }
    }
}
impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            g: zip(self.g, o.g, |a, b| a - b),
        }
    }
}
impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            g: mul_slope(self, o),
        }
    }
}
impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        Self {
            v: self.v / o.v,
            g: div_slope(self, o),
        }
    }
}
impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: self.g.map(|x| -x),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Z<const N: usize> {
    pub(super) re: D<N>,
    pub(super) im: D<N>,
}
impl<const N: usize> Z<N> {
    pub(super) fn real(re: D<N>) -> Self {
        Self { re, im: D::c(0.0) }
    }
    pub(super) fn one() -> Self {
        Self::real(D::c(1.0))
    }
    pub(super) fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }
    pub(super) fn scale(self, s: D<N>) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }
    pub(super) fn norm_sqr(self) -> D<N> {
        self.re * self.re + self.im * self.im
    }
    pub(super) fn cis(self) -> Self {
        let m = (-self.im).exp();
        Self {
            re: m * self.re.cos(),
            im: m * self.re.sin(),
        }
    }
}
impl<const N: usize> Add for Z<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            re: self.re + o.re,
            im: self.im + o.im,
        }
    }
}
impl<const N: usize> Sub for Z<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            re: self.re - o.re,
            im: self.im - o.im,
        }
    }
}
impl<const N: usize> Mul for Z<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }
}
impl<const N: usize> Div for Z<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let n = self * o.conj();
        let d = o.norm_sqr();
        Self {
            re: n.re / d,
            im: n.im / d,
        }
    }
}

// q = sqrt(n^2 - xi^2): the value has the branch of the plain function, the slope is dz / (2 q).
pub(super) fn qz<const N: usize>(n: Z<N>, xi: D<N>) -> Z<N> {
    let q = crate::interface::q_of(Complex::new(n.re.v, n.im.v), xi.v);
    let z = n * n - Z::real(xi * xi);
    let mut out = Z {
        re: D::c(q.re),
        im: D::c(q.im),
    };
    let slopes = z.re.g.into_iter().zip(z.im.g);
    for ((re, im), (o_re, o_im)) in slopes.zip(out.re.g.iter_mut().zip(out.im.g.iter_mut())) {
        let s = Complex::new(re, im) / q.scale(2.0);
        *o_re = s.re;
        *o_im = s.im;
    }
    out
}
fn coeffs<const N: usize>(p: Polarization, ni: Z<N>, nt: Z<N>, xi: D<N>) -> (Z<N>, Z<N>) {
    let qi = qz(ni, xi);
    let qt = qz(nt, xi);
    let two = D::c(2.0);
    match p {
        Polarization::S => {
            let den = qi + qt;
            ((qi - qt) / den, qi.scale(two) / den)
        }
        Polarization::P => {
            let u = nt * nt * qi;
            let w = ni * ni * qt;
            let den = u + w;
            ((u - w) / den, (ni * nt * qi).scale(two) / den)
        }
    }
}
fn flux<const N: usize>(p: Polarization, n: Z<N>, q: Z<N>) -> D<N> {
    match p {
        Polarization::S => q.re,
        Polarization::P => ((n * q.conj()) / n.conj()).re,
    }
}
fn power<const N: usize>(p: Polarization, t: Z<N>, ni: Z<N>, nt: Z<N>, xi: D<N>) -> D<N> {
    t.norm_sqr() * (flux(p, nt, qz(nt, xi)) / flux(p, ni, qz(ni, xi)))
}
// The Airy amplitudes (r, t) of the film; also gives the ambient index, beta and xi.
// x holds ambient, film.re, film.im, thickness, then the substrate, wavelength and angle last.
fn airy<const N: usize>(p: Polarization, x: &[D<N>; N], sub: Z<N>) -> (Z<N>, Z<N>, Z<N>, D<N>) {
    // N is at least 6 here; NaN would show a broken layout instead of hiding it.
    let nan = D::c(f64::NAN);
    let mut head = x.iter().copied();
    let mut next = || head.next().unwrap_or(nan);
    let (ambient, film_re, film_im, d) = (next(), next(), next(), next());
    let film = Z {
        re: film_re,
        im: film_im,
    };
    let wl = x.iter().nth_back(1).copied().unwrap_or(nan);
    let angle = x.last().copied().unwrap_or(nan);
    let xi = ambient * angle.sin();
    let n0 = Z::real(ambient);
    let (r01, t01) = coeffs(p, n0, film, xi);
    let (r12, t12) = coeffs(p, film, sub, xi);
    let beta = qz(film, xi).scale(D::c(2.0 * core::f64::consts::PI) * (d / wl));
    let e1 = beta.cis();
    let x2 = r12 * (e1 * e1);
    let den = Z::one() + r01 * x2;
    ((r01 + x2) / den, ((t01 * t12) * e1) / den, n0, xi)
}
pub(super) fn seeds<T: Float, const N: usize>(v: [T; N]) -> [D<N>; N] {
    {
        let mut i = 0;
        v.map(|x| {
            let d = D::var(i, x.to_f64());
            i += 1;
            d
        })
    }
}
fn unit_warn<T: Float, const N: usize>(
    v: [T; N],
    u: [T; N],
    names: [&'static str; N],
) -> Option<Warning> {
    for ((x, sd), name) in v.into_iter().zip(u).zip(names) {
        if sd > T::ZERO && x.to_f64() + 2.0 * sd.to_f64() >= 1.0 {
            return Some(warn(name));
        }
    }
    None
}

struct Ctx<T, const N: usize> {
    v: [T; N],
    u: [T; N],
    r: Option<[[T; N]; N]>,
    names: [&'static str; N],
    angle: Option<usize>,
    full: bool,
    unit: bool,
}
impl<T: Float, const N: usize> Ctx<T, N> {
    fn real(
        &self,
        nominal: T,
        d: D<N>,
        extra: Option<Warning>,
    ) -> Result<Propagated<T, N>, UncertainError> {
        let l = factor(self.u, self.r, self.names)?;
        let mut w = limits(self.v, self.u, self.names, self.angle);
        if w.is_none() && self.unit {
            w = unit_warn(self.v, self.u, self.names);
        }
        Ok(output(
            nominal,
            d.g,
            self.u,
            &l,
            w.or(extra),
            (self.full, self.names),
        )?)
    }
    fn complex(
        &self,
        nominal: Complex<T>,
        z: Z<N>,
    ) -> Result<ComplexPropagated<T, N>, UncertainError> {
        let re = self.real(nominal.re, z.re, None);
        let im = self.real(nominal.im, z.im, None);
        let part = |x: Result<Propagated<T, N>, UncertainError>| match x {
            Ok(p) => Ok(Ok(p)),
            Err(UncertainError::Unavailable(a)) => Ok(Err(a)),
            Err(e) => Err(e),
        };
        let (re, im) = (part(re)?, part(im)?);
        if let (Err(a), Err(_)) = (re, im) {
            return Err(a.into());
        }
        Ok(ComplexPropagated { re, im })
    }
    // The gap n^2 - xi^2 of a real film index: near zero the slope of q is infinite.
    fn gap(&self, d: D<N>) -> Option<Warning> {
        let l = factor(self.u, self.r, self.names).ok()?;
        (self.u.iter().any(|s| *s > T::ZERO) && d.v <= 2.0 * deviation(d.g, self.u, &l))
            .then(|| warn("film_index"))
    }
}
fn unc<T, const N: usize>(c: ComplexPropagated<T, N>) -> ComplexUncertain<T> {
    ComplexUncertain {
        re: c.re.map(|x| x.output),
        im: c.im.map(|x| x.output),
    }
}

impl<T> Layer<T> {
    /// Construct a layer from measured components.
    /// # Usage
    /// Each of the index parts and the thickness keeps its own standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_thinfilm::{Complex, Layer, uncertain::Measured};
    /// let m = Measured::exact;
    /// let layer = Layer::new_u(Complex::new_u(m(1.5_f64), m(0.0)), m(100.0));
    /// assert!(layer.thickness.value() > 0.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#layernew_u`.
    #[must_use]
    pub const fn new_u(index: Complex<Measured<T>>, thickness: Measured<T>) -> Layer<Measured<T>> {
        Layer { index, thickness }
    }
}

const FILM: [&str; 8] = [
    "ambient",
    "film.index.re",
    "film.index.im",
    "film.thickness",
    "substrate.re",
    "substrate.im",
    "wavelength",
    "angle",
];
type Arr<T, const N: usize> = ([T; N], [T; N]);
fn film_arrays<T: Float>(
    ambient: Measured<T>,
    film: Layer<Measured<T>>,
    substrate: Complex<Measured<T>>,
    wavelength: Measured<T>,
    angle: Measured<T>,
) -> Arr<T, 8> {
    let all = [
        ambient,
        film.index.re,
        film.index.im,
        film.thickness,
        substrate.re,
        substrate.im,
        wavelength,
        angle,
    ];
    (all.map(Measured::value), all.map(Measured::std_dev))
}
fn film_nominal<T: Float>(
    v: [T; 8],
    f: impl Fn(T, Layer<T>, Complex<T>, T, T) -> Result<Complex<T>, crate::Error>,
) -> Result<Complex<T>, UncertainError> {
    Ok(f(
        v[0],
        Layer::new(Complex::new(v[1], v[2]), v[3]),
        Complex::new(v[4], v[5]),
        v[6],
        v[7],
    )?)
}
// kind 0: reflection, 1: transmission, 2: reflectance, 3: transmittance
type FilmRun<T> =
    Result<(Option<ComplexPropagated<T, 8>>, Option<Propagated<T, 8>>), UncertainError>;
fn film_run<T: Float>(
    kind: u8,
    p: Polarization,
    v: [T; 8],
    u: [T; 8],
    r: Option<[[T; 8]; 8]>,
    full: bool,
) -> FilmRun<T> {
    let cx = Ctx {
        v,
        u,
        r,
        names: FILM,
        angle: Some(7),
        full,
        unit: false,
    };
    let x = seeds(v);
    let sub = Z { re: x[4], im: x[5] };
    let (rr, tt, n0, xi) = airy(p, &x, sub);
    match kind {
        0 | 1 => {
            let plain = if kind == 0 {
                crate::film::film_reflection::<T>
            } else {
                crate::film::film_transmission::<T>
            };
            let nominal = film_nominal(v, |a, f, s, w, g| plain(p, a, f, s, w, g))?;
            Ok((
                Some(cx.complex(nominal, if kind == 0 { rr } else { tt })?),
                None,
            ))
        }
        _ => {
            let (nominal, d) = if kind == 2 {
                let n = crate::film::film_reflectance(
                    p,
                    v[0],
                    Layer::new(Complex::new(v[1], v[2]), v[3]),
                    Complex::new(v[4], v[5]),
                    v[6],
                    v[7],
                )?;
                (n, rr.norm_sqr())
            } else {
                let n = crate::film::film_transmittance(
                    p,
                    v[0],
                    Layer::new(Complex::new(v[1], v[2]), v[3]),
                    Complex::new(v[4], v[5]),
                    v[6],
                    v[7],
                )?;
                (n, power(p, tt, n0, sub, xi))
            };
            Ok((None, Some(cx.real(nominal, d, None)?)))
        }
    }
}

macro_rules! film_pair {
    ($u:ident, $prop:ident, $plain:literal, $kind:expr, complex) => {
        #[doc = concat!("Uncertain form of [`crate::film::", $plain, "`] with analytic derivatives.")]
        /// # Usage
        /// One measured number for each real input, in the order of the plain function.
        /// Nominal units and ranges match the plain function; a seam or limit within two
        /// standard deviations gives the `near_limit` warning.
        /// # Errors
        /// Rejects invalid nominal inputs, standard deviations, or all-unavailable outputs.
        /// # Examples
        /// ```
        /// use ricemath_thinfilm::{Complex, Layer, Polarization, uncertain::*};
        /// let m = Measured::exact;
        #[doc = concat!("let r = ", stringify!($u), "(Polarization::S, m(1.0_f64), Layer::new_u(Complex::new_u(m(1.4), m(0.0)), m(100.0)), Complex::new_u(m(1.5), m(0.0)), m(550.0), m(0.3)).unwrap();")]
        /// assert!(r.re.is_ok());
        /// ```
        /// # See also
        #[doc = concat!("[`crate::film::", $plain, "`].")]
        pub fn $u<T: Float>(
            polarization: Polarization,
            ambient: Measured<T>,
            film: Layer<Measured<T>>,
            substrate: Complex<Measured<T>>,
            wavelength: Measured<T>,
            angle: Measured<T>,
        ) -> Result<ComplexUncertain<T>, UncertainError> {
            let (v, u) = film_arrays(ambient, film, substrate, wavelength, angle);
            Ok(unc($prop(polarization, v, u, None)?))
        }
        #[doc = concat!("Lower-level form of [`", stringify!($u), "`] with full gradients.")]
        /// # Usage
        /// Values and standard deviations follow the plain signature: ambient, film.re, film.im,
        /// thickness, substrate.re, substrate.im, wavelength, angle. The correlation is optional.
        /// # Errors
        /// Rejects invalid nominal inputs, standard deviations or correlations.
        /// # Examples
        /// ```
        /// use ricemath_thinfilm::{Polarization, uncertain::*};
        #[doc = concat!("let r = ", stringify!($prop), "(Polarization::S, [1.0_f64, 1.4, 0.0, 100.0, 1.5, 0.0, 550.0, 0.3], [0.001; 8], None).unwrap();")]
        /// assert!(r.re.is_ok());
        /// ```
        /// # See also
        #[doc = concat!("[`crate::film::", $plain, "`].")]
        pub fn $prop<T: Float>(
            polarization: Polarization,
            values: [T; 8],
            std_dev: [T; 8],
            correlation: Option<[[T; 8]; 8]>,
        ) -> Result<ComplexPropagated<T, 8>, UncertainError> {
            film_run($kind, polarization, values, std_dev, correlation, true)?
                .0
                .ok_or_else(|| unavailable("no output").into())
        }
    };
    ($u:ident, $prop:ident, $plain:literal, $kind:expr, real) => {
        #[doc = concat!("Uncertain form of [`crate::film::", $plain, "`] with analytic derivatives.")]
        /// # Usage
        /// One measured number for each real input, in the order of the plain function.
        /// Nominal units and ranges match the plain function; a limit within two standard
        /// deviations gives the `near_limit` warning.
        /// # Errors
        /// Rejects invalid nominal inputs or standard deviations.
        /// # Examples
        /// ```
        /// use ricemath_thinfilm::{Complex, Layer, Polarization, uncertain::*};
        /// let m = Measured::exact;
        #[doc = concat!("let r = ", stringify!($u), "(Polarization::S, m(1.0_f64), Layer::new_u(Complex::new_u(m(1.4), m(0.0)), m(100.0)), Complex::new_u(m(1.5), m(0.0)), m(550.0), m(0.3)).unwrap();")]
        /// assert!(r.std_dev >= 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`crate::film::", $plain, "`].")]
        pub fn $u<T: Float>(
            polarization: Polarization,
            ambient: Measured<T>,
            film: Layer<Measured<T>>,
            substrate: Complex<Measured<T>>,
            wavelength: Measured<T>,
            angle: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, u) = film_arrays(ambient, film, substrate, wavelength, angle);
            Ok($prop(polarization, v, u, None)?.output)
        }
        #[doc = concat!("Lower-level form of [`", stringify!($u), "`] with the full gradient.")]
        /// # Usage
        /// Values and standard deviations follow the plain signature: ambient, film.re, film.im,
        /// thickness, substrate.re, substrate.im, wavelength, angle. The correlation is optional.
        /// # Errors
        /// Rejects invalid nominal inputs, standard deviations or correlations.
        /// # Examples
        /// ```
        /// use ricemath_thinfilm::{Polarization, uncertain::*};
        #[doc = concat!("let r = ", stringify!($prop), "(Polarization::S, [1.0_f64, 1.4, 0.0, 100.0, 1.5, 0.0, 550.0, 0.3], [0.001; 8], None).unwrap();")]
        /// assert!(r.output.std_dev >= 0.0);
        /// ```
        /// # See also
        #[doc = concat!("[`crate::film::", $plain, "`].")]
        pub fn $prop<T: Float>(
            polarization: Polarization,
            values: [T; 8],
            std_dev: [T; 8],
            correlation: Option<[[T; 8]; 8]>,
        ) -> Result<Propagated<T, 8>, UncertainError> {
            film_run($kind, polarization, values, std_dev, correlation, true)?
                .1
                .ok_or_else(|| unavailable("no output").into())
        }
    };
}
film_pair!(
    film_reflection_u,
    film_reflection_propagate,
    "film_reflection",
    0,
    complex
);
film_pair!(
    film_transmission_u,
    film_transmission_propagate,
    "film_transmission",
    1,
    complex
);
film_pair!(
    film_reflectance_u,
    film_reflectance_propagate,
    "film_reflectance",
    2,
    real
);
film_pair!(
    film_transmittance_u,
    film_transmittance_propagate,
    "film_transmittance",
    3,
    real
);

/// Uncertain form of [`crate::film::film_phase_thickness`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: ambient, film index (re, im), thickness, wavelength, angle.
/// Real and imaginary components report availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, uncertain::*};
/// let m = Measured::exact;
/// let r = film_phase_thickness_u(m(1.0_f64), Layer::new_u(Complex::new_u(m(1.4), m(0.0)), m(100.0)), m(550.0), m(0.3)).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::film::film_phase_thickness`].
///
/// # References
///
/// Same method as `film_phase_thickness_propagate`.
pub fn film_phase_thickness_u<T: Float>(
    ambient: Measured<T>,
    film: Layer<Measured<T>>,
    wavelength: Measured<T>,
    angle: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let all = [
        ambient,
        film.index.re,
        film.index.im,
        film.thickness,
        wavelength,
        angle,
    ];
    Ok(unc(film_phase_thickness_propagate(
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
    )?))
}
/// Lower-level form of [`film_phase_thickness_u`] with full gradients.
/// # Usage
/// Order: ambient, film.re, film.im, thickness, wavelength, angle. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = film_phase_thickness_propagate([1.0_f64, 1.4, 0.0, 100.0, 550.0, 0.3], [0.001; 6], None).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::film::film_phase_thickness`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#film_phase_thickness_propagate`.
pub fn film_phase_thickness_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<ComplexPropagated<T, 6>, UncertainError> {
    let [a, nr, nk, d, wl, ang] = values;
    let nominal =
        crate::film::film_phase_thickness(a, Layer::new(Complex::new(nr, nk), d), wl, ang)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: [
            "ambient",
            "film.index.re",
            "film.index.im",
            "film.thickness",
            "wavelength",
            "angle",
        ],
        angle: Some(5),
        full: true,
        unit: false,
    };
    let x = seeds(values);
    let xi = x[0] * x[5].sin();
    let beta =
        qz(Z { re: x[1], im: x[2] }, xi).scale(D::c(2.0 * core::f64::consts::PI) * (x[3] / x[4]));
    cx.complex(nominal, beta)
}

// Real q = sqrt(n^2 - xi^2) with the gap that decides the edge n = xi.
fn real_q<const N: usize>(ambient: D<N>, n: D<N>, angle: D<N>) -> (D<N>, D<N>) {
    let xi = ambient * angle.sin();
    let gap = n * n - xi * xi;
    (gap.sqrt(), gap)
}

/// Uncertain form of [`crate::film::film_extremum_wavelength`] with analytic derivatives.
/// # Usage
/// Measured ambient, film index, thickness and angle; the whole `order` stays a plain number.
/// A film index within two standard deviations of the ambient sine gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = film_extremum_wavelength_u(m(1.0_f64), m(2.0), m(275.0), m(0.0), 4.0).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::film::film_extremum_wavelength`].
///
/// # References
///
/// Same method as `film_extremum_wavelength_propagate`.
pub fn film_extremum_wavelength_u<T: Float>(
    ambient: Measured<T>,
    film_index: Measured<T>,
    thickness: Measured<T>,
    angle: Measured<T>,
    order: T,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [ambient, film_index, thickness, angle];
    Ok(film_extremum_wavelength_propagate(
        all.map(Measured::value),
        all.map(Measured::std_dev),
        order,
        None,
    )?
    .output)
}
/// Lower-level form of [`film_extremum_wavelength_u`] with the full gradient.
/// # Usage
/// Order: ambient, `film_index`, thickness, angle; `order` is plain. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = film_extremum_wavelength_propagate([1.0_f64, 2.0, 275.0, 0.0], [0.001; 4], 4.0, None).unwrap();
/// assert!(r.gradient[2] > 0.0);
/// ```
/// # See also
/// [`crate::film::film_extremum_wavelength`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#film_extremum_wavelength_propagate`.
pub fn film_extremum_wavelength_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    order: T,
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [a, n, d, ang] = values;
    let nominal = crate::film::film_extremum_wavelength(a, n, d, ang, order)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: ["ambient", "film_index", "thickness", "angle"],
        angle: Some(3),
        full: true,
        unit: false,
    };
    let x = seeds(values);
    let (q, gap) = real_q(x[0], x[1], x[3]);
    let w = D::c(4.0) * x[2] * q / D::c(order.to_f64());
    cx.real(nominal, w, cx.gap(gap))
}

/// Uncertain form of [`crate::film::film_thickness_from_fringes`] with analytic derivatives.
/// # Usage
/// One measured number for each input in the order of the plain function. Equal wavelengths
/// are an error; a film index within two standard deviations of the ambient sine warns.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = film_thickness_from_fringes_u(m(1.0_f64), m(2.0), m(0.0), m(400.0), m(600.0)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::film::film_thickness_from_fringes`].
///
/// # References
///
/// Same method as `film_thickness_from_fringes_propagate`.
pub fn film_thickness_from_fringes_u<T: Float>(
    ambient: Measured<T>,
    film_index: Measured<T>,
    angle: Measured<T>,
    wavelength_1: Measured<T>,
    wavelength_2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [ambient, film_index, angle, wavelength_1, wavelength_2];
    Ok(film_thickness_from_fringes_propagate(
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
    )?
    .output)
}
/// Lower-level form of [`film_thickness_from_fringes_u`] with the full gradient.
/// # Usage
/// Order: ambient, `film_index`, angle, `wavelength_1`, `wavelength_2`. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = film_thickness_from_fringes_propagate([1.0_f64, 2.0, 0.0, 400.0, 600.0], [0.001; 5], None).unwrap();
/// assert!(r.gradient[3].is_finite());
/// ```
/// # See also
/// [`crate::film::film_thickness_from_fringes`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#film_thickness_from_fringes_propagate`.
pub fn film_thickness_from_fringes_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [a, n, ang, l1, l2] = values;
    let nominal = crate::film::film_thickness_from_fringes(a, n, ang, l1, l2)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: [
            "ambient",
            "film_index",
            "angle",
            "wavelength_1",
            "wavelength_2",
        ],
        angle: Some(2),
        full: true,
        unit: false,
    };
    let x = seeds(values);
    let (q, gap) = real_q(x[0], x[1], x[2]);
    // |l1 - l2| has the slope of the sign of the difference (the plain call rejects equality).
    let diff = x[3] - x[4];
    let abs = if diff.v < 0.0 { -diff } else { diff };
    let d = (x[3] * x[4]) / (D::c(2.0) * q * abs);
    cx.real(nominal, d, cx.gap(gap))
}

// ---- incoherent ----

fn internal_dual<const N: usize>(index: Z<N>, d: D<N>, xi: D<N>, wl: D<N>) -> D<N> {
    let q = qz(index, xi);
    let x = (D::c(4.0 * core::f64::consts::PI) * (d / wl)) * q.im;
    (-x).exp()
}

/// Uncertain form of [`crate::incoherent::internal_transmittance`] with analytic derivatives.
/// # Usage
/// One measured number for each real input: layer index (re, im), thickness, `tangential_index`, wavelength.
/// A quantity within two standard deviations of zero gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, uncertain::*};
/// let m = Measured::exact;
/// let r = internal_transmittance_u(Layer::new_u(Complex::new_u(m(1.5_f64), m(0.001)), m(1000.0)), m(0.2), m(550.0)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::internal_transmittance`].
///
/// # References
///
/// Same method as `internal_transmittance_propagate`.
pub fn internal_transmittance_u<T: Float>(
    layer: Layer<Measured<T>>,
    tangential_index: Measured<T>,
    wavelength: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [
        layer.index.re,
        layer.index.im,
        layer.thickness,
        tangential_index,
        wavelength,
    ];
    Ok(internal_transmittance_propagate(
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
    )?
    .output)
}
/// Lower-level form of [`internal_transmittance_u`] with the full gradient.
/// # Usage
/// Order: layer.re, layer.im, thickness, `tangential_index`, wavelength. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = internal_transmittance_propagate([1.5_f64, 0.001, 1000.0, 0.2, 550.0], [0.001; 5], None).unwrap();
/// assert!(r.gradient[2] < 0.0);
/// ```
/// # See also
/// [`crate::incoherent::internal_transmittance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#internal_transmittance_propagate`.
pub fn internal_transmittance_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [nr, nk, d, xi, wl] = values;
    let nominal =
        crate::incoherent::internal_transmittance(Layer::new(Complex::new(nr, nk), d), xi, wl)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: [
            "layer.index.re",
            "layer.index.im",
            "layer.thickness",
            "tangential_index",
            "wavelength",
        ],
        angle: None,
        full: true,
        unit: false,
    };
    let x = seeds(values);
    cx.real(
        nominal,
        internal_dual(Z { re: x[0], im: x[1] }, x[2], x[3], x[4]),
        None,
    )
}

/// Uncertain form of [`crate::incoherent::cascade_reflectance`] with analytic derivatives.
/// # Usage
/// One measured flux fraction for each input, in the order of the plain function.
/// A value within two standard deviations of 0 or 1 gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = cascade_reflectance_u(m(0.04_f64), m(0.96), m(0.04), m(0.96), m(0.04), m(0.9)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::cascade_reflectance`].
///
/// # References
///
/// Same method as `cascade_reflectance_propagate`.
pub fn cascade_reflectance_u<T: Float>(
    front_reflectance: Measured<T>,
    front_transmittance: Measured<T>,
    front_reflectance_back: Measured<T>,
    front_transmittance_back: Measured<T>,
    back_reflectance: Measured<T>,
    internal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [
        front_reflectance,
        front_transmittance,
        front_reflectance_back,
        front_transmittance_back,
        back_reflectance,
        internal,
    ];
    Ok(
        cascade_reflectance_propagate(all.map(Measured::value), all.map(Measured::std_dev), None)?
            .output,
    )
}
/// Lower-level form of [`cascade_reflectance_u`] with the full gradient.
/// # Usage
/// Order of the plain signature; the correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = cascade_reflectance_propagate([0.04_f64, 0.96, 0.04, 0.96, 0.04, 0.9], [0.001; 6], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::cascade_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#cascade_reflectance_propagate`.
pub fn cascade_reflectance_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [a, b, c, d, e, f] = values;
    let nominal = crate::incoherent::cascade_reflectance(a, b, c, d, e, f)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: [
            "front_reflectance",
            "front_transmittance",
            "front_reflectance_back",
            "front_transmittance_back",
            "back_reflectance",
            "internal",
        ],
        angle: None,
        full: true,
        unit: true,
    };
    let x = seeds(values);
    cx.real(nominal, cascade_r(&x), None)
}
fn cascade_r<const N: usize>(x: &[D<N>; 6]) -> D<N> {
    let a2 = x[5] * x[5];
    let den = D::c(1.0) - (x[2] * x[4]) * a2;
    x[0] + ((x[1] * x[3]) * (x[4] * a2)) / den
}
fn cascade_t<const N: usize>(ft: D<N>, frb: D<N>, br: D<N>, bt: D<N>, int: D<N>) -> D<N> {
    let den = D::c(1.0) - (frb * br) * (int * int);
    ((ft * bt) * int) / den
}

/// Uncertain form of [`crate::incoherent::cascade_transmittance`] with analytic derivatives.
/// # Usage
/// One measured flux fraction for each input, in the order of the plain function.
/// A value within two standard deviations of 0 or 1 gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let m = Measured::exact;
/// let r = cascade_transmittance_u(m(0.96_f64), m(0.04), m(0.04), m(0.96), m(0.9)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::cascade_transmittance`].
///
/// # References
///
/// Same method as `cascade_transmittance_propagate`.
pub fn cascade_transmittance_u<T: Float>(
    front_transmittance: Measured<T>,
    front_reflectance_back: Measured<T>,
    back_reflectance: Measured<T>,
    back_transmittance: Measured<T>,
    internal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [
        front_transmittance,
        front_reflectance_back,
        back_reflectance,
        back_transmittance,
        internal,
    ];
    Ok(
        cascade_transmittance_propagate(
            all.map(Measured::value),
            all.map(Measured::std_dev),
            None,
        )?
        .output,
    )
}
/// Lower-level form of [`cascade_transmittance_u`] with the full gradient.
/// # Usage
/// Order of the plain signature; the correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let r = cascade_transmittance_propagate([0.96_f64, 0.04, 0.04, 0.96, 0.9], [0.001; 5], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::cascade_transmittance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#cascade_transmittance_propagate`.
pub fn cascade_transmittance_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [a, b, c, d, e] = values;
    let nominal = crate::incoherent::cascade_transmittance(a, b, c, d, e)?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: [
            "front_transmittance",
            "front_reflectance_back",
            "back_reflectance",
            "back_transmittance",
            "internal",
        ],
        angle: None,
        full: true,
        unit: true,
    };
    let x = seeds(values);
    cx.real(nominal, cascade_t(x[0], x[1], x[2], x[3], x[4]), None)
}

const SLAB: [&str; 7] = [
    "ambient",
    "slab.index.re",
    "slab.index.im",
    "slab.thickness",
    "exit",
    "wavelength",
    "angle",
];

/// Uncertain form of [`crate::incoherent::slab_reflectance`] with analytic derivatives.
/// # Usage
/// One measured number for each real input, in the order of the plain function.
/// A limit within two standard deviations gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, uncertain::*};
/// let m = Measured::exact;
/// let r = slab_reflectance_u(Polarization::S, m(1.0_f64), Layer::new_u(Complex::new_u(m(1.5), m(0.001)), m(1000.0)), m(1.0), m(550.0), m(0.3)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::slab_reflectance`].
///
/// # References
///
/// Same method as `slab_reflectance_propagate`.
pub fn slab_reflectance_u<T: Float>(
    polarization: Polarization,
    ambient: Measured<T>,
    slab: Layer<Measured<T>>,
    exit: Measured<T>,
    wavelength: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [
        ambient,
        slab.index.re,
        slab.index.im,
        slab.thickness,
        exit,
        wavelength,
        angle,
    ];
    Ok(slab_reflectance_propagate(
        polarization,
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
    )?
    .output)
}
/// Lower-level form of [`slab_reflectance_u`] with the full gradient.
/// # Usage
/// Order: ambient, slab.re, slab.im, thickness, exit, wavelength, angle. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Polarization, uncertain::*};
/// let r = slab_reflectance_propagate(Polarization::S, [1.0_f64, 1.5, 0.001, 1000.0, 1.0, 550.0, 0.3], [0.001; 7], None).unwrap();
/// assert!(r.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::incoherent::slab_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#slab_reflectance_propagate`.
pub fn slab_reflectance_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let [a, nr, nk, d, e, wl, ang] = values;
    let nominal = crate::incoherent::slab_reflectance(
        polarization,
        a,
        Layer::new(Complex::new(nr, nk), d),
        e,
        wl,
        ang,
    )?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: SLAB,
        angle: Some(6),
        full: true,
        unit: false,
    };
    let x = seeds(values);
    let xi = x[0] * x[6].sin();
    let (n0, ne, slab) = (Z::real(x[0]), Z::real(x[4]), Z { re: x[1], im: x[2] });
    let bare = |ni: Z<7>, nt: Z<7>| {
        let (r, t) = coeffs(polarization, ni, nt, xi);
        (r.norm_sqr(), power(polarization, t, ni, nt, xi))
    };
    let (fr, ft) = bare(n0, slab);
    let (frb, ftb) = bare(slab, n0);
    let (br, _) = bare(slab, ne);
    let int = internal_dual(slab, x[3], xi, x[5]);
    let d = cascade_r(&[fr, ft, frb, ftb, br, int]);
    cx.real(nominal, d, None)
}

/// Uncertain form of [`crate::incoherent::slab_transmittance`] with analytic derivatives.
/// # Usage
/// One measured number for each real input, in the order of the plain function.
/// A limit within two standard deviations gives the `near_limit` warning.
/// # Errors
/// Rejects invalid nominal inputs or standard deviations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, uncertain::*};
/// let m = Measured::exact;
/// let r = slab_transmittance_u(Polarization::S, m(1.0_f64), Layer::new_u(Complex::new_u(m(1.5), m(0.001)), m(1000.0)), m(1.0), m(550.0), m(0.3)).unwrap();
/// assert!(r.value > 0.0);
/// ```
/// # See also
/// [`crate::incoherent::slab_transmittance`].
///
/// # References
///
/// Same method as `slab_transmittance_propagate`.
pub fn slab_transmittance_u<T: Float>(
    polarization: Polarization,
    ambient: Measured<T>,
    slab: Layer<Measured<T>>,
    exit: Measured<T>,
    wavelength: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [
        ambient,
        slab.index.re,
        slab.index.im,
        slab.thickness,
        exit,
        wavelength,
        angle,
    ];
    Ok(slab_transmittance_propagate(
        polarization,
        all.map(Measured::value),
        all.map(Measured::std_dev),
        None,
    )?
    .output)
}
/// Lower-level form of [`slab_transmittance_u`] with the full gradient.
/// # Usage
/// Order: ambient, slab.re, slab.im, thickness, exit, wavelength, angle. The correlation is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations or correlations.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Polarization, uncertain::*};
/// let r = slab_transmittance_propagate(Polarization::S, [1.0_f64, 1.5, 0.001, 1000.0, 1.0, 550.0, 0.3], [0.001; 7], None).unwrap();
/// assert!(r.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::incoherent::slab_transmittance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#slab_transmittance_propagate`.
pub fn slab_transmittance_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let [a, nr, nk, d, e, wl, ang] = values;
    let nominal = crate::incoherent::slab_transmittance(
        polarization,
        a,
        Layer::new(Complex::new(nr, nk), d),
        e,
        wl,
        ang,
    )?;
    let cx = Ctx {
        v: values,
        u: std_dev,
        r: correlation,
        names: SLAB,
        angle: Some(6),
        full: true,
        unit: false,
    };
    let x = seeds(values);
    let xi = x[0] * x[6].sin();
    let (n0, ne, slab) = (Z::real(x[0]), Z::real(x[4]), Z { re: x[1], im: x[2] });
    let bare = |ni: Z<7>, nt: Z<7>| {
        let (r, t) = coeffs(polarization, ni, nt, xi);
        (r.norm_sqr(), power(polarization, t, ni, nt, xi))
    };
    let (_, ft) = bare(n0, slab);
    let (frb, _) = bare(slab, n0);
    let (br, bt) = bare(slab, ne);
    let int = internal_dual(slab, x[3], xi, x[5]);
    cx.real(nominal, cascade_t(ft, frb, br, bt, int), None)
}
