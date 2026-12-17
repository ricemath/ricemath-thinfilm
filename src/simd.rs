//! SIMD kernels of the batch functions. Compiled only with the cargo feature `simd`.

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[cfg_attr(target_arch = "x86_64", path = "simd/x86_64.rs")]
#[cfg_attr(target_arch = "aarch64", path = "simd/aarch64.rs")]
#[expect(
    unsafe_code,
    reason = "SIMD intrinsics need unsafe; each block has a SAFETY comment"
)]
pub(crate) mod architecture;
