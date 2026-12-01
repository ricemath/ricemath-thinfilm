# ricemath-thinfilm

Thin-film optics in Rust for `f32` and `f64`: the normal index and the Fresnel coefficients of one
interface; the Airy formula of one film; the amplitude coefficients, the reflectance, the transmittance
and the absorptance of a coherent multilayer stack; incoherent thick slabs; the ellipsometric angles and
the pseudo dielectric function; the Brewster, critical and refraction angles; quarter-wave mirrors; and the
colour of a film (tristimulus values with caller weights, chromaticity, CIELAB). Every optical function
works for `s` and `p` polarization at any angle of incidence and with complex refractive indices of
absorbing media. `no_std`, no allocation (a stack is a slice of the caller), no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: 0.1.0 ready for the owner's publish

All 30 functions are implemented and re-exported at the crate root. Release preparation includes
the validation report and [owner checklist](docs/release-checklist-0.1.md). Nothing is published;
the crate retains `publish = false`.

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

Errors below come from [the validation report](docs/validation-report.json), not a uniform relative
error guarantee. Each cell is **largest measured error / bound k**, in units of `eps * scale`:
`abs(y - oracle) <= k * eps * scale`, with `eps = 2^-52` (f64) or `2^-23` (f32).
`scale` is the fixture sensitivity scale defined in [PLAN.md](PLAN.md) (C8). Complex and array
outputs are checked component by component. Report values are rounded to three decimal places.
These measurements cover the generated fixtures; they do not certify every possible input.

