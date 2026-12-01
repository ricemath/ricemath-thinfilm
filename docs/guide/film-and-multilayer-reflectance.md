# Compute film and multilayer reflectance with the Airy formula

Compute the reflectance, transmittance and absorptance (R, T, A, dimensionless) of a thin film or a coherent multilayer coating: use `film_reflectance` (Airy formula) for one film and `stack_reflectance` (Airy recursion) for any number of layers, in s or p polarization.

## Compute reflectance of a coating on glass

```rust
use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
use ricemath_thinfilm::{stack_absorptance, stack_reflectance, stack_transmittance};
let glass = Complex::real(1.5_f64); // substrate index, dimensionless
let film = Layer::new(Complex::real(1.38), 100.0); // index, thickness in nm
let wavelength = 550.0; // vacuum wavelength in nm
let angle = 0.0; // angle of incidence in radians
let one = film_reflectance(Polarization::S, 1.0, film, glass, wavelength, angle)?;
// The first layer of the slice faces the ambient medium.
let layers = [film, Layer::new(Complex::real(2.1), 65.0)];
let r = stack_reflectance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
let t = stack_transmittance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
let a = stack_absorptance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
println!("film R = {one:.6}; stack R = {r:.6}, T = {t:.6}, A = {a:.2e}");
assert!(a.abs() < 1e-14);
Ok(())
```

`film_reflection`, `film_transmission`, `stack_reflection` and `stack_transmission` return the complex amplitudes r and t.

## Inputs and ranges

| Input | Unit | Valid range | Outside the range (`InvalidInput` name) |
|---|---|---|---|
| `ambient` | none | real, finite, > 0 | `ambient` |
| `film` or `layers`: index | none | n > 0, k >= 0, finite | `film` or `layers` |
| `film` or `layers`: thickness | length | finite, >= 0 | `film` or `layers` |
| `substrate` | none | n > 0, k >= 0, finite | `substrate` |
| `wavelength` | length (same as thickness) | finite, > 0 | `wavelength` |
| `angle` | radians | 0 <= angle < pi/2 | `angle` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. `Error::NoValue { reason }` follows the interface rules: a zero denominator, no energy flux, or a result that is not finite. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). Not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `film_reflection` | 1.005 / 16 | 0.982 / 16 |
| `film_transmission` | 1.250 / 16 | 1.370 / 16 |
| `film_reflectance` | 2.000 / 16 | 1.273 / 16 |
| `film_transmittance` | 46.499 / 256 | 28.494 / 128 |
| `stack_reflection` | 1.673 / 16 | 0.948 / 16 |
| `stack_transmission` | 2.866 / 16 | 1.595 / 16 |
| `stack_reflectance` | 2.000 / 16 | 1.000 / 16 |
| `stack_transmittance` | 2.532 / 16 | 2.438 / 16 |
| `stack_absorptance` | 2.250 / 16 | 1.500 / 16 |

## Avoid these pitfalls

- Give thickness and wavelength in one unit; nm with um gives a wrong answer, not an error.
- An empty `layers` slice is the bare interface; a layer of thickness 0 changes nothing.
- Layers are coherent. For a thick plate use the [incoherent slab](incoherent-thick-slab-transmittance.md).
- A = 1 - R - T is a difference: for a lossless stack it can be a small nonzero number.
- The transmittance of a thick metal layer underflows, also in `f64`. The recursion has no e^(-i beta), so it does not overflow there.
- Indices are caller values; the crate has no dispersion model. A wavelength sweep is your loop.

## Related

- `stack_layer_absorptance` and `stack_layer_absorptances`: absorptance of each layer ([spec](../../spec/layer_abs.yaml); not in the validation report).
- [Fresnel coefficients](fresnel-coefficients-and-interface-reflectance.md); method sources in the [stack spec](../../spec/stack.yaml): Born and Wolf, F. Abeles (not read).
