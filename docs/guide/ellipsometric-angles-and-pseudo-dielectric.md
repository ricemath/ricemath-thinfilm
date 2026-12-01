# Compute ellipsometric angles and the pseudo dielectric function

Compute the ellipsometry angles psi and delta (radians) from the complex reflection coefficients r_p and r_s with `ellipsometric_angles`, and the pseudo dielectric function <eps> (dimensionless) of the two-phase model with `pseudo_dielectric`, where rho = r_p / r_s = tan(psi) e^(i delta).

## Compute psi, delta and <eps> of a bare substrate

```rust
use ricemath_thinfilm::{Complex, Polarization, fresnel_reflection};
use ricemath_thinfilm::{ellipsometric_angles, pseudo_dielectric};
let air = Complex::real(1.0_f64);
let substrate = Complex::new(3.9, 0.02); // index n + i k
let angle = 70.0_f64.to_radians(); // angle of incidence in radians
let xi = air.re * angle.sin();
let r_p = fresnel_reflection(Polarization::P, air, substrate, xi)?;
let r_s = fresnel_reflection(Polarization::S, air, substrate, xi)?;
let [psi, delta] = ellipsometric_angles(r_p, r_s)?;
let eps = pseudo_dielectric(r_p, r_s, air.re, angle)?;
println!("psi = {:.4} deg, delta = {:.4} deg", psi.to_degrees(), delta.to_degrees());
println!("<eps> = {:.6} + {:.6} i", eps.re, eps.im);
// For a bare substrate <eps> = N^2.
assert!((eps.re - (3.9 * 3.9 - 0.02 * 0.02)).abs() < 1e-9);
Ok(())
```

For a film on a substrate, take r_p and r_s from `film_reflection` or `stack_reflection`.

## Inputs and ranges

| Input | Unit | Valid range | Outside the range (`InvalidInput` name) |
|---|---|---|---|
| `r_p` | none (complex amplitude) | finite parts | `r_p` |
| `r_s` | none (complex amplitude) | finite parts | `r_s` |
| `ambient` | none | real, finite, > 0 | `ambient` |
| `angle` | radians | 0 < angle < pi/2 | `angle` |

Results: psi is in [0, pi/2] and delta is in [-pi, pi]; both are in radians.

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. `ellipsometric_angles` gives `Error::NoValue` when r_p or r_s is 0. `pseudo_dielectric` gives it when r_s is 0 or rho = -1. Both give it for a result that is not finite. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). Not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `ellipsometric_angles` | 0.276 / 16 | 0.223 / 16 |
| `pseudo_dielectric` | 0.215 / 16 | 0.211 / 16 |

## Avoid these pitfalls

- The argument order is r_p, then r_s.
- Signs follow r_p = -r_s at normal incidence and the time factor exp(-i omega t). Check the convention of your instrument before you compare delta or the sign of Im <eps>.
- Near delta = pi or -pi, the sign of a zero imaginary part chooses the end.
- <eps> equals the dielectric function only for one bare substrate. With a film or overlayer it is an effective value.
- The inputs are complex amplitudes, not the intensities R_p and R_s. With `f32`, eps is 2^-23.

## Related

- [Fresnel coefficients](fresnel-coefficients-and-interface-reflectance.md)
- [Film and multilayer reflectance](film-and-multilayer-reflectance.md)
- The [spec](../../spec/ellipsometry.yaml) cites R. M. A. Azzam and N. M. Bashara, *Ellipsometry and Polarized Light* (not read; no locator).
