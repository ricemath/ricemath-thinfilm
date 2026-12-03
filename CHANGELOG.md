# Changelog

## Unreleased

- Python package `python/` (ctypes, every function in f64 and f32, fixture and thread checks, checked example in `docs/python.md`, not published).

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_thinfilm.h`, every function in f64 and f32, not published).
- WebAssembly module and JavaScript wrapper `wasm/js/` (every function in f64 and f32, documented in `docs/wasm.md`, not published).

## 0.1.0

- Shared API: sealed `Float` for f32 and f64 through `libm`, checked `Error`, `Complex`,
  `Polarization` and `Layer`; `no_std`, no allocation and no unsafe code.
- All 30 functions are available at the crate root and through their modules.
- `angles`: `brewster_angle`, `critical_angle`, `refraction_angle`.
- `color`: `tristimulus`, `chromaticity`, `cielab`.
- `ellipsometry`: `ellipsometric_angles`, `pseudo_dielectric`.
- `film`: `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`.
- `incoherent`: `internal_transmittance`, `cascade_reflectance`, `cascade_transmittance`, `slab_reflectance`, `slab_transmittance`.
- `interface`: `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`.
- `quarterwave`: `quarter_wave_thickness`, `bragg_reflectance`, `bragg_bandwidth`.
- `stack`: `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`.
- Generated mpmath oracle fixtures (two independent routes), numpy textbook-form checks and
  property tests for both float types; deterministic validation report with measured errors and bounds.
- Fixture, specification and lint standard v1 checks, Rust tests in std and no_std modes,
  documentation and optional microcontroller build in the offline gate.
- Release function table, citation metadata and owner checklist; publication remains disabled.
