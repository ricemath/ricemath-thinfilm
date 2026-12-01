//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A check that only one module needs (an angle,
//! a value in `[0, 1]`, a slice) is written in that module.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a refractive
    /// index with a real part that is not positive, a negative thickness, or an angle of
    /// incidence of `pi/2` or more).
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example no
    /// energy flux in the incident medium, a reflection series that does not converge, or a
    /// result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] with a reason.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be at least 0"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be greater than 0"))
    }
}

/// Checks a complex refractive index `n + i k`: `n` finite and greater than 0, `k` finite and
/// at least 0 (design point C2: a passive medium).
pub(crate) fn check_index<T: Float>(name: &'static str, v: Complex<T>) -> Result<(), Error> {
    check_positive(name, v.re)?;
    check_non_negative(name, v.im)
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result that is
/// infinite, for example above the largest value of the type, or NaN).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

/// Returns `z` when both parts are finite, else [`Error::NoValue`].
pub(crate) fn value_complex<T: Float>(z: Complex<T>) -> Result<Complex<T>, Error> {
    if z.is_finite() {
        Ok(z)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Complex, Error, check_finite, check_index, check_non_negative, check_positive, no_value,
        value, value_complex,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("x", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("x", f32::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(check_non_negative("thickness", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("thickness", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("thickness", bad),
                Err(Error::InvalidInput {
                    name: "thickness",
                    ..
                })
            ));
        }
        assert_eq!(check_positive("wavelength", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("wavelength", 0.0_f64),
            Err(Error::InvalidInput {
                name: "wavelength",
                ..
            })
        ));
    }

    #[test]
    fn index_and_value_checks() {
        assert_eq!(check_index("n", Complex::new(1.5_f64, 0.0)), Ok(()));
        assert_eq!(check_index("n", Complex::new(0.05_f32, 3.1)), Ok(()));
        for (re, im) in [
            (0.0, 0.0),
            (-1.0, 0.0),
            (1.0, -1e-9),
            (f64::NAN, 0.0),
            (1.0, f64::INFINITY),
        ] {
            assert!(matches!(
                check_index("n", Complex::new(re, im)),
                Err(Error::InvalidInput { name: "n", .. })
            ));
        }
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert!(value_complex(Complex::new(1.0_f64, f64::NAN)).is_err());
        assert!(value_complex(Complex::new(1.0_f32, 2.0)).is_ok());
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "wavelength",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input wavelength: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
