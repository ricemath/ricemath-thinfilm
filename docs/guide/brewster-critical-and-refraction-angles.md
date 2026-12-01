# Compute Brewster, critical and refraction angles

Compute the Brewster (polarizing) angle, the critical angle of total internal reflection and the angle of refraction by Snell's law, all in radians from the normal, for one interface between lossless media with `brewster_angle`, `critical_angle` and `refraction_angle`.

## Compute the three angles for glass and air

```rust
use ricemath_thinfilm::{brewster_angle, critical_angle, refraction_angle};
let glass = 1.5_f64; // n1: incident index, dimensionless
let air = 1.0; // n2: transmitted index, dimensionless
let incidence = 30.0_f64.to_radians(); // radians
let brewster = brewster_angle(glass, air)?;
let critical = critical_angle(glass, air)?;
let refracted = refraction_angle(glass, air, incidence)?;
println!("Brewster {:.4} deg", brewster.to_degrees());
println!("critical {:.4} deg", critical.to_degrees());
println!("refracted {:.4} deg", refracted.to_degrees());
assert!(brewster < critical && refracted > incidence);
Ok(())
```

## Handle total internal reflection

```rust
use ricemath_thinfilm::{Error, refraction_angle};
let steep = 60.0_f64.to_radians(); // above the critical angle of glass to air
match refraction_angle(1.5, 1.0, steep) {
    Ok(angle) => println!("refracted {angle} rad"),
    Err(Error::NoValue { reason }) => println!("no refracted ray: {reason}"),
    Err(other) => return Err(other),
}
Ok(())
```

## Inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `incident` (n1) | none | real, finite, > 0 | `InvalidInput` `incident` |
| `transmitted` (n2) | none | real, finite, > 0 | `InvalidInput` `transmitted` |
| `angle` | radians | 0 <= angle < pi/2 | `InvalidInput` `angle` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. `Error::NoValue { reason }` means no answer exists: `critical_angle` when n2 >= n1, and `refraction_angle` when n1 sin(angle) / n2 > 1.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). Not a bound for every input.

| Function | f64 | f32 |
|---|---|---|
| `brewster_angle` | 0.361 / 16 | 0.156 / 16 |
| `critical_angle` | 0.169 / 16 | 0.318 / 16 |
| `refraction_angle` | 0.226 / 16 | 0.275 / 16 |

## Avoid these pitfalls

- Inputs and results are radians, not degrees.
- The order is incident, then transmitted. Swapping them changes the answer.
- The indices are real. These functions do not take absorbing media (k > 0).
- Near the critical angle a small change of an input changes the result strongly; `f32` rounding of the inputs matters there.

## Related

- [Fresnel coefficients and interface reflectance](fresnel-coefficients-and-interface-reflectance.md): R_p is 0 at the Brewster angle.
- Formulas: theta_B = atan(n2/n1), theta_c = asin(n2/n1), theta_t = asin(n1 sin(theta)/n2) ([spec](../../spec/angles.yaml)).
