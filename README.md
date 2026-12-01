# ricemath-thinfilm

Thin-film optics in Rust for `f32` and `f64`: the normal index and the Fresnel coefficients of one
interface; the Airy formula of one film; the amplitude coefficients, the reflectance, the transmittance
and the absorptance of a coherent multilayer stack; incoherent thick slabs; the ellipsometric angles and
the pseudo dielectric function; the Brewster, critical and refraction angles; quarter-wave mirrors; and the
colour of a film (tristimulus values with caller weights, chromaticity, CIELAB). Every optical function
works for `s` and `p` polarization at any angle of incidence and with complex refractive indices of
absorbing media. `no_std`, no allocation (a stack is a slice of the caller), no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the interface functions, the oracle fixtures of every planned
function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing
is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy float64 of the textbook forms, and by properties. Each tolerance is measured for the
stated method and is tight enough that the textbook forms fail where they overflow or cancel (the transfer
matrix of a thick metal layer, the power of a quarter-wave mirror with many pairs, the modulus of a tiny
reflection coefficient in `f32`, the lightness of a very dark colour).

```rust
use ricemath_thinfilm::{Complex, Polarization, interface_reflectance};

// Air to glass at normal incidence: R = ((1 - 1.5) / (1 + 1.5))^2 = 0.04.
let air = Complex::new(1.0_f64, 0.0);
let glass = Complex::new(1.5, 0.0);
let r = interface_reflectance(Polarization::S, air, glass, 0.0).unwrap();
assert!((r - 0.04).abs() < 1e-16);
```

Conventions: time factor `exp(-i omega t)`; a complex index `n + i k` with `k >= 0`; the tangential index
`xi = n0 sin(theta0)`; the `p` convention of Born and Wolf (`r_p = -r_s` at normal incidence). The thickness
and the wavelength are in one length unit of the caller; angles in radians.

## Data: caller inputs

The crate holds no table: refractive indices (and their dispersion), colour-matching functions and
illuminants are inputs that the caller takes from a source of its choice. The sibling crate
`ricemath-materials-optical` (planned) will give dispersion models.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
