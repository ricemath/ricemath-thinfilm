//! First-order uncertainty propagation for scalar optical calculations.
//!
//! Nominal values use the plain API. Derivatives, covariance factorization and uncertainty
//! arithmetic use f64 before conversion to the requested precision. Correlations refer to
//! real input components in signature order. No allocation or global state is used.

use crate::{Complex, Error, Float};
use core::fmt;

mod angles;
mod film;
mod interface;
mod optics;
pub use angles::*;
pub use film::*;
pub use interface::*;
pub use optics::*;

/// A nominal value and a finite, nonnegative standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}
impl<T: Float> Measured<T> {
    /// Construct a measured input; the receiving function validates its nominal value.
    /// # Usage
    /// Supply standard deviation in the input's units.
    /// # Errors
    /// Returns [`UncertainError::BadStdDev`] for negative or nonfinite standard deviation.
    /// # Examples
    /// ```
    /// let x = ricemath_thinfilm::uncertain::Measured::new(1.5_f64, 0.01).unwrap();
    /// assert!(x.std_dev() > 0.0);
    /// ```
    /// # See also
    /// [`Self::exact`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Construct an exact input.
    /// # Usage
    /// Use when the input has zero uncertainty.
    /// # Examples
    /// ```
    /// let x = ricemath_thinfilm::uncertain::Measured::exact(1.5_f64);
    /// assert_eq!(x.std_dev().to_bits(), 0.0_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredexact`.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Read the nominal value.
    /// # Usage
    /// Extract the same value passed to the constructor.
    /// # Examples
    /// ```
    /// let x = ricemath_thinfilm::uncertain::Measured::exact(1.5_f64);
    /// assert_eq!(x.value().to_bits(), 1.5_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::std_dev`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredvalue`.
    #[must_use]
    pub const fn value(self) -> T {
        self.value
    }
    /// Read the standard deviation.
    /// # Usage
    /// The standard deviation has the same units as the value.
    /// # Examples
    /// ```
    /// let x = ricemath_thinfilm::uncertain::Measured::exact(1.5_f64);
    /// assert_eq!(x.std_dev().to_bits(), 0.0_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::value`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredstd_dev`.
    #[must_use]
    pub const fn std_dev(self) -> T {
        self.std_dev
    }
}
impl<T: Float> Complex<T> {
    /// Construct a complex input from measured real components.
    /// # Usage
    /// Each part retains its own standard deviation. Correlation is supplied to propagation calls.
    /// # Examples
    /// ```
    /// use ricemath_thinfilm::{Complex, uncertain::Measured};
    /// let n = Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.0));
    /// assert!(n.re.value() > 1.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#complexnew_u`.
    #[must_use]
    pub const fn new_u(re: Measured<T>, im: Measured<T>) -> Complex<Measured<T>> {
        Complex { re, im }
    }
}
/// Classification of a nonfatal uncertainty warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The two-standard-deviation interval reaches a limit or seam.
    NearLimit,
}
/// A warning naming the input near a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Warning classification.
    pub kind: WarningKind,
    /// Input or derived quantity near the limit.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// One available output with its propagated standard deviation.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// Nominal result, identical to the plain call.
    pub value: T,
    /// Standard deviation in output units.
    pub std_dev: T,
    /// Nonfatal domain or seam warning.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}
/// A component for which a finite linear uncertainty cannot be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Explanation, including the singular input or quantity.
    pub reason: &'static str,
}
impl core::error::Error for Unavailable {}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
/// One component of a result with several outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Errors specific to uncertain calls; plain errors retain their original type and text.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// An input standard deviation is negative or nonfinite.
    BadStdDev {
        /// Input name, empty for the measured constructor.
        input: &'static str,
    },
    /// The supplied correlation matrix is invalid.
    BadCorrelation {
        /// Matrix constraint that failed.
        reason: &'static str,
    },
    /// No available output remains.
    Unavailable(Unavailable),
    /// The plain call rejected the nominal inputs.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(e) => e.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}
impl From<Unavailable> for UncertainError {
    fn from(e: Unavailable) -> Self {
        Self::Unavailable(e)
    }
}
/// An output together with every partial derivative in input order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Available nominal value and standard deviation.
    pub output: Uncertain<T>,
    /// Full gradient, including exact inputs.
    pub gradient: [T; N],
}
/// Two independently available real components of a complex result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexUncertain<T> {
    /// Real component.
    pub re: Field<T>,
    /// Imaginary component.
    pub im: Field<T>,
}
/// Componentwise complex propagation result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexPropagated<T, const N: usize> {
    /// Real component and gradient.
    pub re: Result<Propagated<T, N>, Unavailable>,
    /// Imaginary component and gradient.
    pub im: Result<Propagated<T, N>, Unavailable>,
}
/// Independently available s and p phase shifts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseShifts<T> {
    /// s phase shift in radians.
    pub s: Field<T>,
    /// p phase shift in radians.
    pub p: Field<T>,
}
/// Phase shifts with their full gradients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhasePropagated<T> {
    /// s phase and gradient.
    pub s: Result<Propagated<T, 3>, Unavailable>,
    /// p phase and gradient.
    pub p: Result<Propagated<T, 3>, Unavailable>,
}

