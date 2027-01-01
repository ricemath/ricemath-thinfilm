# ricemath-thinfilm

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

- It works with `f32` and `f64`.
- It works in `no_std` and does not allocate memory.
- The default build has no unsafe code.
- It gives the same bits on every platform, because `libm` does the transcendental math.
- It has no built-in tables of refractive index, light source or colour matching. You give them.

## Install

For Perl, install the module with `cpanm Math::RiceMath::Thinfilm` and follow the
[Perl install guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md).

Run this command:

```sh
cargo add ricemath-thinfilm
```

Or add this line under `[dependencies]` in `Cargo.toml`:

```toml
ricemath-thinfilm = "0.1"
```

For `no_std`, turn off the default `std` feature:

```toml
ricemath-thinfilm = { version = "0.1", default-features = false }
```

- The crate needs Rust 1.85 or newer (edition 2024).
- It works on every platform that Rust supports, with or without `std`.
- Import what you need at the top of your file:

```rust
use ricemath_thinfilm::{
    Complex, Error, Layer, Polarization, film_reflectance,
};
```

### Batch SIMD

The optional `simd` feature enables SIMD kernels for `chromaticity_batch` and `ideal_ar_index_batch`.
It is off by default. Turn it on with this dependency line:

```toml
ricemath-thinfilm = { version = "0.1", features = ["simd"] }
```

With `std`, the batch calls select AVX2 on supported x86-64 processors or NEON on ARM64.
Other targets and builds without `std` use the scalar kernel.
`delta_e76_batch` uses the scalar kernel in all builds.
Each result has the same bits as the scalar function for that element.
Bad inputs give the same errors. SIMD does not change the order of arithmetic operations.
The feature permits unsafe code only in the SIMD module.
The measured SIMD paths were slower than the scalar batch paths.
Measure your workload before you enable this feature for speed.
See the [measured batch timings](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/benchmarks.md).

### Go

```sh
go get ricemath.com/thinfilm@latest
```

