//! Lane kernels of the batch functions. Each lane runs the scalar function, so each result has
//! the same bits as the scalar call.

use crate::color::{chromaticity, delta_e76};
use crate::error::Error;
use crate::float::Float;
use crate::quarterwave::ideal_ar_index;

/// The most lanes a kernel gets in one call.
pub(super) const CHUNK: usize = 64;

/// The name of the kernel in use.
///
/// # Usage
///
/// Read which kernel the batch functions use.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_thinfilm::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`chromaticity_batch`](crate::chromaticity_batch).
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

pub(super) fn chromaticity_lanes<T: Float>(input: &[[T; 3]], out: &mut [Result<[T; 2], Error>]) {
    for (o, i) in out.iter_mut().zip(input) {
        *o = chromaticity(*i);
    }
}

pub(super) fn delta_e76_lanes<T: Float>(a: &[[T; 3]], b: &[[T; 3]], out: &mut [Result<T, Error>]) {
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = delta_e76(*x, *y);
    }
}

pub(super) fn ideal_ar_index_lanes<T: Float>(
    ambient: &[T],
    substrate: &[T],
    out: &mut [Result<T, Error>],
) {
    for ((o, x), y) in out.iter_mut().zip(ambient).zip(substrate) {
        *o = ideal_ar_index(*x, *y);
    }
}
