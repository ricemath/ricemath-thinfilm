//! Batch functions: slices in, slices out, one result per lane.
//!
//! Each lane has the bits, or the error, of the scalar function for that element. The input is
//! cut into chunks of at most 64 lanes. Nothing is allocated.
//!
//! Chosen: `chromaticity` (add and divide), `delta_e76` (subtract, multiply, square root) and
//! `ideal_ar_index` (two square roots and a multiply). Left out: `delta_e2000`, `cielab` and
//! `cielch` (pow, cbrt, atan2, sin), `bragg_bandwidth` (atan2), the film and stack functions
//! (complex exp, sin, cos and a loop over layers), and `critical_angle` or `brewster_angle`
//! (one asin or atan call is most of the work).

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;

pub use kernel::batch_kernel;

/// A batch call had slices of wrong lengths. The output was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input or the output has `actual` lanes, but `expected` lanes were needed.
    LengthMismatch {
        /// The number of lanes of the first input.
        expected: usize,
        /// The number of lanes of the slice that differs.
        actual: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(
                    f,
                    "length mismatch: expected {expected} lanes, got {actual}"
                )
            }
        }
    }
}

impl core::error::Error for BatchError {}

fn same_len(expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, actual })
    }
}

/// [`chromaticity`](crate::color::chromaticity) of each lane of `xyz`, written to `out`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out` and `xyz` differ in length. Then `out` is not
/// written. A bad lane gets the [`Error`] of the scalar function in its `out` element.
///
/// # Usage
///
/// Convert many XYZ triples to `[x, y]` in one call.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{chromaticity, chromaticity_batch};
/// let xyz = [[3.0_f64, 1.0, 0.0], [0.0, 0.0, 0.0]];
/// let mut out = [chromaticity(xyz[0]); 2];
/// chromaticity_batch(&xyz, &mut out).unwrap();
/// assert_eq!(out[0], chromaticity(xyz[0]));
/// assert!(out[1].is_err());
/// ```
///
/// # See also
///
/// [`delta_e76_batch`].
pub fn chromaticity_batch<T: Float>(
    xyz: &[[T; 3]],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    same_len(xyz.len(), out.len())?;
    for (i, o) in xyz.chunks(kernel::CHUNK).zip(out.chunks_mut(kernel::CHUNK)) {
        kernel::chromaticity_lanes(i, o);
    }
    Ok(())
}

/// [`delta_e76`](crate::color::delta_e76) of each pair of lanes of `lab1` and `lab2`, written
/// to `out`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when the three slices differ in length. Then `out` is not
/// written. A bad lane gets the [`Error`] of the scalar function in its `out` element.
///
/// # Usage
///
/// Compare many pairs of CIELAB colours in one call.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{delta_e76_batch, color::delta_e76};
/// let (a, b) = ([[50.0_f64, 0.0, 0.0]], [[53.0, 4.0, 0.0]]);
/// let mut out = [delta_e76(a[0], b[0])];
/// delta_e76_batch(&a, &b, &mut out).unwrap();
/// assert_eq!(out[0], delta_e76(a[0], b[0]));
/// ```
///
/// # See also
///
/// [`chromaticity_batch`].
pub fn delta_e76_batch<T: Float>(
    lab1: &[[T; 3]],
    lab2: &[[T; 3]],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(lab1.len(), lab2.len())?;
    same_len(lab1.len(), out.len())?;
    for ((a, b), o) in lab1
        .chunks(kernel::CHUNK)
        .zip(lab2.chunks(kernel::CHUNK))
        .zip(out.chunks_mut(kernel::CHUNK))
    {
        kernel::delta_e76_lanes(a, b, o);
    }
    Ok(())
}

/// [`ideal_ar_index`](crate::quarterwave::ideal_ar_index) of each pair of lanes, written to `out`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when the three slices differ in length. Then `out` is not
/// written. A bad lane gets the [`Error`] of the scalar function in its `out` element.
///
/// # Usage
///
/// Find the ideal coating index for many ambient and substrate pairs.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{ideal_ar_index_batch, quarterwave::ideal_ar_index};
/// let mut out = [ideal_ar_index(1.0_f64, 2.25)];
/// ideal_ar_index_batch(&[1.0], &[2.25], &mut out).unwrap();
/// assert_eq!(out[0], ideal_ar_index(1.0_f64, 2.25));
/// ```
///
/// # See also
///
/// [`chromaticity_batch`].
pub fn ideal_ar_index_batch<T: Float>(
    ambient: &[T],
    substrate: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(ambient.len(), substrate.len())?;
    same_len(ambient.len(), out.len())?;
    for ((a, s), o) in ambient
        .chunks(kernel::CHUNK)
        .zip(substrate.chunks(kernel::CHUNK))
        .zip(out.chunks_mut(kernel::CHUNK))
    {
        kernel::ideal_ar_index_lanes(a, s, o);
    }
    Ok(())
}
