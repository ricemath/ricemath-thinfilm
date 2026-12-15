# Release notes

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `chromaticity_batch`, `delta_e76_batch` and `ideal_ar_index_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`. New feature `simd`, off by default: with it, the batch functions use AVX2 when the processor has it, with the same results.
- Python: the package `pyrmaththinfilm` 0.1.2 has the new pages.
- No change to the other functions or their results.

## 0.1.1 (2026-12-09)

- Rust crate `ricemath-thinfilm` 0.1.1 on crates.io.
- Python package `pyrmaththinfilm` 0.1.1 on PyPI (2026-12-10). It calls the Rust library through `ctypes` and has every function in `f64` and `f32`.
- JavaScript and TypeScript package `@ricemath/thinfilm` 0.1.1 on npm (2026-12-11). It wraps a WebAssembly module and has every function in `f64` and `f32`.
- A C library (static and shared, with a header) in this repository, with every function in `f64` and `f32`. It is in no package registry. Build it from a checkout.
- Perl, MATLAB and Octave, and Excel pages in `docs/`. They are in this repository, in no package registry. Build them from a checkout.
- Go: not released. `go get` does not work yet. Build it from a checkout, as `docs/go.md` shows.

## 0.1.0 (2026-12-08)

- First release of the Rust crate on crates.io.
- Works with `f32` and `f64`, in `no_std`, with no memory allocation and no unsafe code. The results are the same on every platform.
- Errors are checked values: a bad input gives an error, not a wrong number.
- 30 functions at the crate root:
  - Angles: `brewster_angle`, `critical_angle`, `refraction_angle`.
  - Colour: `tristimulus`, `chromaticity`, `cielab`.
  - Ellipsometry: `ellipsometric_angles`, `pseudo_dielectric`.
  - Single film: `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`.
  - Thick layers: `internal_transmittance`, `cascade_reflectance`, `cascade_transmittance`, `slab_reflectance`, `slab_transmittance`.
  - Boundaries: `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`.
  - Quarter-wave design: `quarter_wave_thickness`, `bragg_reflectance`, `bragg_bandwidth`.
  - Multilayer stacks: `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`.
