# Methods: the batch kernel

## batch_kernel

Returns the name of the lane kernel that the batch functions use: "avx2", "neon" or "scalar".
The result is "scalar" unless the crate has the features `simd` and `std`, the target is
x86_64 or aarch64, the CPU check of `crate::simd::architecture::available` passes, and
`force_scalar_kernel(true)` was not called. On aarch64 an accelerated kernel is "neon", on
x86_64 it is "avx2". It calculates nothing: it reports a state. Each lane runs the scalar
function, so the bits of the results are the same for all three names.

## force_scalar_kernel

Sets or clears one static flag (an atomic boolean, relaxed order). With `force` true,
`batch_kernel` returns "scalar" and the batch functions use the scalar lanes. The function
exists only with the feature `simd`. It has no equation, no range and no error.