See the [Go reference](https://pkg.go.dev/ricemath.com/thinfilm)
and the [Go module README](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/go/README.md).

### Ada

The Ada library is not on the Alire index yet. To use it today, follow the source steps on the [Ada page](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md).

## Quick start

This program calculates the power reflectance of a thin film at normal incidence.
The film has a refractive index of 1.38 and is 99.6 nanometres thick.
It lies on glass with an index of 1.52, in air, and the light has a wavelength of 550 nanometres.
All lengths use nanometres. The angle uses radians.

```rust
use ricemath_thinfilm::{
    Complex, Error, Layer, Polarization, film_reflectance,
};

fn main() -> Result<(), Error> {
    let reflectance = film_reflectance(
        Polarization::S,
        1.0_f64,
        Layer::new(Complex::real(1.38), 99.6),
        Complex::real(1.52),
        550.0,
        0.0,
    )?;
    println!("Reflectance: {reflectance:.4}");
    Ok(())
}
```

```text
Reflectance: 0.0126
```

This program gives an error. A refractive index must be above 0, so the call fails and the program shows why.

```rust
use ricemath_thinfilm::brewster_angle;

fn main() {
    match brewster_angle(1.0_f64, -1.5) {
        Ok(angle) => println!("Brewster angle: {angle:.4} rad"),
        Err(error) => println!("Error: {error}"),
    }
}
```

```text
Error: invalid input transmitted: must be greater than 0
```

## Functions

Every function is at the crate root. Every call returns `Result<value, Error>`.
Each function has `f32` and `f64` forms through one generic type `T`.
Refractive indices, amplitudes and power fractions have no unit.
`N = n + i k` is a refractive index.
`xi = n0 sin(theta0)` is the tangential index (no unit).
A thickness and the vacuum wavelength use one length unit, which you choose.

**Number types.** Each function `name` takes `f64`; for example, `brewster_angle(1.0_f64, 1.5)` gives about `0.9828` radians. `name_f32` takes `f32` and rounds one time; `quarter_wave_thickness(1.5_f32, 600.0, 0.0)` gives `100.0_f32` nm. `name_u` takes measured numbers (a value with its standard deviation); `brewster_angle_u(Measured::new(1.0_f64, 0.01), Measured::new(1.5, 0.01))?` returns an angle with its standard deviation. `name_ratio` takes integers and exact ratios; `quarter_wave_ar_reflectance_ratio(1, (3, 2), 4)` gives the exact ratio `0/1`. A ratio result is exact when the function has a formula using only `+`, `-`, `*`, `/` and whole powers; other ratio forms return the plain function's `f64` result after one rounding. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. See `docs/number-forms.tsv` for the list of forms each function has.

- `brewster_angle(1.0_f64, 2.0)` gives `Ok(1.1071487177940904)`.
- `brewster_angle(1.0_f32, 2.0)` gives `Ok(1.1071488)`.
- `brewster_angle_u` with measured `1.0 +/- 0.001` and `2.0 +/- 0.001` gives `1.107149 +/- 0.000447`.
- `brewster_angle_ratio(1_i32, 2_i32)` gives `Ok(1.1071487177940904)`.
- `quarter_wave_ar_reflectance_ratio(1_i32, 2_i64, 4_u64)` gives `Ok(Fraction { num: 0, den: 1 })`, which is exact.
An incidence angle is in radians.

The index below lists the 30 functions in groups. Each name links to its section.

**Angles**

- [`brewster_angle`](#brewster_angle): Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary.
- [`critical_angle`](#critical_angle): Tells you at which angle the light stays fully inside a dense material and does not come out.
- [`refraction_angle`](#refraction_angle): Tells you in which direction the light goes after it crosses a boundary.

**Colour**

- [`tristimulus`](#tristimulus): Tells you the three colour values (X, Y and Z) of a film from its spectrum.
- [`chromaticity`](#chromaticity): Tells you the colour of a light apart from its brightness.
- [`cielab`](#cielab): Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees.

**Ellipsometry**

- [`ellipsometric_angles`](#ellipsometric_angles): Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations.
- [`pseudo_dielectric`](#pseudo_dielectric): Tells you the one material property that would give the measured reflection if the sample was one bare, flat material.

**Single film**

- [`film_reflection`](#film_reflection): Tells you the size and phase of the reflected light wave from one film on a substrate.
- [`film_transmission`](#film_transmission): Tells you the size and phase of the light wave that goes through one film into the substrate.
- [`film_reflectance`](#film_reflectance): Tells you how much of the light one film reflects.
- [`film_transmittance`](#film_transmittance): Tells you how much of the light goes through one film into the substrate.

**Multilayer stack**

- [`stack_reflection`](#stack_reflection): Tells you the size and phase of the reflected light wave from a stack of layers.
- [`stack_transmission`](#stack_transmission): Tells you the size and phase of the light wave that goes through a stack of layers.
- [`stack_reflectance`](#stack_reflectance): Tells you how much of the light a stack of layers reflects.
- [`stack_transmittance`](#stack_transmittance): Tells you how much of the light goes through a stack of layers.
- [`stack_absorptance`](#stack_absorptance): Tells you how much of the light the layers absorb.

**Boundaries (Fresnel)**

- [`normal_index`](#normal_index): Tells you how fast a light wave moves toward a boundary in a material, at a given angle.
- [`fresnel_reflection`](#fresnel_reflection): Tells you the size and phase of the reflected wave at one boundary.
- [`fresnel_transmission`](#fresnel_transmission): Tells you the size and phase of the wave that crosses one boundary.
- [`interface_reflectance`](#interface_reflectance): Tells you how much of the light one boundary reflects.
- [`interface_transmittance`](#interface_transmittance): Tells you how much of the light goes through one boundary.

**Thick layers (incoherent)**

- [`internal_transmittance`](#internal_transmittance): Tells you what share of the light power crosses a layer once, with no boundary loss.
- [`cascade_reflectance`](#cascade_reflectance): Tells you the total reflection of a thick layer when you know the values of its two surfaces.
- [`cascade_transmittance`](#cascade_transmittance): Tells you the total light that goes through a thick layer when you know the values of its two surfaces.
- [`slab_reflectance`](#slab_reflectance): Tells you how much light a thick plate reflects, with no fringes.
- [`slab_transmittance`](#slab_transmittance): Tells you how much light goes through a thick plate, with no fringes.

**Quarter-wave design**

- [`quarter_wave_thickness`](#quarter_wave_thickness): Tells you how thick a layer must be for a quarter-wave coating at your wavelength.
- [`bragg_reflectance`](#bragg_reflectance): Tells you how much light a quarter-wave mirror reflects at its design wavelength.
- [`bragg_bandwidth`](#bragg_bandwidth): Tells you how wide the band of high reflection of a quarter-wave mirror is.

For more worked examples, read the guides:

- [Fresnel coefficients and interface reflectance](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/fresnel-coefficients-and-interface-reflectance.md)
- [Film and multilayer reflectance with the Airy formula](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/film-and-multilayer-reflectance.md)
- [Incoherent thick-slab transmittance](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/incoherent-thick-slab-transmittance.md)
- [Ellipsometric angles and the pseudo dielectric function](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/ellipsometric-angles-and-pseudo-dielectric.md)
- [Brewster, critical and refraction angles](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/brewster-critical-and-refraction-angles.md)
- [CIE tristimulus values, chromaticity and CIELAB](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/cie-tristimulus-chromaticity-and-cielab.md)
- [Quarter-wave coatings and Bragg mirrors](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/quarter-wave-coatings-and-bragg-mirrors.md)
- [Index of the guides and "Which function do I need?"](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/index.md)

### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

- **Call:**

```rust
pub fn brewster_angle<T: Float>(
    incident: T,
    transmitted: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `incident` (`T`, unit none (index)): real refractive index of the first medium. Limits: A finite number above 0.
  - `transmitted` (`T`, unit none (index)): real refractive index of the second medium. Limits: A finite number above 0.

- **Result:** On success, `Ok` holds `T`. Unit: radians. The angle in radians, above 0 and below pi/2.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{brewster_angle};

let result = brewster_angle(1.0_f64, 1.5);
println!("{result:?}");
```

```text
Ok(0.982793723247329)
```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

- **Call:**

```rust
pub fn critical_angle<T: Float>(
    incident: T,
    transmitted: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `incident` (`T`, unit none (index)): real refractive index of the first medium. Limits: A finite number above 0.
  - `transmitted` (`T`, unit none (index)): real refractive index of the second medium. Limits: A finite number above 0. It must be less than `incident`.

- **Result:** On success, `Ok` holds `T`. Unit: radians. The angle in radians, above 0 and below pi/2.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{critical_angle};

let result = critical_angle(1.5_f64, 1.0);
println!("{result:?}");
```

```text
Ok(0.7297276562269663)
```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

- **Call:**

```rust
pub fn refraction_angle<T: Float>(
    incident: T,
    transmitted: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `incident` (`T`, unit none (index)): real refractive index of the first medium. Limits: A finite number above 0.
  - `transmitted` (`T`, unit none (index)): real refractive index of the second medium. Limits: A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: radians. The angle of the bent ray in radians, from the normal.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The light cannot enter (total internal reflection). A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{refraction_angle};

let result = refraction_angle(1.0_f64, 1.5, 0.5);
println!("{result:?}");
```

```text
Ok(0.32532528522279924)
```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

- **Call:**

```rust
pub fn tristimulus<T: Float>(
    spectrum: &[T],
    x_weights: &[T],
    y_weights: &[T],
    z_weights: &[T],
) -> Result<[T; 3], Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `spectrum` (`&[T]`, no unit): reflectance or transmittance at each sample wavelength. Limits: A list that is not empty, with finite numbers.
  - `x_weights` (`&[T]`, unit common weight unit): weights for X at the same wavelengths (colour-matching function times light source times step). Limits: A list of the same length, with finite numbers.
  - `y_weights` (`&[T]`, unit common weight unit): the same for Y. Limits: See the meaning.
  - `z_weights` (`&[T]`, unit common weight unit): the same for Z. Limits: See the meaning.

- **Result:** On success, `Ok` holds `[T; 3]`. Unit: relative units (perfect reflector: Y = 100). Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

  - `[0]` X
  - `[1]` Y
  - `[2]` Z

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: A list is empty, a list has a different length or has a number that is not finite. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The sum of the Y weights is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{tristimulus};

let result = tristimulus(
    &[0.5_f64, 0.6, 0.7],
    &[0.2, 0.5, 0.3],
    &[0.1, 0.8, 0.1],
    &[0.9, 0.1, 0.0],
);
println!("{result:?}");
```

```text
Ok([61.0, 60.0, 51.0])
```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

- **Call:**

```rust
pub fn chromaticity<T: Float>(xyz: [T; 3]) -> Result<[T; 2], Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `xyz` (`[T; 3]`, unit relative tristimulus units): the three colour values `[X, Y, Z]`. Limits: Finite numbers.

- **Result:** On success, `Ok` holds `[T; 2]`. Unit: none (dimensionless). Two numbers `[x, y]`.

  - `[0]` x
  - `[1]` y

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: A value is not finite. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: X + Y + Z is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{chromaticity};

let result = chromaticity([41.2_f64, 21.3, 1.9]);
println!("{result:?}");
```

```text
Ok([0.639751552795031, 0.3307453416149068])
```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

- **Call:**

```rust
pub fn cielab<T: Float>(
    xyz: [T; 3],
    white: [T; 3],
) -> Result<[T; 3], Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `xyz` (`[T; 3]`, unit relative tristimulus units): the colour values `[X, Y, Z]` of the sample. Limits: Finite numbers, 0 or more.
  - `white` (`[T; 3]`, unit same as `xyz`): the colour values of the white light. Limits: Finite numbers above 0.

- **Result:** On success, `Ok` holds `[T; 3]`. Unit: none (dimensionless). Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

  - `[0]` L* (lightness)
  - `[1]` a* (green to red)
  - `[2]` b* (blue to yellow)

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{cielab};

let result = cielab([41.2_f64, 21.3, 1.9], [95.0, 100.0, 108.9]);
println!("{result:?}");
```

```text
Ok([53.27627438998624, 79.86224431347621, 67.56918636929709])
```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

- **Call:**

```rust
pub fn ellipsometric_angles<T: Float>(
    r_p: Complex<T>,
    r_s: Complex<T>,
) -> Result<[T; 2], Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `r_p` (`Complex<T>`, no unit): complex reflection coefficient for P light. Limits: Finite parts. It is not 0.
  - `r_s` (`Complex<T>`, no unit): complex reflection coefficient for S light. Limits: Finite parts. It is not 0.

  `Complex<T>` has two public fields: `re` (the real part) and `im` (the imaginary part), both of type `T`. Build it with `Complex::new(re, im)`, or with `Complex::real(re)` when `im` is 0. A refractive index `n + i k` has `re = n` and `im = k`.

- **Result:** On success, `Ok` holds `[T; 2]`. Unit: radians. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

  - `[0]` psi (0 to pi/2)
  - `[1]` delta (-pi to pi)

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: A part is not finite. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: `r_p` or `r_s` is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, ellipsometric_angles};

let result = ellipsometric_angles(
    Complex::new(0.2_f64, 0.05),
    Complex::new(-0.4, 0.1),
);
println!("{result:?}");
```

```text
Ok([0.4636476090008061, -2.651635327336065])
```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

- **Call:**

```rust
pub fn pseudo_dielectric<T: Float>(
    r_p: Complex<T>,
    r_s: Complex<T>,
    ambient: T,
    angle: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `r_p` (`Complex<T>`, no unit): complex reflection coefficient for P light. Limits: Finite parts.
  - `r_s` (`Complex<T>`, no unit): complex reflection coefficient for S light. Limits: Finite parts. It is not 0.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `angle` (`T`, unit radians): angle of incidence in radians. Limits: Above 0 and less than pi/2.

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the pseudo dielectric function.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: A part is not finite. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, pseudo_dielectric};

let result = pseudo_dielectric(
    Complex::new(0.2_f64, 0.05),
    Complex::new(-0.4, 0.1),
    1.0,
    1.1,
);
println!("{result:?}");
```

```text
Ok(Complex { re: 8.530457333827375, im: 16.012034821973263 })
```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

- **Call:**

```rust
pub fn film_reflection<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `film` (`Layer<T>`, unit index: none; thickness: length): one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. Limits: The thickness is finite and 0 or more, in the same length unit as the wavelength.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

  `Polarization` is an enum with two values. `Polarization::S` is light with the electric field across the plane of incidence. `Polarization::P` is light with the electric field in that plane.

  `Layer<T>` has two public fields: `index` (a `Complex<T>`, the refractive index `n + i k`) and `thickness` (a `T`, at least 0, in the length unit of the call). Build it with `Layer::new(index, thickness)`.

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the amplitude reflection coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, film_reflection,
};

let result = film_reflection(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.38), 99.6),
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(Complex { re: -0.11225327568915834, im: -5.6765772769660785e-5 })
```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

- **Call:**

```rust
pub fn film_transmission<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `film` (`Layer<T>`, unit index: none; thickness: length): one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. Limits: The thickness is finite and 0 or more, in the same length unit as the wavelength.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the amplitude transmission coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, film_transmission,
};

let result = film_transmission(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.38), 99.6),
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(Complex { re: 0.0004862282911716319, im: 0.805980458624045 })
```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

- **Call:**

```rust
pub fn film_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `film` (`Layer<T>`, unit index: none; thickness: length): one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. Limits: The thickness is finite and 0 or more, in the same length unit as the wavelength.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1: the share of the light power that is reflected.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, film_reflectance,
};

let result = film_reflectance(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.38), 99.6),
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.012600801125299144)
```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

- **Call:**

```rust
pub fn film_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `film` (`Layer<T>`, unit index: none; thickness: length): one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. Limits: The thickness is finite and 0 or more, in the same length unit as the wavelength.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1: the share of the light power that goes through.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The light power in the ambient is 0 or less. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, film_transmittance,
};

let result = film_transmittance(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.38), 99.6),
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.9873991988747012)
```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

- **Call:**

```rust
pub fn stack_reflection<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `layers` (`&[Layer<T>]`, unit index: none; thickness: length): the list of layers, from the ambient side to the substrate side. Limits: Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the amplitude reflection coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, stack_reflection,
};

let result = stack_reflection(
    Polarization::S,
    1.0_f64,
    &[
        Layer::new(Complex::real(2.35), 58.5),
        Layer::new(Complex::real(1.38), 99.6),
    ],
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(Complex { re: -0.6301632624755599, im: 0.00015024129700662504 })
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

- **Call:**

```rust
pub fn stack_transmission<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `layers` (`&[Layer<T>]`, unit index: none; thickness: length): the list of layers, from the ambient side to the substrate side. Limits: Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the amplitude transmission coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, stack_transmission,
};

let result = stack_transmission(
    Polarization::S,
    1.0_f64,
    &[
        Layer::new(Complex::real(2.35), 58.5),
        Layer::new(Complex::real(1.38), 99.6),
    ],
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(Complex { re: -0.629794175706934, im: 0.0004936085298832087 })
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

- **Call:**

```rust
pub fn stack_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `layers` (`&[Layer<T>]`, unit index: none; thickness: length): the list of layers, from the ambient side to the substrate side. Limits: Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, stack_reflectance,
};

let result = stack_reflectance(
    Polarization::S,
    1.0_f64,
    &[
        Layer::new(Complex::real(2.35), 58.5),
        Layer::new(Complex::real(1.38), 99.6),
    ],
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.39710575994628866)
```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

- **Call:**

```rust
pub fn stack_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `layers` (`&[Layer<T>]`, unit index: none; thickness: length): the list of layers, from the ambient side to the substrate side. Limits: Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The light power in the ambient is 0 or less. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, stack_transmittance,
};

let result = stack_transmittance(
    Polarization::S,
    1.0_f64,
    &[
        Layer::new(Complex::real(2.35), 58.5),
        Layer::new(Complex::real(1.38), 99.6),
    ],
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.602894240053711)
```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

- **Call:**

```rust
pub fn stack_absorptance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `layers` (`&[Layer<T>]`, unit index: none; thickness: length): the list of layers, from the ambient side to the substrate side. Limits: Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
  - `substrate` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the material under the layers. Limits: No unit. n is finite and above 0. k is finite and 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1: one minus the reflectance minus the transmittance.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, stack_absorptance,
};

let result = stack_absorptance(
    Polarization::S,
    1.0_f64,
    &[
        Layer::new(Complex::real(2.35), 58.5),
        Layer::new(Complex::real(1.38), 99.6),
    ],
    Complex::real(1.52),
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(4.440892098500626e-16)
```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

- **Call:**

```rust
pub fn normal_index<T: Float>(
    index: Complex<T>,
    tangential_index: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `index` (`Complex<T>`, unit none (index)): complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the index of the wave along the normal.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The result is not finite. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, normal_index};

let result = normal_index(Complex::real(1.5_f64), 0.5);
println!("{result:?}");
```

```text
Ok(Complex { re: 1.4142135623730951, im: 0.0 })
```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

- **Call:**

```rust
pub fn fresnel_reflection<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `incident` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `transmitted` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the Fresnel amplitude reflection coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The Fresnel denominator is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, Polarization, fresnel_reflection};

let result = fresnel_reflection(
    Polarization::P,
    Complex::real(1.0_f64),
    Complex::real(1.5),
    0.5,
);
println!("{result:?}");
```

```text
Ok(Complex { re: 0.15889980034106388, im: 0.0 })
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

- **Call:**

```rust
pub fn fresnel_transmission<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<Complex<T>, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `incident` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `transmitted` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.

- **Result:** On success, `Ok` holds `Complex<T>`. Unit: none (dimensionless). A complex number: the Fresnel amplitude transmission coefficient.

  - `re`: the real part
  - `im`: the imaginary part

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The Fresnel denominator is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, Polarization, fresnel_transmission};

let result = fresnel_transmission(
    Polarization::P,
    Complex::real(1.0_f64),
    Complex::real(1.5),
    0.5,
);
println!("{result:?}");
```

```text
Ok(Complex { re: 0.7725998668940427, im: 0.0 })
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

- **Call:**

```rust
pub fn interface_reflectance<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `incident` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `transmitted` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The Fresnel denominator is 0. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, Polarization, interface_reflectance};

let result = interface_reflectance(
    Polarization::P,
    Complex::real(1.0_f64),
    Complex::real(1.5),
    0.5,
);
println!("{result:?}");
```

```text
Ok(0.025249146548429965)
```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

- **Call:**

```rust
pub fn interface_transmittance<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `incident` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `transmitted` (`Complex<T>`, unit none (index)): complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Polarization, interface_transmittance,
};

let result = interface_transmittance(
    Polarization::P,
    Complex::real(1.0_f64),
    Complex::real(1.5),
    0.5,
);
println!("{result:?}");
```

```text
Ok(0.9747508534515704)
```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

- **Call:**

```rust
pub fn internal_transmittance<T: Float>(
    layer: Layer<T>,
    tangential_index: T,
    wavelength: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `layer` (`Layer<T>`, unit index: none; thickness: length): a layer with a complex index and a thickness (limits as for a film). Limits: See the meaning.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{Complex, Layer, internal_transmittance};

let result = internal_transmittance(
    Layer::new(Complex::new(1.5_f64, 0.001), 1000.0),
    0.0,
    550.0,
);
println!("{result:?}");
```

```text
Ok(0.9774110911822652)
```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

- **Call:**

```rust
pub fn cascade_reflectance<T: Float>(
    front_reflectance: T,
    front_transmittance: T,
    front_reflectance_back: T,
    front_transmittance_back: T,
    back_reflectance: T,
    internal: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `front_reflectance` (`T`, unit none (fraction)): reflectance of the front surface from outside. Limits: A finite number from 0 to 1.
  - `front_transmittance` (`T`, unit none (fraction)): transmittance of the front surface from outside. Limits: A finite number from 0 to 1.
  - `front_reflectance_back` (`T`, unit none (fraction)): reflectance of the front surface from inside. Limits: A finite number from 0 to 1.
  - `front_transmittance_back` (`T`, unit none (fraction)): transmittance of the front surface from inside. Limits: A finite number from 0 to 1.
  - `back_reflectance` (`T`, unit none (fraction)): reflectance of the back surface from inside. Limits: A finite number from 0 to 1.
  - `internal` (`T`, unit none (fraction)): internal transmittance of the layer. Limits: A finite number from 0 to 1.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number: the total reflectance.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is not finite or is outside 0 to 1. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The result is not finite. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{cascade_reflectance};

let result = cascade_reflectance(0.04_f64, 0.96, 0.04, 0.96, 0.04, 0.9);
println!("{result:?}");
```

```text
Ok(0.06989858857078775)
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

- **Call:**

```rust
pub fn cascade_transmittance<T: Float>(
    front_transmittance: T,
    front_reflectance_back: T,
    back_reflectance: T,
    back_transmittance: T,
    internal: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `front_transmittance` (`T`, unit none (fraction)): transmittance of the front surface from outside. Limits: A finite number from 0 to 1.
  - `front_reflectance_back` (`T`, unit none (fraction)): reflectance of the front surface from inside. Limits: A finite number from 0 to 1.
  - `back_reflectance` (`T`, unit none (fraction)): reflectance of the back surface from inside. Limits: A finite number from 0 to 1.
  - `back_transmittance` (`T`, unit none (fraction)): transmittance of the back surface from inside. Limits: A finite number from 0 to 1.
  - `internal` (`T`, unit none (fraction)): internal transmittance of the layer. Limits: A finite number from 0 to 1.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number: the total transmittance.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is not finite or is outside 0 to 1. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: The result is not finite. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{cascade_transmittance};

let result = cascade_transmittance(0.96_f64, 0.04, 0.04, 0.96, 0.9);
println!("{result:?}");
```

```text
Ok(0.8305163491885483)
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

- **Call:**

```rust
pub fn slab_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `slab` (`Layer<T>`, unit index: none; thickness: length): the plate, with a complex index and a thickness (limits as for a film). Limits: See the meaning.
  - `exit` (`T`, unit none (index)): refractive index of the medium behind the plate. Limits: A finite number above 0.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, slab_reflectance,
};

let result = slab_reflectance(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.5), 1.0e6),
    1.0,
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.07692307692307696)
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

- **Call:**

```rust
pub fn slab_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `polarization` (`Polarization`, no unit): the way the light wave swings. Limits: `S` or `P`.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `slab` (`Layer<T>`, unit index: none; thickness: length): the plate, with a complex index and a thickness (limits as for a film). Limits: See the meaning.
  - `exit` (`T`, unit none (index)): refractive index of the medium behind the plate. Limits: A finite number above 0.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `angle` (`T`, unit radians): angle of the light from the normal (the line at a right angle to the surface). Limits: At least 0 and less than pi/2 (90 degrees).

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{
    Complex, Layer, Polarization, slab_transmittance,
};

let result = slab_transmittance(
    Polarization::S,
    1.0_f64,
    Layer::new(Complex::real(1.5), 1.0e6),
    1.0,
    550.0,
    0.0,
);
println!("{result:?}");
```

```text
Ok(0.9230769230769234)
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

- **Call:**

```rust
pub fn quarter_wave_thickness<T: Float>(
    index: T,
    wavelength: T,
    tangential_index: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `index` (`T`, unit none (index)): refractive index of the layer. Limits: A finite number above 0.
  - `wavelength` (`T`, unit length (one unit for all lengths)): wavelength of the light in vacuum. Limits: Same length unit as the thicknesses (for example nanometres). A finite number above 0.
  - `tangential_index` (`T`, no unit): the ambient index times the sine of the angle of incidence. Limits: A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

- **Result:** On success, `Ok` holds `T`. Unit: length, the unit of `wavelength`. The thickness, in the same length unit as the wavelength.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: `tangential_index` is equal to or more than `index`. A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{quarter_wave_thickness};

let result = quarter_wave_thickness(1.38_f64, 550.0, 0.0);
println!("{result:?}");
```

```text
Ok(99.6376811594203)
```

- **Method:** It divides the wavelength by four times the normal index.

### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

- **Call:**

```rust
pub fn bragg_reflectance<T: Float>(
    high: T,
    low: T,
    pairs: u32,
    ambient: T,
    substrate: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `high` (`T`, unit none (index)): index of the high-index layer, next to the ambient. Limits: A finite number above 0.
  - `low` (`T`, unit none (index)): index of the low-index layer. Limits: A finite number above 0.
  - `pairs` (`u32`, unit count): number of high and low layer pairs. Limits: A whole number, 0 or more.
  - `ambient` (`T`, unit none (index)): refractive index of the medium that the light comes from. Limits: A finite number above 0.
  - `substrate` (`T`, unit none (index)): real refractive index of the substrate. Limits: A finite number above 0.

- **Result:** On success, `Ok` holds `T`. Unit: none (dimensionless). A number from 0 to 1.

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{bragg_reflectance};

let result = bragg_reflectance(2.35_f64, 1.38, 4, 1.0, 1.52);
println!("{result:?}");
```

```text
Ok(0.9634689091545502)
```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

- **Call:**

```rust
pub fn bragg_bandwidth<T: Float>(high: T, low: T) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64`. All values of one call use the same type.

  - `high` (`T`, unit none (index)): index of the high-index layer. Limits: A finite number above 0.
  - `low` (`T`, unit none (index)): index of the low-index layer. Limits: A finite number above 0.

- **Result:** On success, `Ok` holds `T`. Unit: none (design wavelength divided by wavelength). The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

- **Errors:**

  - `Error::InvalidInput { name, reason }`. Cause: An input is outside the limits above. The field `name` gives the first bad argument. Correct that input.
  - `Error::NoValue { reason }`. Cause: A result that is not a finite number. The inputs are valid, but the result has no value. Change the inputs.

- **Example:**

```rust
use ricemath_thinfilm::{bragg_bandwidth};

let result = bragg_bandwidth(2.35_f64, 1.38);
println!("{result:?}");
```

```text
Ok(0.3349609721628289)
```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

## Errors

Every function returns `Result<value, Error>`. `Error` is non-exhaustive, so match it with a fallback arm.

- `Error::InvalidInput { name, reason }` names the first invalid argument, in signature order. Correct that argument.
- `Error::NoValue { reason }` means that the inputs are valid, but the result is undefined or not finite.

All required numeric inputs must be finite. A result that is not finite gives `NoValue`.
The specifications give the full limits of each module:

- [Interfaces](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/interface.yaml): finite indices with n > 0 and k >= 0; finite xi >= 0. `NoValue` covers a zero denominator, no incident energy flux and a result that is not finite.
- [Films](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/film.yaml) and [stacks](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/stack.yaml): positive ambient and wavelength; passive layer and substrate indices; thickness >= 0; 0 <= theta < pi/2. A bad layer names `film` or `layers`. Transmittance follows the flux rules of the interface.
- [Incoherent layers](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/incoherent.yaml): the same layer and angle rules; a positive exit index; cascade fractions in [0, 1]. A reflection series with a denominator that is not positive gives `NoValue`.
- [Angles](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/angles.yaml): positive real indices; 0 <= theta < pi/2. `critical_angle` gives `NoValue` for n2 >= n1. `refraction_angle` gives `NoValue` under total internal reflection.
- [Ellipsometry](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/ellipsometry.yaml): finite coefficients; positive ambient index; 0 < theta < pi/2 for `pseudo_dielectric`. `ellipsometric_angles` gives `NoValue` if a coefficient is zero. The inversion gives `NoValue` if r_s is zero or rho = -1.
- [Colour](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/color.yaml): a spectrum that is not empty with finite values, and weight slices of equal length; `chromaticity` needs finite XYZ; `cielab` needs XYZ of 0 or more and white components above 0. A zero sum of the y weights, or of XYZ, gives `NoValue`.
- [Quarter-wave design](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/quarterwave.yaml): positive real indices and wavelength; xi >= 0. `quarter_wave_thickness` gives `NoValue` for xi >= index.

The time convention is `exp(-i omega t)`, with passive complex indices `n + i k`.

## Number types

- The sealed trait `Float` is for `f32` and `f64`. You cannot add other types.
- For type inference, add a suffix such as `1.0_f32` or `1.0_f64`.
- `Complex<T>` and `Layer<T>` use the same `T` as the other arguments.
- `Polarization` has no type parameter.
- The crate has no built-in table of refractive index, light source or colour matching.

## Accuracy

We compared each function with a high-precision reference. The reference uses the Python library mpmath at 60 digits (120 digits for the cases that lose digits). A second calculation had to agree with the first. A coarse third check uses numpy in `f64` on the textbook forms. We also checked properties, for example R + T = 1 for lossless media, and that a white sample has the white chromaticity.

The [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) records 30 functions. It has 3,523 `f64` rows (506 of them check errors) and 3,435 `f32` rows (510 of them check errors).

The error limit is abs(y - reference) <= k * eps * scale. Here eps is 2^-52 for `f64` and 2^-23 for `f32`.
The table gives the largest measured error and the limit k, in units of eps * scale.
The largest error of `f64` is 46.499 (`film_transmittance`, limit 256). The largest error of `f32` is 28.494 (`film_transmittance`, limit 128).
The table shows rounded measurements. It is not a limit for every input. We claim no speed measurement.

- `bragg_bandwidth`: returns Fractional high-reflectance bandwidth (dimensionless); inputs high, low indices (dimensionless). `f64` error / limit: 0.500 / 16; `f32` error / limit: 0.796 / 16.
- `bragg_reflectance`: returns Design-wavelength mirror reflectance (dimensionless); inputs high, low, ambient, substrate indices; pair count (dimensionless). `f64` error / limit: 0.363 / 16; `f32` error / limit: 0.433 / 16.
- `brewster_angle`: returns Brewster angle (radians) (rad); inputs n1, n2 (dimensionless). `f64` error / limit: 0.361 / 16; `f32` error / limit: 0.156 / 16.
- `cascade_reflectance`: returns Two-surface incoherent reflectance R (dimensionless); inputs Rf, Tf, reverse Rf, reverse Tf, Rb, attenuation (dimensionless). `f64` error / limit: 0.072 / 16; `f32` error / limit: 0.053 / 16.
- `cascade_transmittance`: returns Two-surface incoherent transmittance T (dimensionless); inputs Tf, reverse Rf, Rb, Tb, attenuation (dimensionless). `f64` error / limit: 0.135 / 16; `f32` error / limit: 0.104 / 16.
- `chromaticity`: returns Chromaticity x and y (dimensionless); inputs XYZ (relative tristimulus units). `f64` error / limit: 0.337 / 16; `f32` error / limit: 0.335 / 16.
- `cielab`: returns CIELAB L*, a*, b* (dimensionless CIELAB coordinates); inputs XYZ and white point (same relative units). `f64` error / limit: 0.259 / 16; `f32` error / limit: 0.360 / 16.
- `critical_angle`: returns Critical angle (radians) (rad); inputs n1, n2 (dimensionless). `f64` error / limit: 0.169 / 16; `f32` error / limit: 0.318 / 16.
- `ellipsometric_angles`: returns Ellipsometric psi and delta (radians) (rad); inputs r_p, r_s (dimensionless complex amplitudes). `f64` error / limit: 0.276 / 16; `f32` error / limit: 0.223 / 16.
- `film_reflectance`: returns Film power reflectance R (dimensionless); inputs N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 2.000 / 16; `f32` error / limit: 1.273 / 16.
- `film_reflection`: returns Film reflection amplitude r (dimensionless); inputs N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 1.005 / 16; `f32` error / limit: 0.982 / 16.
- `film_transmission`: returns Film transmission amplitude t (dimensionless); inputs N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 1.250 / 16; `f32` error / limit: 1.370 / 16.
- `film_transmittance`: returns Film power transmittance T (dimensionless); inputs N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 46.499 / 256; `f32` error / limit: 28.494 / 128.
- `fresnel_reflection`: returns Interface reflection amplitude r (dimensionless); inputs polarization; incident N, transmitted N, xi (dimensionless). `f64` error / limit: 5.066 / 32; `f32` error / limit: 1.209 / 16.
- `fresnel_transmission`: returns Interface transmission amplitude t (dimensionless); inputs polarization; incident N, transmitted N, xi (dimensionless). `f64` error / limit: 0.328 / 16; `f32` error / limit: 0.545 / 16.
- `interface_reflectance`: returns Interface power reflectance R (dimensionless); inputs polarization; incident N, transmitted N, xi (dimensionless). `f64` error / limit: 5.066 / 32; `f32` error / limit: 1.500 / 16.
- `interface_transmittance`: returns Interface power transmittance T (dimensionless); inputs polarization; incident N, transmitted N, xi (dimensionless). `f64` error / limit: 1.392 / 16; `f32` error / limit: 1.678 / 16.
- `internal_transmittance`: returns Internal intensity attenuation (dimensionless); inputs layer N (dimensionless), d and lambda (length); xi (dimensionless). `f64` error / limit: 0.199 / 16; `f32` error / limit: 0.242 / 16.
- `normal_index`: returns Forward normal index q (dimensionless); inputs N, xi (dimensionless). `f64` error / limit: 0.478 / 16; `f32` error / limit: 0.320 / 16.
- `pseudo_dielectric`: returns Two-phase pseudo dielectric function (dimensionless); inputs r_p, r_s, ambient index (dimensionless); theta (rad). `f64` error / limit: 0.215 / 16; `f32` error / limit: 0.211 / 16.
- `quarter_wave_thickness`: returns Quarter-wave layer thickness (same length unit as lambda); inputs index, xi (dimensionless); lambda (length). `f64` error / limit: 0.222 / 16; `f32` error / limit: 0.171 / 16.
- `refraction_angle`: returns Refraction angle (radians) (rad); inputs n1, n2 (dimensionless); theta (rad). `f64` error / limit: 0.226 / 16; `f32` error / limit: 0.275 / 16.
- `slab_reflectance`: returns Bare thick-slab reflectance R (dimensionless); inputs slab N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 1.018 / 16; `f32` error / limit: 0.753 / 16.
- `slab_transmittance`: returns Bare thick-slab transmittance T (dimensionless); inputs slab N (dimensionless), d and lambda (length); theta (rad). `f64` error / limit: 2.823 / 16; `f32` error / limit: 0.977 / 16.
- `stack_absorptance`: returns Stack total absorptance A = 1 - R - T (dimensionless); inputs layer slice: N (dimensionless), d (length); lambda (length), theta (rad). `f64` error / limit: 2.250 / 16; `f32` error / limit: 1.500 / 16.
- `stack_reflectance`: returns Stack power reflectance R (dimensionless); inputs layer slice: N (dimensionless), d (length); lambda (length), theta (rad). `f64` error / limit: 2.000 / 16; `f32` error / limit: 1.000 / 16.
- `stack_reflection`: returns Stack reflection amplitude r (dimensionless); inputs layer slice: N (dimensionless), d (length); lambda (length), theta (rad). `f64` error / limit: 1.673 / 16; `f32` error / limit: 0.948 / 16.
- `stack_transmission`: returns Stack transmission amplitude t (dimensionless); inputs layer slice: N (dimensionless), d (length); lambda (length), theta (rad). `f64` error / limit: 2.866 / 16; `f32` error / limit: 1.595 / 16.
- `stack_transmittance`: returns Stack power transmittance T (dimensionless); inputs layer slice: N (dimensionless), d (length); lambda (length), theta (rad). `f64` error / limit: 2.532 / 16; `f32` error / limit: 2.438 / 16.
- `tristimulus`: returns Weighted spectrum XYZ (relative units, perfect reflector Y = 100); inputs spectrum (dimensionless), x/y/z weights (common unit). `f64` error / limit: 0.649 / 16; `f32` error / limit: 0.552 / 16.

## Sources

- The formulas come from standard optics: Fresnel coefficients, the Airy formula for a film, coherent recursion for a stack, incoherent sums for thick layers, two-phase ellipsometry, quarter-wave design, and the CIE tristimulus and CIELAB equations.
- The code is new. It uses only the maths of these methods, and it takes no code from another package.
- The reference values come from the Python libraries mpmath and numpy (both BSD-3-Clause), used as calculators.
- No CIE table is in the crate. The tables are your input.
- Sources and methods: 143 public functions; 139 have a complete entry, 4 are in the list of gaps. [The page of sources](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/bibliography.md) lists each work and the functions that use it.

[PROVENANCE.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/PROVENANCE.md) gives the sources, the methods and the table of citations in detail.

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Numbers with an uncertainty

The `Measured` type is shared by the ricemath libraries: it is the type of `ricemath_core::measured`. `Measured::new` gives the shared error, which `?` changes into `uncertain::UncertainError`.

Plain calls do not change. Use this section only when your inputs have a standard deviation. Each in-scope function has a second form with the suffix `_u` that takes a `Measured` number (value, `std_dev`) for each input, in the order of the plain function. The value of the result has the bits of the plain call. The result adds `std_dev` and a `warning` field.

| Plain call | Call with uncertainty |
|---|---|
| `brewster_angle(1.0, 1.5)` | `uncertain::brewster_angle_u(Measured::new(1.0, 0.001)?, Measured::new(1.5, 0.01)?)` |

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a worked example, warnings, unavailable outputs and correlated inputs.

Colour forms in `uncertain` accept independent measured components and return the
plain values with marginal standard deviations:

| Form | Inputs and output units |
|---|---|
| `chromaticity_u` | XYZ on one scale; dimensionless x and y |
| `cielab_u` | XYZ and white on one scale; CIELAB coordinates |
| `cielch_u` | CIELAB; lightness, chroma and hue in radians |
| `delta_e2000_u` | two CIELAB triples; dimensionless colour difference |
| `delta_e76_u` | two CIELAB triples; dimensionless colour difference |
| `tristimulus_u` | measured spectrum and caller weights; XYZ with perfect-reflector Y = 100 |
| `xyz_from_cielab_u` | CIELAB and white; XYZ on the white scale |

`tristimulus_u` needs caller workspace of four times the spectrum length.
Fixed-size forms reject varied inputs with no single finite slope, including hue
seams and coincident colour differences. Exact inputs retain the plain convention.
Output components share inputs; keep the original measurements for further propagation.
Precision: nominal values have the bits of the plain call; derivatives use f64.


## Release notes


### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `chromaticity_batch`, `delta_e76_batch` and `ideal_ar_index_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- New feature `simd`, off by default. With it, the batch functions use AVX2 when the processor has it. The results are the same.
- No change to the other functions or their results.

### 0.1.1 (2026-12-09)

- Released on crates.io as `ricemath-thinfilm` 0.1.1.

### 0.1.0 (2026-12-08)

- First release of the crate on crates.io.
- Works with `f32` and `f64`, in `no_std`, with no memory allocation and no unsafe code. The results are the same on every platform.
- Errors are checked values: a bad input gives an error, not a wrong number.
- 30 functions at the crate root: angles, colour, ellipsometry, single film, thick layers, boundaries, quarter-wave design and multilayer stacks.

The full list of changes, for all languages, is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

- [Worked examples](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/examples.md): four calculations from daily coating work, with code and results.

If you find a fault or have a question, open an issue at the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
