# Compute CIE tristimulus values, chromaticity and CIELAB

Compute CIE XYZ tristimulus values (relative units), xy chromaticity and CIELAB L*, a*, b* (dimensionless) from a reflectance or transmittance spectrum with caller weights, using the colour equations of Ohno (NIST, 2000) and of Sharma and Trussell (1997).

## Convert a spectrum to XYZ, xy and L*, a*, b*

```rust
use ricemath_thinfilm::{chromaticity, cielab, tristimulus};
// Artificial weights from the rustdoc example, not a CIE table or an illuminant.
let spectrum = [1.0_f64]; // dimensionless perfect reflector
let x_weights = [2.0];
let y_weights = [4.0];
let z_weights = [1.0];
let xyz = tristimulus(&spectrum, &x_weights, &y_weights, &z_weights)?;
let white = tristimulus(&[1.0], &x_weights, &y_weights, &z_weights)?;
let [x, y] = chromaticity(xyz)?;
let lab = cielab(xyz, white)?;
assert_eq!(xyz.map(f64::to_bits), [50.0_f64, 100.0, 25.0].map(f64::to_bits));
assert!(x >= 0.0 && y >= 0.0 && x + y <= 1.0);
assert_eq!(lab.map(f64::to_bits), [100.0_f64, 0.0, 0.0].map(f64::to_bits));
Ok(())
```

For a coating, compute the spectrum with `film_reflectance` or `stack_reflectance` at each sample wavelength. Each weight is colour-matching value times illuminant times wavelength step. Use the same sample wavelengths for all slices. A spectrum of ones gives the reference white for those weights.

## Inputs and ranges

| Input | Unit | Valid range | Outside the range (`InvalidInput` name) |
|---|---|---|---|
| `spectrum` | none | nonempty, finite values | `spectrum` |
| `x_weights`, `y_weights`, `z_weights` | common weight unit, cancels | finite; each slice matches spectrum length | the slice name |
| `xyz` for `chromaticity` | common relative XYZ units | finite components | `xyz` |
| `xyz` for `cielab` | same relative units as white | finite components >= 0 | `xyz` |
| `white` | same relative units as XYZ | finite components > 0 | `white` |

`tristimulus` normalizes a perfect reflector to Y = 100. It does not impose a sign or [0, 1] restriction on the spectrum or weights. Results are ordered `[X, Y, Z]`, `[x, y]` and `[L*, a*, b*]`.

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument in signature order. `Error::NoValue` means a zero sum of y weights, a zero XYZ sum for chromaticity, or a nonfinite result. Black XYZ is valid for CIELAB but has no chromaticity. `Error` is non-exhaustive: match with a fallback arm.

## Accuracy

Largest fixture error / bound k, in units of eps * scale ([validation report](../validation-report.json), [PLAN.md, C8](../../PLAN.md)). These are fixture measurements, not a bound for every input or for spectral sampling error.

| Function | f64 | f32 |
|---|---|---|
| `tristimulus` | 0.649 / 16 | 0.552 / 16 |
| `chromaticity` | 0.337 / 16 | 0.335 / 16 |
| `cielab` | 0.259 / 16 | 0.360 / 16 |

## Avoid these pitfalls

- Supply your own colour-matching and illuminant data; the crate contains no CIE tables.
- Include the wavelength step in the weights, especially for uneven sampling.
- XYZ and white must share a scale. Do not mix Y = 100 XYZ with a Y = 1 white.
- Chromaticity discards brightness. CIELAB retains lightness relative to the supplied white.
- Choose `f32` or `f64` consistently. Their eps values are 2^-23 and 2^-52.
- These functions do not convert to sRGB or another display space.

## Related

- [Film and multilayer reflectance](film-and-multilayer-reflectance.md)
- [Guide index and function map](index.md)
- The [colour spec](../../spec/color.yaml) cites Ohno (NIST, 2000) and Sharma and Trussell (1997), both free works. No standard table is reproduced here.
