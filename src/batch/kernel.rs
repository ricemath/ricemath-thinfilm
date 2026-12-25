//! Lane kernels: each lane runs the scalar function, so the bits are the same.

use crate::color::{chromaticity, delta_e76};
use crate::error::Error;
use crate::float::Float;
use crate::quarterwave::ideal_ar_index;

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
/// let name = ricemath_thinfilm::batch_kernel();
/// assert!(matches!(name, "scalar" | "avx2" | "neon"));
/// ```
///
/// # See also
///
/// [`chromaticity_batch`](crate::chromaticity_batch).
///
/// # References
///
/// - Method: `docs/methods/batch_kernel.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    if accelerated() {
        if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        }
    } else {
        "scalar"
    }
}

#[cfg(feature = "simd")]
static FORCE_SCALAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Force the scalar kernel (`true`) or allow the run-time choice again (`false`).
///
/// This is a test hook. Both kernels give the same bits.
///
/// # Usage
///
/// Compare the scalar kernel with the SIMD kernel in a test.
///
/// # Examples
///
/// ```
/// ricemath_thinfilm::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_thinfilm::batch_kernel(), "scalar");
/// ricemath_thinfilm::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`].
///
/// # References
///
/// - Method: `docs/methods/batch_kernel.md#force_scalar_kernel`.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.store(force, core::sync::atomic::Ordering::Relaxed);
}

#[cfg(all(
    feature = "simd",
    feature = "std",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn accelerated() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
        && crate::simd::architecture::available()
}

#[cfg(not(all(
    feature = "simd",
    feature = "std",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
fn accelerated() -> bool {
    false
}

pub(super) fn chromaticity_lanes<T: Float>(input: &[[T; 3]], out: &mut [Result<[T; 2], Error>]) {
    #[cfg(all(
        feature = "simd",
        feature = "std",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    if accelerated() {
        return crate::simd::architecture::chromaticity_lanes(input, out);
    }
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
    #[cfg(all(
        feature = "simd",
        feature = "std",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    if accelerated() {
        return crate::simd::architecture::ideal_ar_index_lanes(ambient, substrate, out);
    }
    for ((o, x), y) in out.iter_mut().zip(ambient).zip(substrate) {
        *o = ideal_ar_index(*x, *y);
    }
}
