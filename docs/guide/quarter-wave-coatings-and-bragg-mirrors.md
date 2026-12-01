# Design quarter-wave coatings and Bragg mirrors

Compute quarter-wave coating thickness (in your wavelength unit), Bragg mirror reflectance and fractional stop-band width (dimensionless) for lossless layers with `quarter_wave_thickness`, `bragg_reflectance` and `bragg_bandwidth`.

## Size a high/low pair and check its design reflectance

```rust
use ricemath_thinfilm::{Complex, Layer, Polarization, stack_reflectance};
use ricemath_thinfilm::{bragg_bandwidth, bragg_reflectance, quarter_wave_thickness};
let wavelength = 600.0_f64; // vacuum wavelength in nm
let high = 2.0; // lossless indices, dimensionless
let low = 1.5;
let d_high = quarter_wave_thickness(high, wavelength, 0.0)?; // xi = 0
let d_low = quarter_wave_thickness(low, wavelength, 0.0)?;
let layers = [
    Layer::new(Complex::real(high), d_high), // faces ambient
    Layer::new(Complex::real(low), d_low),
];
let mirror = bragg_reflectance(high, low, 1, 1.0, 1.5)?;
let explicit = stack_reflectance(
    Polarization::S, 1.0, &layers, Complex::real(1.5), wavelength, 0.0,
)?;
let bandwidth = bragg_bandwidth(high, low)?;
assert!((mirror - explicit).abs() < 1e-14);
assert_eq!(d_low.to_bits(), 100.0_f64.to_bits());
assert!(bandwidth > 0.0);
Ok(())
```

At normal incidence, d = lambda / (4 n). For oblique incidence, thickness uses d = lambda / (4 sqrt(n^2 - xi^2)), where xi = n0 sin(theta0). The Bragg reflectance shortcut applies at normal incidence and the design wavelength only.

## Inputs and ranges

| Input | Unit | Valid range | Outside the range (`InvalidInput` name) |
|---|---|---|---|
| `index`, `high`, `low` | none | real, finite, > 0 | the argument name |
| `wavelength` | caller length unit | finite, > 0 | `wavelength` |
| `tangential_index` (xi) | none | finite, >= 0 | `tangential_index` |
| `pairs` | count | `u32`; zero is allowed | enforced by type |
| `ambient`, `substrate` | none | real, finite, > 0 | the argument name |

The mirror is `(high low)^pairs`, with the high-index layer next to the ambient. Zero pairs gives the bare substrate. Equal layer indices give the bare-substrate reflectance and zero band width.

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument in signature order. `quarter_wave_thickness` gives `Error::NoValue` when xi >= index: no propagating wave exists. All three functions give `NoValue` for a nonfinite result. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). These are fixture measurements, not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `quarter_wave_thickness` | 0.222 / 16 | 0.171 / 16 |
| `bragg_reflectance` | 0.363 / 16 | 0.433 / 16 |
| `bragg_bandwidth` | 0.500 / 16 | 0.796 / 16 |

## Avoid these pitfalls

- The band width is the full width in g = lambda0 / lambda, not a width in nm. It is not the finite mirror's wavelength scan.
- `tangential_index` is not an angle. Pass zero at normal incidence.
- Keep thickness and wavelength in one unit. Indices are real; these shortcuts exclude absorption.
- Use `stack_reflectance` with an explicit layer slice for other wavelengths, angles or layer orders.
- The reflectance uses a `tanh` form to avoid the textbook power overflow for large pair counts.
- With `f32`, eps is 2^-23; input rounding near xi = index matters for thickness.

## Related

- [Film and multilayer reflectance](film-and-multilayer-reflectance.md)
- [Guide index and function map](index.md)
- The [quarter-wave spec](../../spec/quarterwave.yaml) cites H. A. Macleod, *Thin-Film Optical Filters* (not read; no locator).
