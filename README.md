# ricemath-thinfilm

This crate calculates thin-film reflectance, transmittance and ellipsometry in Rust.
It is for engineers and scientists.
It uses Fresnel coefficients, the Airy formula and coherent multilayer recursion.
It also calculates CIE colour values and quarter-wave designs.

- It supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It supports `f32` and `f64`.
- It gives the same bits on every platform, because `libm` does the transcendental math.

## Install

Run this command:

```sh
cargo add ricemath-thinfilm
```

Or add this line under `[dependencies]` in `Cargo.toml`:

```toml
ricemath-thinfilm = "0.1"
```

For `no_std`, disable the default `std` feature:

```toml
ricemath-thinfilm = { version = "0.1", default-features = false }
```

## Example

This example calculates power reflectance at normal incidence.
The film has zero thickness, so the result is that of the air/glass interface.

```rust
use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
// All lengths below are in nanometres; the incidence angle is in radians.
let ambient = 1.0_f64;
let substrate = Complex::real(1.5);
let film = Layer::new(Complex::real(1.0), 0.0);
let wavelength = 550.0;
let angle = 0.0;
let reflectance = film_reflectance(Polarization::S, ambient, film, substrate, wavelength, angle)?;
assert!((reflectance - 0.04).abs() < 1e-15);
Ok(())
```

Put this code in a function that returns `Result<(), ricemath_thinfilm::Error>`.
Use `Polarization::S` or `Polarization::P`.
You supply the refractive indices, dispersion and colour weights.

## What you can calculate

See the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Fresnel coefficients and interface reflectance](docs/guide/fresnel-coefficients-and-interface-reflectance.md)
- [Film and multilayer reflectance with the Airy formula](docs/guide/film-and-multilayer-reflectance.md)
- [Incoherent thick-slab transmittance](docs/guide/incoherent-thick-slab-transmittance.md)
- [Ellipsometric angles and the pseudo dielectric function](docs/guide/ellipsometric-angles-and-pseudo-dielectric.md)
- [Brewster, critical and refraction angles](docs/guide/brewster-critical-and-refraction-angles.md)
- [CIE tristimulus values, chromaticity and CIELAB](docs/guide/cie-tristimulus-chromaticity-and-cielab.md)
- [Quarter-wave coatings and Bragg mirrors](docs/guide/quarter-wave-coatings-and-bragg-mirrors.md)

## Find a function

[src/lib.rs](src/lib.rs) re-exports all 30 free functions below.
Every call returns `Result<value, Error>`.
Indices, amplitudes and power fractions are dimensionless.
`N = n + i k` is a refractive index.
`xi = n0 sin(theta0)` is the tangential index (dimensionless).
`d` and the vacuum wavelength `lambda` use the same length unit, which you choose.
The incidence angle `theta` is in radians.
Film and stack inputs include polarization, lossless ambient index and substrate index.
Slab inputs include polarization and lossless ambient and exit indices.