fn unavailable(reason: &'static str) -> Unavailable {
    Unavailable { reason }
}
fn warn(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}

// A Cholesky factor gives a sum of squares even for strongly correlated inputs.
// A zero pivot permits a zero residual column (positive semidefinite, including rank one).
fn factor<T: Float, const N: usize>(
    u: [T; N],
    r: Option<[[T; N]; N]>,
    names: [&'static str; N],
) -> Result<[[f64; N]; N], UncertainError> {
    for (sd, input) in u.iter().zip(names) {
        if !sd.is_finite() || *sd < T::ZERO {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let mut l = [[0.0; N]; N];
    let Some(r) = r else {
        for (i, row) in l.iter_mut().enumerate() {
            if let Some(x) = row.get_mut(i) {
                *x = 1.0;
            }
        }
        return Ok(l);
    };
    let bad = |reason| UncertainError::BadCorrelation { reason };
    for (i, row) in r.iter().enumerate() {
        for (j, entry) in row.iter().enumerate() {
            if !entry.is_finite() {
                return Err(bad("is not finite"));
            }
            let other = r
                .get(j)
                .and_then(|v| v.get(i))
                .copied()
                .ok_or(bad("has invalid dimensions"))?;
            if *entry != other {
                return Err(bad("is not symmetric"));
            }
            if i == j && *entry != T::ONE {
                return Err(bad("diagonal is not 1"));
            }
            if entry.abs() > T::ONE {
                return Err(bad("is not positive semidefinite"));
            }
        }
    }
    for i in 0..N {
        for j in 0..=i {
            let mut x = r
                .get(i)
                .and_then(|v| v.get(j))
                .copied()
                .ok_or(bad("has invalid dimensions"))?
                .to_f64();
            for k in 0..j {
                x -= l.get(i).and_then(|v| v.get(k)).copied().unwrap_or(0.0)
                    * l.get(j).and_then(|v| v.get(k)).copied().unwrap_or(0.0);
            }
            let pivot = l.get(j).and_then(|v| v.get(j)).copied().unwrap_or(0.0);
            let y = if i == j {
                if x < -64.0 * f64::EPSILON {
                    return Err(bad("is not positive semidefinite"));
                }
                libm::sqrt(x.max(0.0))
            } else if pivot > 0.0 {
                x / pivot
            } else {
                if x.abs() > 64.0 * f64::EPSILON {
                    return Err(bad("is not positive semidefinite"));
                }
                0.0
            };
            if let Some(entry) = l.get_mut(i).and_then(|v| v.get_mut(j)) {
                *entry = y;
            }
        }
    }
    Ok(l)
}
fn deviation<T: Float, const N: usize>(g: [f64; N], u: [T; N], l: &[[f64; N]; N]) -> f64 {
    let mut total = 0.0;
    for j in 0..N {
        let mut v = 0.0;
        for ((slope, sd), row) in g.iter().zip(u).zip(l) {
            if sd > T::ZERO {
                v += slope * sd.to_f64() * row.get(j).copied().unwrap_or(0.0);
            }
        }
        total = libm::hypot(total, v);
    }
    total
}
fn output<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: [T; N],
    l: &[[f64; N]; N],
    warning: Option<Warning>,
    policy: (bool, [&'static str; N]),
) -> Result<Propagated<T, N>, Unavailable> {
    let (full, names) = policy;
    if g.iter().zip(u).any(|(slope, sd)| {
        (full || sd > T::ZERO) && (!slope.is_finite() || !T::from_f64(*slope).is_finite())
    }) {
        let input = names
            .iter()
            .zip(g)
            .zip(u)
            .find_map(|((name, slope), sd)| {
                ((full || sd > T::ZERO) && (!slope.is_finite() || !T::from_f64(slope).is_finite()))
                    .then_some(*name)
            })
            .unwrap_or("input");
        return Err(unavailable(input));
    }
    let sd = T::from_f64(deviation(g, u, l));
    if !sd.is_finite() {
        return Err(unavailable("input uncertainty gives a nonfinite std_dev"));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: sd,
            warning,
        },
        gradient: g.map(|x| {
            if x.is_finite() {
                T::from_f64(x)
            } else {
                T::ZERO
            }
        }),
    })
}
fn limits<T: Float, const N: usize>(
    v: [T; N],
    u: [T; N],
    names: [&'static str; N],
    angle: Option<usize>,
) -> Option<Warning> {
    for (i, ((x, sd), name)) in v.into_iter().zip(u).zip(names).enumerate() {
        if sd > T::ZERO
            && (x.to_f64() - 2.0 * sd.to_f64() <= 0.0
                || (Some(i) == angle
                    && x.to_f64() + 2.0 * sd.to_f64() >= core::f64::consts::FRAC_PI_2))
        {
            return Some(warn(name));
        }
    }
    None
}