| Function | What it gives | Stated range | f64 error / k | f32 error / k |
|---|---|---|---|---|
| `bragg_bandwidth` | Fractional high-reflectance bandwidth | [quarterwave](#range-quarterwave) | 0.500 / 16 | 0.796 / 16 |
| `bragg_reflectance` | Design-wavelength mirror reflectance | [quarterwave](#range-quarterwave) | 0.363 / 16 | 0.433 / 16 |
| `brewster_angle` | Brewster angle (radians) | [angles](#range-angles) | 0.361 / 16 | 0.156 / 16 |
| `cascade_reflectance` | Two-surface incoherent reflectance R | [incoherent](#range-incoherent) | 0.072 / 16 | 0.053 / 16 |
| `cascade_transmittance` | Two-surface incoherent transmittance T | [incoherent](#range-incoherent) | 0.135 / 16 | 0.104 / 16 |
| `chromaticity` | Chromaticity x and y | [color](#range-color) | 0.337 / 16 | 0.335 / 16 |
| `cielab` | CIELAB L*, a*, b* | [color](#range-color) | 0.259 / 16 | 0.360 / 16 |
| `critical_angle` | Critical angle (radians) | [angles](#range-angles) | 0.169 / 16 | 0.318 / 16 |
| `ellipsometric_angles` | Ellipsometric psi and delta (radians) | [ellipsometry](#range-ellipsometry) | 0.276 / 16 | 0.223 / 16 |
| `film_reflectance` | Film power reflectance R | [film](#range-film) | 2.000 / 16 | 1.273 / 16 |
| `film_reflection` | Film reflection amplitude r | [film](#range-film) | 1.005 / 16 | 0.982 / 16 |
| `film_transmission` | Film transmission amplitude t | [film](#range-film) | 1.250 / 16 | 1.370 / 16 |
| `film_transmittance` | Film power transmittance T | [film](#range-film) | 46.499 / 256 | 28.494 / 128 |
| `fresnel_reflection` | Interface reflection amplitude r | [interface](#range-interface) | 5.066 / 32 | 1.209 / 16 |
| `fresnel_transmission` | Interface transmission amplitude t | [interface](#range-interface) | 0.328 / 16 | 0.545 / 16 |
| `interface_reflectance` | Interface power reflectance R | [interface](#range-interface) | 5.066 / 32 | 1.500 / 16 |
| `interface_transmittance` | Interface power transmittance T | [interface](#range-interface) | 1.392 / 16 | 1.678 / 16 |
| `internal_transmittance` | Internal intensity attenuation | [incoherent](#range-incoherent) | 0.199 / 16 | 0.242 / 16 |
| `normal_index` | Forward normal index q | [interface](#range-interface) | 0.478 / 16 | 0.320 / 16 |
| `pseudo_dielectric` | Two-phase pseudo dielectric function | [ellipsometry](#range-ellipsometry) | 0.215 / 16 | 0.211 / 16 |
| `quarter_wave_thickness` | Quarter-wave layer thickness | [quarterwave](#range-quarterwave) | 0.222 / 16 | 0.171 / 16 |
| `refraction_angle` | Refraction angle (radians) | [angles](#range-angles) | 0.226 / 16 | 0.275 / 16 |
| `slab_reflectance` | Bare thick-slab reflectance R | [incoherent](#range-incoherent) | 1.018 / 16 | 0.753 / 16 |
| `slab_transmittance` | Bare thick-slab transmittance T | [incoherent](#range-incoherent) | 2.823 / 16 | 0.977 / 16 |
| `stack_absorptance` | Stack total absorptance A = 1 - R - T | [stack](#range-stack) | 2.250 / 16 | 1.500 / 16 |
| `stack_reflectance` | Stack power reflectance R | [stack](#range-stack) | 2.000 / 16 | 1.000 / 16 |
| `stack_reflection` | Stack reflection amplitude r | [stack](#range-stack) | 1.673 / 16 | 0.948 / 16 |
| `stack_transmission` | Stack transmission amplitude t | [stack](#range-stack) | 2.866 / 16 | 1.595 / 16 |
| `stack_transmittance` | Stack power transmittance T | [stack](#range-stack) | 2.532 / 16 | 2.438 / 16 |
| `tristimulus` | Weighted spectrum XYZ | [color](#range-color) | 0.649 / 16 | 0.552 / 16 |

Ranges below reproduce `range_note` from each specification. Conditions apply to the arguments
of the named function; indices are passive (`n > 0`, `k >= 0`). All required numeric inputs are finite.

### Range angles

From [spec/angles.yaml](spec/angles.yaml): indices finite and > 0; 0 <= angle < pi/2 (else InvalidInput angle); NoValue when n2 >= n1 (critical angle) or n1 sin(theta)/n2 > 1 (refraction)

### Range color

From [spec/color.yaml](spec/color.yaml): spectrum not empty and finite; each weight slice of the same length and finite (else InvalidInput with the name); xyz finite (chromaticity) or finite and >= 0 (cielab); white finite and > 0; NoValue when sum(y) = 0, X + Y + Z = 0 or a result that is not finite

### Range ellipsometry

From [spec/ellipsometry.yaml](spec/ellipsometry.yaml): r_p, r_s with finite parts (else InvalidInput with the name); ambient finite and > 0; 0 < angle < pi/2 (else InvalidInput angle); NoValue when r_p or r_s is 0, rho = -1, or a result that is not finite

### Range film

From [spec/film.yaml](spec/film.yaml): ambient finite and > 0; film index valid and thickness finite and >= 0 (else InvalidInput film); substrate index valid; wavelength finite and > 0; 0 <= angle < pi/2 (else InvalidInput angle); NoValue as the interface module

### Range incoherent

From [spec/incoherent.yaml](spec/incoherent.yaml): layer and slab: index valid, thickness finite and >= 0; tangential index finite and >= 0; ambient, exit, wavelength finite and > 0; each cascade argument finite and in [0, 1] (else InvalidInput with the name); 0 <= angle < pi/2; NoValue when 1 - Rf' Rb a^2 <= 0, no energy flux, or a result that is not finite

### Range interface

From [spec/interface.yaml](spec/interface.yaml): indices: real part finite and > 0, imaginary part finite and >= 0; tangential index finite and >= 0 (else InvalidInput with the name); NoValue for a zero denominator, no energy flux in the incident medium, or a result that is not finite

### Range quarterwave

From [spec/quarterwave.yaml](spec/quarterwave.yaml): indices, wavelength, ambient, substrate finite and > 0; tangential index finite and >= 0 (else InvalidInput with the name); NoValue when xi >= n or a result that is not finite

### Range stack

From [spec/stack.yaml](spec/stack.yaml): ambient finite and > 0; each layer index valid and each thickness finite and >= 0 (else InvalidInput layers); substrate index valid; wavelength finite and > 0; 0 <= angle < pi/2 (else InvalidInput angle); NoValue as the interface module

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