The error columns show **largest oracle error / bound k**, in units of `eps * scale`.
See [accuracy and validation](#check-accuracy-and-validation) for their limits.

| Function | Returns (units) | Main inputs (units) | f64 error / k | f32 error / k | Method or note |
|---|---|---|---|---|---|
| `bragg_bandwidth` | Fractional high-reflectance bandwidth (dimensionless) | high, low indices (dimensionless) | 0.500 / 16 | 0.796 / 16 | Full band width in lambda0/lambda, not wavelength units. |
| `bragg_reflectance` | Design-wavelength mirror reflectance (dimensionless) | high, low, ambient, substrate indices; pair count (dimensionless) | 0.363 / 16 | 0.433 / 16 | Normal incidence at design wavelength; high-index layer first. |
| `brewster_angle` | Brewster angle (radians) (rad) | n1, n2 (dimensionless) | 0.361 / 16 | 0.156 / 16 | Lossless media; p reflection vanishes. |
| `cascade_reflectance` | Two-surface incoherent reflectance R (dimensionless) | Rf, Tf, reverse Rf, reverse Tf, Rb, attenuation (dimensionless) | 0.072 / 16 | 0.053 / 16 | Incoherent intensity series of two surfaces. |
| `cascade_transmittance` | Two-surface incoherent transmittance T (dimensionless) | Tf, reverse Rf, Rb, Tb, attenuation (dimensionless) | 0.135 / 16 | 0.104 / 16 | Incoherent intensity series of two surfaces. |
| `chromaticity` | Chromaticity x and y (dimensionless) | XYZ (relative tristimulus units) | 0.337 / 16 | 0.335 / 16 | Normalizes by X + Y + Z. |
| `cielab` | CIELAB L*, a*, b* (dimensionless CIELAB coordinates) | XYZ and white point (same relative units) | 0.259 / 16 | 0.360 / 16 | CIE 15 CIELAB relative to caller white. |
| `critical_angle` | Critical angle (radians) (rad) | n1, n2 (dimensionless) | 0.169 / 16 | 0.318 / 16 | Requires n1 > n2. |
| `ellipsometric_angles` | Ellipsometric psi and delta (radians) (rad) | r_p, r_s (dimensionless complex amplitudes) | 0.276 / 16 | 0.223 / 16 | Returns [psi, delta]; rho = r_p/r_s. |
| `film_reflectance` | Film power reflectance R (dimensionless) | N (dimensionless), d and lambda (length); theta (rad) | 2.000 / 16 | 1.273 / 16 | Airy formula; absorbing film and substrate allowed. |
| `film_reflection` | Film reflection amplitude r (dimensionless) | N (dimensionless), d and lambda (length); theta (rad) | 1.005 / 16 | 0.982 / 16 | Airy formula; absorbing film and substrate allowed. |
| `film_transmission` | Film transmission amplitude t (dimensionless) | N (dimensionless), d and lambda (length); theta (rad) | 1.250 / 16 | 1.370 / 16 | Airy formula; absorbing film and substrate allowed. |
| `film_transmittance` | Film power transmittance T (dimensionless) | N (dimensionless), d and lambda (length); theta (rad) | 46.499 / 256 | 28.494 / 128 | Airy formula; absorbing film and substrate allowed. |
| `fresnel_reflection` | Interface reflection amplitude r (dimensionless) | polarization; incident N, transmitted N, xi (dimensionless) | 5.066 / 32 | 1.209 / 16 | Born and Wolf p convention; r_p = -r_s at normal incidence. |
| `fresnel_transmission` | Interface transmission amplitude t (dimensionless) | polarization; incident N, transmitted N, xi (dimensionless) | 0.328 / 16 | 0.545 / 16 | Born and Wolf p convention; r_p = -r_s at normal incidence. |
| `interface_reflectance` | Interface power reflectance R (dimensionless) | polarization; incident N, transmitted N, xi (dimensionless) | 5.066 / 32 | 1.500 / 16 | Born and Wolf p convention; r_p = -r_s at normal incidence. |
| `interface_transmittance` | Interface power transmittance T (dimensionless) | polarization; incident N, transmitted N, xi (dimensionless) | 1.392 / 16 | 1.678 / 16 | Born and Wolf p convention; r_p = -r_s at normal incidence. |
| `internal_transmittance` | Internal intensity attenuation (dimensionless) | layer N (dimensionless), d and lambda (length); xi (dimensionless) | 0.199 / 16 | 0.242 / 16 | Single-pass attenuation; excludes surfaces. |
| `normal_index` | Forward normal index q (dimensionless) | N, xi (dimensionless) | 0.478 / 16 | 0.320 / 16 | Forward branch of sqrt((N - xi)(N + xi)). |
| `pseudo_dielectric` | Two-phase pseudo dielectric function (dimensionless) | r_p, r_s, ambient index (dimensionless); theta (rad) | 0.215 / 16 | 0.211 / 16 | Azzam and Bashara two-phase inversion. |
| `quarter_wave_thickness` | Quarter-wave layer thickness (same length unit as lambda) | index, xi (dimensionless); lambda (length) | 0.222 / 16 | 0.171 / 16 | Requires a propagating wave. |
| `refraction_angle` | Refraction angle (radians) (rad) | n1, n2 (dimensionless); theta (rad) | 0.226 / 16 | 0.275 / 16 | Snell refraction for lossless media. |
| `slab_reflectance` | Bare thick-slab reflectance R (dimensionless) | slab N (dimensionless), d and lambda (length); theta (rad) | 1.018 / 16 | 0.753 / 16 | Bare incoherent slab; no film interference. |
| `slab_transmittance` | Bare thick-slab transmittance T (dimensionless) | slab N (dimensionless), d and lambda (length); theta (rad) | 2.823 / 16 | 0.977 / 16 | Bare incoherent slab; no film interference. |
| `stack_absorptance` | Stack total absorptance A = 1 - R - T (dimensionless) | layer slice: N (dimensionless), d (length); lambda (length), theta (rad) | 2.250 / 16 | 1.500 / 16 | A = 1 - R - T in layers; substrate entry counts as T. |
| `stack_reflectance` | Stack power reflectance R (dimensionless) | layer slice: N (dimensionless), d (length); lambda (length), theta (rad) | 2.000 / 16 | 1.000 / 16 | Airy recursion; first layer faces ambient; empty slice is an interface. |
| `stack_reflection` | Stack reflection amplitude r (dimensionless) | layer slice: N (dimensionless), d (length); lambda (length), theta (rad) | 1.673 / 16 | 0.948 / 16 | Airy recursion; first layer faces ambient; empty slice is an interface. |
| `stack_transmission` | Stack transmission amplitude t (dimensionless) | layer slice: N (dimensionless), d (length); lambda (length), theta (rad) | 2.866 / 16 | 1.595 / 16 | Airy recursion; first layer faces ambient; empty slice is an interface. |
| `stack_transmittance` | Stack power transmittance T (dimensionless) | layer slice: N (dimensionless), d (length); lambda (length), theta (rad) | 2.532 / 16 | 2.438 / 16 | Airy recursion; first layer faces ambient; empty slice is an interface. |
| `tristimulus` | Weighted spectrum XYZ (relative units, perfect reflector Y = 100) | spectrum (dimensionless), x/y/z weights (common unit) | 0.649 / 16 | 0.552 / 16 | CIE weighted sums; perfect reflector Y = 100. |

## Handle errors and choose input types

`Error` is non-exhaustive, so match it with a fallback arm.
`Error::InvalidInput { name, reason }` identifies the first invalid argument in signature order.
`Error::NoValue { reason }` means that valid inputs give an undefined or nonfinite result.
All required numeric inputs are finite.
Nonfinite computed results give NoValue.
The module specifications give the complete domains:

- [Interfaces](spec/interface.yaml): finite indices with n > 0 and k >= 0; finite xi >= 0.
  NoValue covers zero denominators, absent incident energy flux and nonfinite results.
- [Films](spec/film.yaml) and [stacks](spec/stack.yaml): positive ambient and wavelength;
  passive layer/substrate indices; thickness >= 0; 0 <= theta < pi/2.
  Invalid layers name `film` or `layers`. Transmittance uses the interface flux rules.
- [Incoherent layers](spec/incoherent.yaml): the same layer and angle rules; positive exit index;
  cascade fractions in [0, 1]. A nonpositive reflection-series denominator gives NoValue.
- [Angles](spec/angles.yaml): positive real indices; 0 <= theta < pi/2.
  `critical_angle` gives NoValue for n2 >= n1.
  `refraction_angle` gives NoValue under total internal reflection.
- [Ellipsometry](spec/ellipsometry.yaml): finite coefficients; positive ambient;
  0 < theta < pi/2 for `pseudo_dielectric`.
  `ellipsometric_angles` gives NoValue if either coefficient is zero.
  The inversion gives NoValue if r_s is zero or rho = -1.
- [Colour](spec/color.yaml): nonempty finite spectrum and finite weight slices of equal length;
  chromaticity requires finite XYZ; CIELAB requires nonnegative XYZ and positive white components.
  A zero sum of y weights or XYZ gives NoValue in the related function.
- [Quarter-wave design](spec/quarterwave.yaml): positive real indices and wavelength; xi >= 0.
  `quarter_wave_thickness` gives NoValue for xi >= index.

The time convention is `exp(-i omega t)`, with passive complex indices `n + i k`.
The crate has no built-in refractive-index, illuminant or colour-matching tables.

The sealed `Float` trait supports `f32` and `f64`.
For type inference, add a suffix such as `1.0_f32` or `1.0_f64`.
`Complex<T>` and `Layer<T>` use the same type.

## Check accuracy and validation

The [validation report](docs/validation-report.json) records 30 functions.
It has 3,523 f64 rows (506 error rows) and 3,435 f32 rows (510 error rows).

- Route O compares against mpmath at 60 digits (120 for cancellation cases).
- Independent route S must agree during fixture generation.
- Route X checks numpy float64 textbook forms on 2,912 f64 rows and 2,820 f32 rows.
  It is a coarse check, and it excludes overflow cases.
- Route P checks properties such as lossless R + T = 1, stack reductions and colour white points.
  The report has no P counts.

The bound is abs(y - oracle) <= k * eps * scale, with eps = 2^-52 (f64) or 2^-23 (f32).
[PLAN.md, C8](PLAN.md) gives the sensitivity scale.
Complex and array components have separate checks.
The table shows rounded fixture measurements, not a bound for every input.
We claim no speed measurement.

## Other languages

### Python

The repository of this crate also contains a binding over the Rust crate for Python.
The Python package name is `pyrmaththinfilm`.
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate for C.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the WebAssembly module for JavaScript.
Install it with `npm install @ricemath/thinfilm`.
Status: complete, not yet published.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go.
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl.
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel.
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specifications record these optics citations with `read: none` and `locator: missing`:

- M. Born and E. Wolf, *Principles of Optics*: Fresnel coefficients and stratified media ([interface spec](spec/interface.yaml)).
- F. Abeles, matrix method of stratified media; S. J. Byrnes, multilayer notes and `tmm` ([stack spec](spec/stack.yaml)). The package was not read, installed or run.
- R. M. A. Azzam and N. M. Bashara, *Ellipsometry and Polarized Light*: two-phase inversion ([ellipsometry spec](spec/ellipsometry.yaml)).
- H. A. Macleod, *Thin-Film Optical Filters*: quarter-wave stacks and band width ([quarter-wave spec](spec/quarterwave.yaml)).
- CIE 15 colorimetry: tristimulus sums and CIELAB ([colour spec](spec/color.yaml)); no CIE table is included.

The specs also list mpmath 1.4.1 (BSD-3-Clause), `read: none`, with the recorded locator
“routes O and S of the generator; documentation only”. [PROVENANCE.md](PROVENANCE.md) records
mpmath and numpy 2.5.5 (BSD-3-Clause) as oracle value sources, and distinguishes those calculations
from reading source text. The Rust implementation was written from the mathematical relations.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
