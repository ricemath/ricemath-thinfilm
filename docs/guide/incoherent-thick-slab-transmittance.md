# Compute incoherent thick-slab transmittance

Compute the transmittance and reflectance (T, R, dimensionless) of a thick plate without interference, such as a glass window or a wafer under broad-band light, with `slab_transmittance` and `slab_reflectance`, which sum the multiple reflections as intensities.

## Compute transmittance of an absorbing 1 mm plate

```rust
use ricemath_thinfilm::{Complex, Layer, Polarization};
use ricemath_thinfilm::{internal_transmittance, slab_reflectance, slab_transmittance};
// Index n + i k; thickness 1 mm written in nm, like the wavelength.
let slab = Layer::new(Complex::new(1.5_f64, 1e-6), 1.0e6);
let wavelength = 550.0; // nm
let angle = 0.0; // radians
let t = slab_transmittance(Polarization::S, 1.0, slab, 1.0, wavelength, angle)?;
let r = slab_reflectance(Polarization::S, 1.0, slab, 1.0, wavelength, angle)?;
let a = internal_transmittance(slab, 0.0, wavelength)?; // xi = 0 at normal incidence
println!("T = {t:.6}, R = {r:.6}, single pass = {a:.6}");
assert!(t < a && t + r < 1.0);
Ok(())
```

For coated or measured surfaces, give the surface fractions to `cascade_reflectance(Rf, Tf, Rf', Tf', Rb, a)` and `cascade_transmittance(Tf, Rf', Rb, Tb, a)`. A prime means from inside the layer.

## Inputs and ranges

| Input | Unit | Valid range | Outside the range (`InvalidInput` name) |
|---|---|---|---|
| `ambient`, `exit` | none | real, finite, > 0 | `ambient`, `exit` |
| `slab` or `layer`: index | none | n > 0, k >= 0, finite | `slab` or `layer` |
| `slab` or `layer`: thickness | length | finite, >= 0 | `slab` or `layer` |
| `wavelength` | length (same as thickness) | finite, > 0 | `wavelength` |
| `angle` | radians | 0 <= angle < pi/2 | `angle` |
| `tangential_index` | none | finite, >= 0 | `tangential_index` |
| each cascade argument | none | in [0, 1] | the argument name |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. `Error::NoValue { reason }` means the reflection series does not converge (1 - Rf' Rb a^2 <= 0), there is no energy flux, or the result is not finite. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). Not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `internal_transmittance` | 0.199 / 16 | 0.242 / 16 |
| `cascade_reflectance` | 0.072 / 16 | 0.053 / 16 |
| `cascade_transmittance` | 0.135 / 16 | 0.104 / 16 |
| `slab_reflectance` | 1.018 / 16 | 0.753 / 16 |
| `slab_transmittance` | 2.823 / 16 | 0.977 / 16 |

## Avoid these pitfalls

- k is the extinction coefficient, not an absorption coefficient per length.
- Thickness and wavelength share one unit: 1 mm is 1e6 when the wavelength is in nm.
- Pass percent values as fractions: 4 % is 0.04.
- The slab is bare. Mixed stacks of coherent films and an incoherent layer have no single function in this release.
- A very thick absorbing slab gives a = 0 in the limit, so R is the front reflectance.
- With `f32`, eps is 2^-23, so a very small k or 1 - T loses digits.

## Related

- [Coherent film and multilayer reflectance](film-and-multilayer-reflectance.md)
- [Fresnel coefficients](fresnel-coefficients-and-interface-reflectance.md); formulas and citations in the [spec](../../spec/incoherent.yaml).
