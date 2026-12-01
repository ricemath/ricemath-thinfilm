# Compute Fresnel coefficients and interface reflectance

Compute the Fresnel reflection and transmission coefficients (r, t) and the power reflectance and transmittance (R, T, dimensionless) of one plane interface for s (TE) and p (TM) polarization with `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance` and `interface_transmittance`.

## Compute R and T for air to glass at 45 degrees

```rust
use ricemath_thinfilm::{Complex, Polarization, interface_reflectance, interface_transmittance};
let air = Complex::real(1.0_f64); // index, dimensionless
let glass = Complex::real(1.5); // index, dimensionless
let angle = 45.0_f64.to_radians(); // from the normal, in radians
let xi = air.re * angle.sin(); // tangential index n0 sin(theta0)
let r = interface_reflectance(Polarization::S, air, glass, xi)?;
let t = interface_transmittance(Polarization::S, air, glass, xi)?;
println!("R_s = {r:.6}, T_s = {t:.6}");
assert!((r + t - 1.0).abs() < 1e-15);
Ok(())
```

`fresnel_reflection` and `fresnel_transmission` take the same arguments and return the complex amplitudes. `normal_index(index, xi)` returns q = sqrt(N^2 - xi^2).

## Inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `polarization` | - | `S` or `P` | - |
| `incident` (N = n + i k) | none | n > 0, k >= 0, finite | `InvalidInput` `incident` |
| `transmitted` (N = n + i k) | none | n > 0, k >= 0, finite | `InvalidInput` `transmitted` |
| `tangential_index` (xi) | none | finite, >= 0 | `InvalidInput` `tangential_index` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. `Error::NoValue { reason }` means a zero denominator, no energy flux in the incident medium (for example an evanescent incident wave), or a result that is not finite. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale, from the [validation report](../validation-report.json). See [PLAN.md, C8](../../PLAN.md) for the scale. These are fixture measurements, not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `fresnel_reflection` | 5.066 / 32 | 1.209 / 16 |
| `fresnel_transmission` | 0.328 / 16 | 0.545 / 16 |
| `interface_reflectance` | 5.066 / 32 | 1.500 / 16 |
| `interface_transmittance` | 1.392 / 16 | 1.678 / 16 |
| `normal_index` | 0.478 / 16 | 0.320 / 16 |

## Avoid these pitfalls

- The fourth argument is not an angle. It is xi = n0 sin(theta0), the same in every medium (Snell's law).
- `sin` takes radians: convert degrees with `to_radians`.
- Absorption is a positive k (time factor exp(-i omega t)).
- The p convention is that of Born and Wolf: r_p = -r_s at normal incidence.
- T is a ratio of normal energy fluxes, not |t|^2. R + T = 1 holds for lossless media.
- With `f32`, eps is 2^-23 instead of 2^-52.

Source of the formulas as cited by the [spec](../../spec/interface.yaml): M. Born and E. Wolf, *Principles of Optics* (not read; no locator).

## Related

- [Film and multilayer reflectance](film-and-multilayer-reflectance.md)
- [Brewster, critical and refraction angles](brewster-critical-and-refraction-angles.md)
