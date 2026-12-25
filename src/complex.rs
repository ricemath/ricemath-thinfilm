//! A small complex number type for refractive indices, normal indices, Fresnel coefficients and
//! phase factors.
//!
//! Design point C4 (`PLAN.md`). The operations are the plain formulas, except the division,
//! which uses Smith's algorithm (no overflow of `|q|^2`), the square root, which uses the
//! half-angle form with `hypot` (no cancellation), and `cis`. `tools/oracle/mirror.py` follows
//! the same operations in the same order: the tolerance factors of the fixtures were measured
//! for them.

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
///
/// A refractive index `n + i k` of an absorbing medium has `k > 0` (the time factor is
/// `exp(-i omega t)`, design point C2 of `PLAN.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    ///
    /// # Usage
    /// Construct a complex value from its real and imaginary parts.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0);
    /// assert!(z.re.to_bits() == 3.0_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::real`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexnew`.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    ///
    /// # Usage
    /// Construct a complex value with zero imaginary part.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::real(3.0_f64);
    /// assert!(z.im.to_bits() == 0.0_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexreal`.
    #[must_use]
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// The complex conjugate `re - i im`.
    ///
    /// # Usage
    /// Reverse the sign of the imaginary part.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0).conj();
    /// assert!(z.im.to_bits() == (-4.0_f64).to_bits());
    /// ```
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexconj`.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    ///
    /// # Usage
    /// Compute squared magnitude without a square root; large inputs can overflow.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0).norm_sqr();
    /// assert!((z - 25.0).abs() < 1e-12);
    /// ```
    /// # See also
    /// [`Self::abs`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexnorm_sqr`.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    ///
    /// # Usage
    /// Compute magnitude with scaling to avoid intermediate overflow.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0).abs();
    /// assert!((z - 5.0).abs() < 1e-12);
    /// ```
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexabs`.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    ///
    /// # Usage
    /// Multiply both components by a real scalar.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0).scale(2.0);
    /// assert!((z.re - 6.0).abs() < 1e-12);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexscale`.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// The principal square root (real part at least 0).
    ///
    /// Method: `0` gives `(0, im)`. Else `m = hypot(re, im)`; for `re >= 0`,
    /// `t = sqrt((m + re) * 0.5)` and the root is `(t, im / (t * 2))`; for `re < 0`,
    /// `t = sqrt((m - re) * 0.5)` and the root is `(|im| / (t * 2), t)` with the sign of `im`
    /// (also of `-0.0`) on the imaginary part.
    /// Large finite components are divided by four before the half-angle calculation;
    /// doubling its root restores the scale without overflowing the modulus or sum.
    ///
    /// # Usage
    /// Compute the principal root; the imaginary sign follows the input.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(-4.0_f64, 0.0).sqrt();
    /// assert!((z.im - 2.0).abs() < 1e-12);
    /// ```
    /// # See also
    /// [`Self::abs`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexsqrt`.
    #[must_use]
    pub fn sqrt(self) -> Self {
        let (x, y) = (self.re, self.im);
        if x == T::ZERO && y == T::ZERO {
            return Self::new(T::ZERO, y);
        }
        let quarter = T::HALF * T::HALF;
        let (m, real, scale) = if x.abs().max(y.abs()) > T::MAX * quarter {
            ((x * quarter).hypot(y * quarter), x * quarter, T::TWO)
        } else {
            (x.hypot(y), x, T::ONE)
        };
        if x >= T::ZERO {
            let t = ((m + real) * T::HALF).sqrt() * scale;
            Self::new(t, y / (t * T::TWO))
        } else {
            let t = ((m - real) * T::HALF).sqrt() * scale;
            let im = if y.is_sign_negative() { -t } else { t };
            Self::new(y.abs() / (t * T::TWO), im)
        }
    }

    /// `exp(i z) = exp(-im) (cos re + i sin re)`: the phase factor of a wave with the complex
    /// phase `z`.
    ///
    /// # Usage
    /// Convert a complex phase in radians to a wave propagation factor.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(0.0_f64, 0.0).cis();
    /// assert!((z.re - 1.0).abs() < 1e-12);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexcis`.
    #[must_use]
    pub fn cis(self) -> Self {
        let e = (-self.im).exp();
        Self::new(e * self.re.cos(), e * self.re.sin())
    }

    /// True when both parts are finite.
    ///
    /// # Usage
    /// Check both components before passing a value to optical functions.
    /// # Examples
    /// ```
    /// let z = ricemath_thinfilm::Complex::new(3.0_f64, 4.0).is_finite();
    /// assert!(z);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexis_finite`.
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    /// The plain product `(ac - bd, ad + bc)`.
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    /// Smith's division: for `|c| >= |d|`, `r = d / c`, `den = c + d r`, the quotient is
    /// `((a + b r) / den, (b - a r) / den)`; else `r = c / d`, `den = c r + d`, the quotient
    /// is `((a r + b) / den, (b r - a) / den)`. A zero divisor gives a value that is not
    /// finite.
    fn div(self, o: Self) -> Self {
        let (a, b, c, d) = (self.re, self.im, o.re, o.im);
        if c.abs() >= d.abs() {
            let r = d / c;
            let den = c + d * r;
            Self::new((a + b * r) / den, (b - a * r) / den)
        } else {
            let r = c / d;
            let den = c * r + d;
            Self::new((a * r + b) / den, (b * r - a) / den)
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;
    use crate::float::Float;

    fn same(a: Complex<f64>, re: f64, im: f64) -> bool {
        a.re.to_bits() == re.to_bits() && a.im.to_bits() == im.to_bits()
    }

    #[test]
    fn arithmetic() {
        let a = Complex::new(1.0_f64, 2.0);
        let b = Complex::new(3.0_f64, -1.0);
        assert!(same(a + b, 4.0, 1.0));
        assert!(same(a - b, -2.0, 3.0));
        assert!(same(a * b, 5.0, 5.0));
        let q = (a * b) / b;
        assert!(Float::abs(q.re - 1.0) <= 4e-16 && Float::abs(q.im - 2.0) <= 8e-16);
        assert!(same(
            Complex::new(4.0_f64, 2.0) / Complex::new(2.0, 0.0),
            2.0,
            1.0
        ));
        assert!(same(
            Complex::new(4.0_f64, 2.0) / Complex::new(0.0, 2.0),
            1.0,
            -2.0
        ));
        assert!(same(-a, -1.0, -2.0));
        assert!(same(a.conj(), 1.0, -2.0));
        assert!(same(a.scale(2.0), 2.0, 4.0));
        assert!(same(Complex::real(2.5), 2.5, 0.0));
        assert!(Float::abs(a.norm_sqr() - 5.0) <= 0.0);
        assert!(Float::abs(Complex::new(3.0_f64, 4.0).abs() - 5.0) <= 0.0);
        let s = Complex::new(1e30_f32, 1e30) / Complex::new(1e30_f32, 0.0);
        assert!(s.is_finite() && Float::abs(s.re - 1.0) <= 0.0);
        assert!(!(a / Complex::new(0.0, 0.0)).is_finite());
        assert_eq!(Complex::<f64>::default(), Complex::new(0.0, 0.0));
    }

    #[test]
    fn square_root_branches() {
        assert!(same(Complex::new(4.0_f64, 0.0).sqrt(), 2.0, 0.0));
        assert!(same(Complex::new(-4.0_f64, 0.0).sqrt(), 0.0, 2.0));
        assert!(same(Complex::new(-4.0_f64, -0.0).sqrt(), 0.0, -2.0));
        assert!(same(Complex::new(0.0_f64, 0.0).sqrt(), 0.0, 0.0));
        assert!(same(Complex::new(0.0_f64, 2.0).sqrt(), 1.0, 1.0));
        let z = Complex::new(-3.0_f64, 4.0).sqrt();
        assert!(same(z, 1.0, 2.0));
        let w = Complex::new(3.0_f32, -4.0).sqrt();
        assert!(Float::abs(w.re - 2.0) <= 4.0 * f32::EPSILON);
        assert!(Float::abs(w.im + 1.0) <= 4.0 * f32::EPSILON);
    }

    #[test]
    fn phase_factor() {
        assert!(same(Complex::new(0.0_f64, 0.0).cis(), 1.0, 0.0));
        let z = Complex::new(core::f64::consts::FRAC_PI_2, 1.0).cis();
        assert!(Float::abs(z.re) <= 1e-16 && Float::abs(z.im - (-1.0_f64).exp()) <= 1e-16);
        assert!(Complex::new(1.0_f64, 1e4).cis().norm_sqr() <= 0.0);
        assert!(!Complex::new(1.0_f64, f64::NAN).is_finite());
    }
}
