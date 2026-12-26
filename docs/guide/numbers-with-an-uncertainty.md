# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Use an uncertain call when your inputs are measured and you want to know how far the result can be off. If your inputs are exact, or you do not need the error, use the plain call and read no further. The plain calls come first on every page of this library.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its argument types, its error messages and its return type. It gives the same bits as before. It is not slower. It takes no new argument, and you install nothing more. You can use the whole library and never read this page.

## When to use it

Use an uncertain call when each input comes from a measurement: a thickness from a profilometer, an index from a datasheet, a wavelength from a spectrometer. The result then comes with a `std_dev` (a standard deviation) that says how much the result changes when the inputs vary by their own `std_dev`.

## What std_dev means

A measured number is a pair: a value and a `std_dev`. The `std_dev` has the unit of its input. For a thickness in nm it is in nm. A `std_dev` of 0 means the input is exact. If every input is exact, the result has `std_dev` 0.

The value of an uncertain result has the same bits as the plain result. The library gives the `std_dev` of the result from the first-order slope of the result for each input. Output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g are the partial derivatives, u the standard deviations and r the correlation matrix. When you give no correlation, r is the identity: the inputs are independent.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## One example: film reflectance

The plain call and the uncertain call, side by side. The uncertain call takes one measured number (value, std_dev) for each input, in the order of the plain function. Here only the film thickness is uncertain: 100 nm with a `std_dev` of 2 nm. Every other input is exact.

Plain call (Rust):

```rust
use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
let glass = Complex::real(1.5_f64);
let film = Layer::new(Complex::real(1.38), 100.0);
let r = film_reflectance(Polarization::S, 1.0, film, glass, 550.0, 0.0).unwrap();
println!("R = {r:.6}");
```

Uncertain call (Rust):

```rust
use ricemath_thinfilm::uncertain::{Measured, film_reflectance_u};
use ricemath_thinfilm::{Complex, Layer, Polarization};
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let glass = Complex::new_u(m(1.5, 0.0), m(0.0, 0.0));
let film = Layer::new_u(Complex::new_u(m(1.38, 0.0), m(0.0, 0.0)), m(100.0, 2.0));
let r = film_reflectance_u(Polarization::S, m(1.0, 0.0), film, glass, m(550.0, 0.0), m(0.0, 0.0)).unwrap();
println!("R = {:.6} +/- {:.6}", r.value, r.std_dev);
```

Output of the plain call, then of the uncertain call:

```text
R = 0.014111
R = 0.014111 +/- 0.000010
```

The value is the same. The uncertain call adds the `std_dev`.

### The same example in other languages

The call has the same name in each language; only the form of a measured number changes. The same function and the same inputs give the same numbers.

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `thinfilm.brewster_angle(1.0, 1.5)` | `thinfilm.brewster_angle(1.0, Num(1.5, 0.01))` |
| JavaScript | `m.f64.brewsterAngle(1.0, 1.5)` | `m.f64.brewsterAngle({ value: 1.0, stdDev: 0.001 }, { value: 1.5, stdDev: 0.001 })` |
| Go | `thinfilm.BrewsterAngle(1.0, 1.5)` | `thinfilm.BrewsterAngleU(thinfilm.Exact(1.0), thinfilm.Measured[float64]{Value: 1.5, StdDev: 0.001})` |
| Java | `Thinfilm.brewsterAngle(1.0, 1.5)` | `Thinfilm.brewsterAngle(new Measured(1.0, 0.01), new Measured(1.5, 0.02))` |
| C# | `Thinfilm.BrewsterAngle(1.0, 1.5)` | `Thinfilm.BrewsterAngle(new Measured(1.0, 0.001), Measured.Exact(1.5))` |

For JavaScript, Perl and MATLAB: the inputs count as independent. If two of your inputs are not independent, the `std_dev` of the result is not right. See the section on correlated inputs.

Each language page has its own section with the full example: [Rust](../../README.md), [Python](../python.md), [JavaScript](../wasm.md), [Go](../go.md), [Java](../../java/README.md), [C#](../../csharp/README.md), [Perl](../perl.md), [MATLAB](../matlab.md), [Ada](../ada.md), [Excel](../excel.md), [C](../c-api.md).

## How a warning looks

A warning means: the nominal value plus or minus 2 `std_dev` of an input leaves the range of that input, or reaches a place where the formula changes. You still get the full result. The warning is `near_limit` and it names the input. It is never silent.

In Rust the result has a `warning` field. In the example below the second index is 0.001 with a `std_dev` of 0.001, so two `std_dev` reach 0:

```rust
use ricemath_thinfilm::uncertain::{Measured, brewster_angle_u};
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = brewster_angle_u(m(1.0, 0.001), m(0.001, 0.001)).unwrap();
println!("{:.6} +/- {:.6}", r.value, r.std_dev);
println!("{}", r.warning.unwrap());
```

```text
0.001000 +/- 0.001000
near_limit: transmitted
```

In Python the call gives a `NearLimitWarning`. In JavaScript and Java the result lists the warning and the library also logs it. In C# the result lists the warning in `Warnings`. A nominal value outside its range is an error, as in the plain call.

Near a corner (a point where the formula changes but the output does not jump), you get the result and the larger of the possible `std_dev` values. The library takes the step of the output across the corner into the `std_dev`, so it is never too small.

## An output that is unavailable

At a jump, the output value changes by a step that is larger than 1% of its `std_dev`. A `std_dev` there has no meaning. The library does not give a wrong +/-. That output is unavailable, with the reason, and the other outputs of the call are normal. A function with one output, or with no output left, gives an error.

What to do: move the nominal value away from the jump, or give a smaller `std_dev` so that 2 `std_dev` does not reach it. Or split your input range at the jump and call each side on its own. An example is the phase delta of `ellipsometric_angles`: it wraps by 2 pi at the negative real axis, so use a circular mean there and not a linear +/-.

## Correlated inputs

When two inputs share an error (for example two thicknesses from one calibration), their errors are not independent. Give the correlation matrix to the `_propagate` form of the function (Rust) or the `Propagate` form (Go). The matrix has one row and one column for each input, in the order of the plain function, with 1 on the diagonal. The `std_dev` then follows the formula above with your r. In the other languages, the page of the language says how to pass a correlation, or how to correct the `std_dev` with the gradient.

If you use one measured number in two calls and subtract the results, do not combine the two `std_dev` values as if they were independent: the errors are the same errors. Make one call that takes the inputs and gives the difference.

## The method is first order

The library follows the slope of the result at the nominal point. This is exact for a small `std_dev` and a smooth function. For a large `std_dev`, or near a place where the slope changes fast, the real spread of the result can differ from the `std_dev` given. A warning tells you when you are near such a place. The functions that are in scope are listed in the [function reference](../pages/functions.md); the other functions take plain numbers only.

## Related

- [Functions: what each one gives you](../pages/functions.md)
- [Find a thin-film optics function](index.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The `Measured` type is shared by the ricemath libraries: it is the type of `ricemath_core::measured`, so a measured value from another ricemath library goes into a `_u` function with no conversion. `Measured::new` gives the shared error; `?` changes it into `uncertain::UncertainError`.
