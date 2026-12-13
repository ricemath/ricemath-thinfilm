# ricemath-thinfilm, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This page is for people who call the library from C. The library has a header and two library files, one static and one shared. It has 58 functions. Each function works in `double` and in `float`. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout.

You need a Rust compiler (version 1.85 or newer) and a C compiler (C99 or newer). The commands here are for Linux.

```sh
cargo build --release -p ricemath-thinfilm-capi
```

This makes `target/release/libricemath_thinfilm_capi.a` (static) and `target/release/libricemath_thinfilm_capi.so` (shared). In your program, include the header:

```c
#include "ricemath_thinfilm.h"
```

The header is [capi/include/ricemath_thinfilm.h](https://github.com/ricemath/ricemath-thinfilm/blob/main/capi/include/ricemath_thinfilm.h). Link the static library like this:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_thinfilm_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the Rust target first. Then build the static library without `std` (link it into your firmware with the toolchain of the target):

```sh
cargo rustc --release -p ricemath-thinfilm-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_thinfilm_capi.a`. This build has a panic handler that spins. Link only one Rust static library into the firmware.

## Quick start

A program that gets a result. It finds the reflectance of a film on glass for S light. All lengths are in nanometres and the angle is in radians.

```c
#include "ricemath_thinfilm.h"
#include <stdio.h>

int main(void) {
    const rm_thinfilm_complex glass = {1.5, 0.0};
    const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
    double reflectance;
    int32_t code = rm_thinfilm_film_reflectance(RM_THINFILM_POLARIZATION_S,
        1.0, &film, &glass, 550.0, 0.3, &reflectance, NULL);
    if (code != RM_THINFILM_OK) {
        return 1;
    }
    (void)printf("film S: %.10g\n", reflectance);
    return 0;
}
```

```text
film S: 0.01640348202
```

A program that shows an error. Light cannot leave glass into air at all angles. The critical angle from air into glass does not exist, so the call returns a status code and fills `detail`.

```c
#include "ricemath_thinfilm.h"
#include <stdio.h>

int main(void) {
    rm_thinfilm_error_detail detail;
    double angle;
    int32_t code = rm_thinfilm_critical_angle(1.0, 1.5, &angle, &detail);
    if (code != RM_THINFILM_OK) {
        (void)printf("code %d, kind %s, argument %d\n", (int)code,
            rm_thinfilm_error_kind_name(code), (int)(code >> 8));
        (void)printf("reason: %s\n", detail.reason);
    }
    return 0;
}
```

```text
code 2, kind no_value, argument 0
reason: no total internal reflection
```

The longer program [capi/examples/example.c](https://github.com/ricemath/ricemath-thinfilm/blob/main/capi/examples/example.c) prints interface and film reflectances, a stack amplitude, a Brewster angle, a float result and an undefined critical angle with its error details. All lengths in it are nanometres. The gate compiles it against the static and the shared library and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
interface S: 0.040000000000000008
film S: 0.016403482020019646
film P: 0.012052778721359311
stack S: -0.63878454563835041 -6.2706503733146401e-05
Brewster: 0.98279372324732905
film S f32: 0.0164034776
critical: 2 2 0 no_value: no total internal reflection
```

## Functions

The library has 58 functions. This page has one section for each of them. The name of a C function is `rm_thinfilm_` and the function name. The `double` version has no suffix. The `float` version ends in `_f32`.

How to read a call:

- The arguments follow the order of the Rust function. Then come the output pointer `out` and the error detail pointer `detail`.
- Each function returns an `int32_t` status code, not the number. Read `out` only when the code is `RM_THINFILM_OK` (0).
- Polarization is an `int32_t`: `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1).
- A struct input is passed as a `const` pointer. An array `[T; N]` is passed as a pointer to N values in a row. An array output needs room for N values.
- A list of layers is passed as `layers` and `layers_len` (type `size_t`). The first layer is on the ambient side. At most `RM_THINFILM_MAX_LAYERS` (64) layers are allowed.
- `tristimulus` takes four pointers (`spectrum`, `x_weights`, `y_weights`, `z_weights`) and one shared length `len`. You supply the colour weights. The library has no built-in colour matching or light source tables.
- `bragg_reflectance` takes the number of pairs as `uint32_t`. The high-index layer comes first.

Conventions:

- The time factor is `exp(-i omega t)`. A refractive index is `N = n + i k`, with `n > 0` and `k >= 0`.
- Indices have no unit. The index of the ambient medium and the exit index of a slab are real.
- Thickness and vacuum wavelength use one length unit that you choose. Angles are in radians from the normal.
- The tangential index is `n0 sin(theta0)`. The forward normal index has a real part and an imaginary part that are not negative.
- At normal incidence the P reflection coefficient is `r_p = -r_s`.
- The specifications in [spec/](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/) give the input limits and the mathematical results.

The two structs:

- `rm_thinfilm_complex` has `double re` (real part) then `double im` (imaginary part).
- `rm_thinfilm_layer` has `rm_thinfilm_complex index` then `double thickness`.
- The `_f32` types (`rm_thinfilm_complex_f32`, `rm_thinfilm_layer_f32`) have the same fields with `float`.

Each example block below is the body of `main`. A complete program has these lines before it:

```c
#include "ricemath_thinfilm.h"
#include <stdio.h>
```

Each example block is followed by the output that it prints. A test of the repository builds each block, runs it and compares the output with the page.

| Function | Module | Output |
|---|---|---|
| [`normal_index`](#normal_index) | `interface` | forward normal index q |
| [`fresnel_reflection`](#fresnel_reflection) | `interface` | amplitude r |
| [`fresnel_transmission`](#fresnel_transmission) | `interface` | amplitude t |
| [`interface_reflectance`](#interface_reflectance) | `interface` | power R |
| [`interface_transmittance`](#interface_transmittance) | `interface` | power T |
| [`rough_reflection`](#rough_reflection) | `interface` | rough amplitude r |
| [`debye_waller_reflection`](#debye_waller_reflection) | `interface` | Debye-Waller amplitude r |
| [`rough_transmission`](#rough_transmission) | `interface` | rough amplitude t |
| [`rough_interface_reflectance`](#rough_interface_reflectance) | `interface` | rough power R |
| [`film_reflection`](#film_reflection) | `film` | amplitude r |
| [`film_transmission`](#film_transmission) | `film` | amplitude t |
| [`film_reflectance`](#film_reflectance) | `film` | power R |
| [`film_transmittance`](#film_transmittance) | `film` | power T |
| [`film_phase_thickness`](#film_phase_thickness) | `film` | complex phase thickness |
| [`film_extremum_wavelength`](#film_extremum_wavelength) | `film` | extremum wavelength (film length unit) |
| [`film_thickness_from_fringes`](#film_thickness_from_fringes) | `film` | thickness (wavelength unit) |
| [`stack_reflection`](#stack_reflection) | `stack` | amplitude r |
| [`stack_transmission`](#stack_transmission) | `stack` | amplitude t |
| [`stack_reflectance`](#stack_reflectance) | `stack` | power R |
| [`stack_transmittance`](#stack_transmittance) | `stack` | power T |
| [`stack_absorptance`](#stack_absorptance) | `stack` | total A = 1 - R - T |
| [`stack_layer_absorptance`](#stack_layer_absorptance) | `stack` | absorptance of one layer |
| [`stack_layer_absorptances`](#stack_layer_absorptances) | `stack` | `layers_len` values, absorptance of each layer |
| [`stack_flux_at`](#stack_flux_at) | `stack` | net power flux at a depth in a layer |
| [`stack_absorption_density`](#stack_absorption_density) | `stack` | absorbed power per length at a depth in a layer |
| [`internal_transmittance`](#internal_transmittance) | `incoherent` | single-pass intensity attenuation |
| [`cascade_reflectance`](#cascade_reflectance) | `incoherent` | incoherent power R |
| [`cascade_transmittance`](#cascade_transmittance) | `incoherent` | incoherent power T |
| [`slab_reflectance`](#slab_reflectance) | `incoherent` | incoherent power R |
| [`slab_transmittance`](#slab_transmittance) | `incoherent` | incoherent power T |
| [`incoherent_stack_reflectance`](#incoherent_stack_reflectance) | `incoherent` | incoherent power R |
| [`incoherent_stack_transmittance`](#incoherent_stack_transmittance) | `incoherent` | incoherent power T |
| [`incoherent_stack_absorptance`](#incoherent_stack_absorptance) | `incoherent` | incoherent absorptance 1 - R - T |
| [`ellipsometric_angles`](#ellipsometric_angles) | `ellipsometry` | [psi, delta] (rad) |
| [`pseudo_dielectric`](#pseudo_dielectric) | `ellipsometry` | pseudo dielectric function |
| [`stack_ellipsometric_angles`](#stack_ellipsometric_angles) | `ellipsometry` | [psi, delta] (rad) of a stack |
| [`rho_from_angles`](#rho_from_angles) | `ellipsometry` | ratio rho = tan(psi) exp(i delta) |
| [`ellipsometric_nsc`](#ellipsometric_nsc) | `ellipsometry` | [N, S, C] = [cos 2psi, sin 2psi cos delta, sin 2psi sin delta] |
| [`pseudo_dielectric_from_angles`](#pseudo_dielectric_from_angles) | `ellipsometry` | pseudo dielectric function from psi and delta |
| [`brewster_angle`](#brewster_angle) | `angles` | Brewster angle (rad) |
| [`critical_angle`](#critical_angle) | `angles` | critical angle (rad) |
| [`refraction_angle`](#refraction_angle) | `angles` | refraction angle (rad) |
| [`tir_phase_shifts`](#tir_phase_shifts) | `angles` | [s, p] phase shifts (rad) |
| [`tir_phase_difference`](#tir_phase_difference) | `angles` | p minus s phase shift (rad) |
| [`penetration_depth`](#penetration_depth) | `angles` | evanescent depth (wavelength unit) |
| [`tristimulus`](#tristimulus) | `color` | [X, Y, Z], perfect reflector Y = 100 |
| [`chromaticity`](#chromaticity) | `color` | [x, y] |
| [`cielab`](#cielab) | `color` | [L*, a*, b*] |
| [`xyz_from_cielab`](#xyz_from_cielab) | `color` | [X, Y, Z] |
| [`cielch`](#cielch) | `color` | [L*, C*, h] |
| [`delta_e76`](#delta_e76) | `color` | CIE 1976 colour difference |
| [`delta_e2000`](#delta_e2000) | `color` | CIEDE2000 colour difference |
| [`quarter_wave_thickness`](#quarter_wave_thickness) | `quarterwave` | thickness (wavelength unit) |
| [`bragg_reflectance`](#bragg_reflectance) | `quarterwave` | design-wavelength power R |
| [`bragg_bandwidth`](#bragg_bandwidth) | `quarterwave` | fractional band width in lambda0/lambda |
| [`ideal_ar_index`](#ideal_ar_index) | `quarterwave` | ideal single-layer index sqrt(ambient substrate) |
| [`quarter_wave_ar_reflectance`](#quarter_wave_ar_reflectance) | `quarterwave` | reflectance of a quarter-wave film |
| [`v_coat_thicknesses`](#v_coat_thicknesses) | `quarterwave` | [outer, inner] thickness (wavelength unit) |

### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:**

  ```c
  int32_t rm_thinfilm_normal_index(const rm_thinfilm_complex *index, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k). | Real part above 0; imaginary part 0 or more. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): forward normal index q
  - A complex number: the index of the wave along the normal.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The result is not finite. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_normal_index_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_normal_index(&glass, 0.0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
1.5 0
```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:**

  ```c
  int32_t rm_thinfilm_fresnel_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light comes from. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light enters. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude r
  - A complex number: the Fresnel amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_fresnel_reflection_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_fresnel_reflection(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.2 0
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:**

  ```c
  int32_t rm_thinfilm_fresnel_transmission(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light comes from. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light enters. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude t
  - A complex number: the Fresnel amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_fresnel_transmission_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_fresnel_transmission(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.8 0
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:**

  ```c
  int32_t rm_thinfilm_interface_reflectance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light comes from. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light enters. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power R
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_interface_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_interface_reflectance(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.04
```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:**

  ```c
  int32_t rm_thinfilm_interface_transmittance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light comes from. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the medium that the light enters. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power T
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_interface_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_interface_transmittance(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.96
```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `rough_reflection`

- **In plain words:** Tells you the reflected light amplitude at a boundary that is rough. You need it when a surface is not perfectly smooth.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Refractive index of the first medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Refractive index of the second medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The tangential index, n0 sin(theta0). | Finite, 0 or more. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `roughness` | `double` | caller length unit, the same as the wavelength | Root mean square height of the surface roughness. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): rough amplitude r
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_rough_reflection_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_rough_reflection(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, 550.0, 2.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.1996870279 0
```

- **Method:** It multiplies the smooth reflection coefficient by exp(-2 k1 k2 s^2) (the Nevot-Croce form), with k = 2 pi q / wavelength and roughness s.

### `debye_waller_reflection`

- **In plain words:** Tells you the reflected light amplitude at a rough boundary, with the Debye-Waller form. You need it to compare the two models of roughness.
- **Call:**

  ```c
  int32_t rm_thinfilm_debye_waller_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Refractive index of the first medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Refractive index of the second medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The tangential index, n0 sin(theta0). | Finite, 0 or more. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `roughness` | `double` | caller length unit, the same as the wavelength | Root mean square height of the surface roughness. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): Debye-Waller amplitude r
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_debye_waller_reflection_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_debye_waller_reflection(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, 550.0, 2.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.1997912975 0
```

- **Method:** It multiplies the smooth reflection coefficient by exp(-2 k1^2 s^2), with k = 2 pi q / wavelength and roughness s.

### `rough_transmission`

- **In plain words:** Tells you the transmitted light amplitude at a boundary that is rough. You need it when a surface is not perfectly smooth.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_transmission(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Refractive index of the first medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Refractive index of the second medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The tangential index, n0 sin(theta0). | Finite, 0 or more. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `roughness` | `double` | caller length unit, the same as the wavelength | Root mean square height of the surface roughness. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): rough amplitude t
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_rough_transmission_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_rough_transmission(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, 550.0, 2.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.8000522046 0
```

- **Method:** It multiplies the smooth transmission coefficient by exp((k1 - k2)^2 s^2 / 2), with k = 2 pi q / wavelength and roughness s.

### `rough_interface_reflectance`

- **In plain words:** Tells you the share of light power that a rough boundary reflects. You need it to see how roughness lowers the reflectance.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_interface_reflectance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `incident` | `const rm_thinfilm_complex *` | none | Refractive index of the first medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | Refractive index of the second medium. | Finite, above 0. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The tangential index, n0 sin(theta0). | Finite, 0 or more. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `roughness` | `double` | caller length unit, the same as the wavelength | Root mean square height of the surface roughness. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): rough power R
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_rough_interface_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex air = {1.0, 0.0};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_rough_interface_reflectance(RM_THINFILM_POLARIZATION_S, &air, &glass,
        0.0, 550.0, 2.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.03987490913
```

- **Method:** It squares the size of the rough reflection coefficient of the Nevot-Croce form.

### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_reflection(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `film` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | One layer, with a complex refractive index (n + i k) and a thickness. | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude r
  - A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_reflection_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_film_reflection(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        &glass, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.1280368142 -0.003171155644
```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_transmission(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `film` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | One layer, with a complex refractive index (n + i k) and a thickness. | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude t
  - A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_transmission_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_film_transmission(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        &glass, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.03002663669 0.7987899712
```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `film` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | One layer, with a complex refractive index (n + i k) and a thickness. | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power R
  - A number from 0 to 1: the share of the light power that is reflected.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_film_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        &glass, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.01640348202
```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `film` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | One layer, with a complex refractive index (n + i k) and a thickness. | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power T
  - A number from 0 to 1: the share of the light power that goes through.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The light power in the ambient is 0 or less. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_film_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        &glass, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.983596518
```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `film_phase_thickness`

- **In plain words:** Tells you the phase that the light gains when it crosses one film once. You need it to see if the light waves in the film add up or cancel out.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_phase_thickness(double ambient, const rm_thinfilm_layer *film, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `film` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The film: complex index and thickness. | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): complex phase thickness
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_phase_thickness_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
rm_thinfilm_complex out;
if (rm_thinfilm_film_phase_thickness(1.0, &film, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
1.533776518 0
```

- **Method:** It uses beta = 2 pi d q / wavelength, with the thickness d and the normal index q of the film.

### `film_extremum_wavelength`

- **In plain words:** Tells you at which wavelength a film shows a peak or a dip of its reflectance. You need it to predict the colour of a fringe.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_extremum_wavelength(double ambient, double film_index, double thickness, double angle, double order, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `film_index` | `double` | none | Real refractive index of the film. | Finite, above 0. |
  | `thickness` | `double` | caller length unit | Thickness of the film. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `order` | `double` | none | Order of the extremum, a whole number. | 1 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): extremum wavelength (film length unit)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The film index is not above the tangential index (the light cannot enter the film). Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_extremum_wavelength_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_film_extremum_wavelength(1.0, 1.38, 99.6,
        0.3, 1.0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
537.0378516
```

- **Method:** It solves 2 beta = order pi, which gives wavelength = 4 d q / order.

### `film_thickness_from_fringes`

- **In plain words:** Tells you the thickness of a film from the wavelengths of two fringes. You need it to measure a film with a spectrometer.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_thickness_from_fringes(double ambient, double film_index, double angle, double wavelength_1, double wavelength_2, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `film_index` | `double` | none | Real refractive index of the film. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `wavelength_1` | `double` | caller length unit | Wavelength of the first fringe. | Finite, above 0. |
  | `wavelength_2` | `double` | caller length unit | Wavelength of the second fringe. | Finite, above 0, not equal to `wavelength_1`. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): thickness (wavelength unit)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The film index is not above the tangential index, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_film_thickness_from_fringes_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_film_thickness_from_fringes(1.0, 1.38, 0.3,
        549.0, 183.0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
101.8185214
```

- **Method:** It uses d = w1 w2 / (2 q |w1 - w2|) for two fringes with orders that differ by 2.

### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_reflection(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The list of layers, from the ambient side to the substrate side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude r
  - A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_reflection_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_stack_reflection(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.6553703367 0.006548524505
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_transmission(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The list of layers, from the ambient side to the substrate side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): amplitude t
  - A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_transmission_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
rm_thinfilm_complex out;
if (rm_thinfilm_stack_transmission(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
-0.6081605219 0.02676232447
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The list of layers, from the ambient side to the substrate side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power R
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.4295531614
```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The list of layers, from the ambient side to the substrate side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): power T
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The light power in the ambient is 0 or less. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.5704468386
```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The list of layers, from the ambient side to the substrate side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Complex refractive index (n + i k) of the material under the layers. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): total A = 1 - R - T
  - A number from 0 to 1: one minus the reflectance minus the transmittance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_absorptance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
-4.440892099e-16
```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `stack_layer_absorptance`

- **In plain words:** Tells you how much light power one layer of a stack absorbs. You need it to see which layer heats up or makes the photocurrent.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_layer_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Refractive index of the substrate. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `layer` | `size_t` | index: none; thickness: caller length unit | A layer. | Index valid; thickness finite and 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): absorptance of one layer
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_layer_absorptance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_layer_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, 0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
-2.220446049e-16
```

- **Method:** It takes the net power flux that enters the layer at its top, minus the flux that leaves at its bottom.

### `stack_layer_absorptances`

- **In plain words:** Tells you how much light power each layer of a stack absorbs. You need it to see where in a stack the light is lost.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_layer_absorptances(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Refractive index of the substrate. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): `layers_len` values, absorptance of each layer
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_layer_absorptances_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_layer_absorptances(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
-2.220446049e-16
```

- **Method:** It does the calculation of `stack_layer_absorptance` for each layer.

### `stack_flux_at`

- **In plain words:** Tells you the net light power flux at one depth inside one layer. You need it to follow the light through a layer.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_flux_at(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Refractive index of the substrate. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `layer` | `size_t` | index: none; thickness: caller length unit | A layer. | Index valid; thickness finite and 0 or more. |
  | `depth` | `double` | caller length unit | Depth below the top of the layer. | From 0 to the layer thickness. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): net power flux at a depth in a layer
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_flux_at_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_flux_at(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, 0, 20.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.5704468386
```

- **Method:** It adds the forward and backward waves at that depth and takes the net flux.

### `stack_absorption_density`

- **In plain words:** Tells you how much light power the material absorbs at one depth inside one layer, for each unit of length. You need it to map where the heat or the carriers start.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_absorption_density(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Refractive index of the substrate. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `layer` | `size_t` | index: none; thickness: caller length unit | A layer. | Index valid; thickness finite and 0 or more. |
  | `depth` | `double` | caller length unit | Depth below the top of the layer. | From 0 to the layer thickness. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): absorbed power per length at a depth in a layer
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_absorption_density_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_absorption_density(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, &glass, 550.0,
        0.3, 0, 20.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0
```

- **Method:** It takes the derivative of the net power flux with depth, with a minus sign.

### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:**

  ```c
  int32_t rm_thinfilm_internal_transmittance(const rm_thinfilm_layer *layer, double tangential_index, double wavelength, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layer` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | A layer with a complex index and a thickness (limits as for a film). | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): single-pass intensity attenuation
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_internal_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
double out;
if (rm_thinfilm_internal_transmittance(&film, 0.0, 550.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
1
```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:**

  ```c
  int32_t rm_thinfilm_cascade_reflectance(double front_reflectance, double front_transmittance, double front_reflectance_back, double front_transmittance_back, double back_reflectance, double internal, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_reflectance` | `double` | none | Reflectance of the front surface from outside. | 0 to 1. |
  | `front_transmittance` | `double` | none | Transmittance of the front surface from outside. | 0 to 1. |
  | `front_reflectance_back` | `double` | none | Reflectance of the front surface from inside. | 0 to 1. |
  | `front_transmittance_back` | `double` | none | Transmittance of the front surface from inside. | 0 to 1. |
  | `back_reflectance` | `double` | none | Reflectance of the back surface from inside. | 0 to 1. |
  | `internal` | `double` | none | Internal transmittance of the layer. | 0 to 1. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power R
  - A number: the total reflectance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is not finite or is outside 0 to 1. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The result is not finite. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_cascade_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_cascade_reflectance(0.04, 0.96, 0.04,
        0.96, 0.04, 0.9,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.06989858857
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:**

  ```c
  int32_t rm_thinfilm_cascade_transmittance(double front_transmittance, double front_reflectance_back, double back_reflectance, double back_transmittance, double internal, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_transmittance` | `double` | none | Transmittance of the front surface from outside. | 0 to 1. |
  | `front_reflectance_back` | `double` | none | Reflectance of the front surface from inside. | 0 to 1. |
  | `back_reflectance` | `double` | none | Reflectance of the back surface from inside. | 0 to 1. |
  | `back_transmittance` | `double` | none | Transmittance of the back surface from inside. | 0 to 1. |
  | `internal` | `double` | none | Internal transmittance of the layer. | 0 to 1. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power T
  - A number: the total transmittance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is not finite or is outside 0 to 1. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The result is not finite. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_cascade_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_cascade_transmittance(0.96, 0.04, 0.04,
        0.96, 0.9, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.8305163492
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:**

  ```c
  int32_t rm_thinfilm_slab_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `slab` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The plate, with a complex index and a thickness (limits as for a film). | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `exit` | `double` | none | Refractive index of the medium behind the plate. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power R
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_slab_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
double out;
if (rm_thinfilm_slab_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        1.5, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.03084454876
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:**

  ```c
  int32_t rm_thinfilm_slab_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | The way the light wave swings. | Only 0 or 1. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `slab` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The plate, with a complex index and a thickness (limits as for a film). | Index valid; thickness finite and 0 or more. Not NULL. The library only reads it. |
  | `exit` | `double` | none | Refractive index of the medium behind the plate. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power T
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_slab_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
double out;
if (rm_thinfilm_slab_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, &film,
        1.5, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.9691554512
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `incoherent_stack_reflectance`

- **In plain words:** Tells you the share of light power that a stack of thick layers reflects, when the waves lose their phase. You need it for glass plates and other layers that are far too thick for fringes.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `exit` | `double` | none | Real refractive index of the medium behind the layers. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power R
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The incident flux is not positive, the series does not converge, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_incoherent_stack_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
double out;
if (rm_thinfilm_incoherent_stack_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, 1.5, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.2358584069
```

- **Method:** It adds the power (not the waves) of all reflections, layer by layer, from the exit side.

### `incoherent_stack_transmittance`

- **In plain words:** Tells you the share of light power that a stack of thick layers lets through, when the waves lose their phase. You need it for glass plates and other layers that are far too thick for fringes.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `exit` | `double` | none | Real refractive index of the medium behind the layers. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent power T
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The incident flux is not positive, the series does not converge, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_incoherent_stack_transmittance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
double out;
if (rm_thinfilm_incoherent_stack_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, 1.5, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.7641415931
```

- **Method:** It adds the power (not the waves) of all reflections, layer by layer, from the exit side.

### `incoherent_stack_absorptance`

- **In plain words:** Tells you the share of light power that a stack of thick layers absorbs, when the waves lose their phase. You need it to see the loss in thick glass or filters.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | Polarization of the light, `RM_THINFILM_POLARIZATION_S` (0) or `RM_THINFILM_POLARIZATION_P` (1). | Only 0 or 1. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `exit` | `double` | none | Real refractive index of the medium behind the layers. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): incoherent absorptance 1 - R - T
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The incident flux is not positive, the series does not converge, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_incoherent_stack_absorptance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
double out;
if (rm_thinfilm_incoherent_stack_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers,
        2, 1.5, 550.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
-1.110223025e-16
```

- **Method:** It takes 1 - R - T of the incoherent sums.

### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_ellipsometric_angles(const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | `const rm_thinfilm_complex *` | none | Complex reflection coefficient for P light. | Both parts finite; not 0. Not NULL. The library only reads it. |
  | `r_s` | `const rm_thinfilm_complex *` | none | Complex reflection coefficient for S light. | Both parts finite; not 0. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[2]`): [psi, delta] (rad)
  - Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_ellipsometric_angles_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex r_p = {0.1, -0.02};
const rm_thinfilm_complex r_s = {-0.3, 0.05};
double out[2];
if (rm_thinfilm_ellipsometric_angles(&r_p, &r_s, out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out[0], out[1]);
```

```text
0.3235280107 3.109345771
```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_pseudo_dielectric(const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double ambient, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | `const rm_thinfilm_complex *` | none | Complex reflection coefficient for P light. | Both parts finite; not 0. Not NULL. The library only reads it. |
  | `r_s` | `const rm_thinfilm_complex *` | none | Complex reflection coefficient for S light. | Both parts finite; not 0. Not NULL. The library only reads it. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of incidence in radians. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): pseudo dielectric function
  - A complex number: the pseudo dielectric function.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_pseudo_dielectric_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_complex r_p = {0.1, -0.02};
const rm_thinfilm_complex r_s = {-0.3, 0.05};
rm_thinfilm_complex out;
if (rm_thinfilm_pseudo_dielectric(&r_p, &r_s, 1.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.1209847358 -0.001640561546
```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `stack_ellipsometric_angles`

- **In plain words:** Tells you the ellipsometric angles psi and delta of a coating stack. You need it to compare a model with an ellipsometer measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_ellipsometric_angles(double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `layers` | `const rm_thinfilm_layer *` | index: none; thickness: caller length unit | The layers, first layer on the ambient side. | At most `RM_THINFILM_MAX_LAYERS` (64) layers; each valid. Not NULL. The library only reads it. |
  | `layers_len` | `size_t` | count | Number of layers in `layers`. | At most 64. It counts as one argument position. |
  | `substrate` | `const rm_thinfilm_complex *` | none | Refractive index of the substrate. | Finite, above 0 (real part); 0 or more (imaginary part). Not NULL. The library only reads it. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): [psi, delta] (rad) of a stack
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number, or r_p or r_s is 0. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_stack_ellipsometric_angles_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
const rm_thinfilm_complex glass = {1.5, 0.0};
double out;
if (rm_thinfilm_stack_ellipsometric_angles(1.0, layers, 2,
        &glass, 550.0, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.7587138511
```

- **Method:** It takes rho = r_p / r_s of the stack and gives psi and delta from rho = tan(psi) exp(i delta).

### `rho_from_angles`

- **In plain words:** Tells you the complex ratio rho that the angles psi and delta describe. You need it to go from instrument angles to the reflection ratio.
- **Call:**

  ```c
  int32_t rm_thinfilm_rho_from_angles(double psi, double delta, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | Ellipsometric angle psi. | Finite, 0 or more, below pi/2. |
  | `delta` | `double` | radians | Ellipsometric angle delta. | Finite. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): ratio rho = tan(psi) exp(i delta)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_rho_from_angles_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
rm_thinfilm_complex out;
if (rm_thinfilm_rho_from_angles(0.5, 1.0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.295168495 0.4596976941
```

- **Method:** It uses rho = tan(psi) exp(i delta).

### `ellipsometric_nsc`

- **In plain words:** Tells you the three numbers N, S and C that describe the polarization change from psi and delta. You need them when an instrument reports them. Some instruments flip the sign of S.
- **Call:**

  ```c
  int32_t rm_thinfilm_ellipsometric_nsc(double psi, double delta, double out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | Ellipsometric angle psi. | Finite, 0 or more, below pi/2. |
  | `delta` | `double` | radians | Ellipsometric angle delta. | Finite. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[3]`): [N, S, C] = [cos 2psi, sin 2psi cos delta, sin 2psi sin delta]
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_ellipsometric_nsc_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out[3];
if (rm_thinfilm_ellipsometric_nsc(0.5, 1.0, out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g %.10g\n", out[0], out[1], out[2]);
```

```text
0.5403023059 0.4546487134 0.7080734183
```

- **Method:** It uses N = cos(2 psi), S = sin(2 psi) cos(delta) and C = sin(2 psi) sin(delta).

### `pseudo_dielectric_from_angles`

- **In plain words:** Tells you the pseudo dielectric function of a sample from psi and delta, as if the sample were one bare surface. You need it for a first look at a measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_pseudo_dielectric_from_angles(double psi, double delta, double ambient, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | Ellipsometric angle psi. | Finite, 0 or more, below pi/2. |
  | `delta` | `double` | radians | Ellipsometric angle delta. | Finite. |
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`rm_thinfilm_complex *`): pseudo dielectric function from psi and delta
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): rho is -1, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_pseudo_dielectric_from_angles_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
rm_thinfilm_complex out;
if (rm_thinfilm_pseudo_dielectric_from_angles(0.5, 1.0, 1.0,
        0.3, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out.re, out.im);
```

```text
0.08650504642 -0.003021793958
```

- **Method:** It turns psi and delta into rho, then uses the two-phase formula for the pseudo dielectric function.

### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:**

  ```c
  int32_t rm_thinfilm_brewster_angle(double incident, double transmitted, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Real refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Real refractive index of the second medium. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): Brewster angle (rad)
  - The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_brewster_angle_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_brewster_angle(1.0, 1.5, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.9827937232
```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:**

  ```c
  int32_t rm_thinfilm_critical_angle(double incident, double transmitted, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Real refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Real refractive index of the second medium. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): critical angle (rad)
  - The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_critical_angle_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_critical_angle(1.5, 1.0, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.7297276562
```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:**

  ```c
  int32_t rm_thinfilm_refraction_angle(double incident, double transmitted, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Real refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Real refractive index of the second medium. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal (the line at a right angle to the surface). | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): refraction angle (rad)
  - The angle of the bent ray in radians, from the normal.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The light cannot enter (total internal reflection). A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_refraction_angle_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_refraction_angle(1.0, 1.5, 0.3,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.1983107505
```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `tir_phase_shifts`

- **In plain words:** Tells you the phase jump of S light and of P light at total internal reflection. You need it for prisms and for Fresnel rhombs.
- **Call:**

  ```c
  int32_t rm_thinfilm_tir_phase_shifts(double incident, double transmitted, double angle, double out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Refractive index of the second medium. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[2]`): [s, p] phase shifts (rad)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_tir_phase_shifts_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out[2];
if (rm_thinfilm_tir_phase_shifts(1.5, 1.0, 0.9,
        out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out[0], out[1]);
```

```text
-1.169039126 -1.958601087
```

- **Method:** It takes the arguments of the Fresnel reflection coefficients above the critical angle.

### `tir_phase_difference`

- **In plain words:** Tells you the phase difference between P light and S light at total internal reflection. You need it to design a Fresnel rhomb.
- **Call:**

  ```c
  int32_t rm_thinfilm_tir_phase_difference(double incident, double transmitted, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Refractive index of the second medium. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): p minus s phase shift (rad)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_tir_phase_difference_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_tir_phase_difference(1.5, 1.0, 0.9,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
-0.7895619613
```

- **Method:** It takes the P phase shift minus the S phase shift.

### `penetration_depth`

- **In plain words:** Tells you how far the light field reaches into the second material at total internal reflection. You need it for evanescent-wave sensors.
- **Call:**

  ```c
  int32_t rm_thinfilm_penetration_depth(double incident, double transmitted, double angle, double wavelength, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | Refractive index of the first medium. | Finite, above 0. |
  | `transmitted` | `double` | none | Refractive index of the second medium. | Finite, above 0. |
  | `angle` | `double` | radians | Angle of the light from the normal. | 0 or more, below pi/2. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): evanescent depth (wavelength unit)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_penetration_depth_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_penetration_depth(1.5, 1.0, 0.9,
        550.0, &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
141.8884631
```

- **Method:** It uses depth = wavelength / (2 pi n1 w), with w = sqrt(sin(angle)^2 - (n2/n1)^2).

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:**

  ```c
  int32_t rm_thinfilm_tristimulus(const double *spectrum, const double *x_weights, const double *y_weights, const double *z_weights, size_t len, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `spectrum` | `const double *` | none | Reflectance or transmittance at each sample wavelength. | Finite; `len` above 0. Not NULL. The library only reads it. |
  | `x_weights` | `const double *` | none | Weights for X at the same wavelengths (colour-matching function times light source times step). | Finite. Not NULL. The library only reads it. |
  | `y_weights` | `const double *` | none | The same for Y. | Finite; the sum is not 0. Not NULL. The library only reads it. |
  | `z_weights` | `const double *` | none | The same for Z. | Finite. Not NULL. The library only reads it. |
  | `len` | `size_t` | count | Length of the spectrum and of each weight array. | Above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): [X, Y, Z], perfect reflector Y = 100
  - Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_tristimulus_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double spectrum[4] = {0.2, 0.5, 0.8, 0.4};
const double x_weights[4] = {1.0, 2.0, 3.0, 1.0};
const double y_weights[4] = {1.0, 3.0, 2.0, 1.0};
const double z_weights[4] = {3.0, 1.0, 0.5, 0.1};
double out;
if (rm_thinfilm_tristimulus(spectrum, x_weights, y_weights,
        z_weights, 4, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
57.14285714
```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:**

  ```c
  int32_t rm_thinfilm_chromaticity(const double xyz[3], double out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `const double[3]` | none (Y of a perfect reflector is 100) | The three colour values `[X, Y, Z]`. | Finite, and 0 or more for `cielab`. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[2]`): [x, y]
  - Two numbers `[x, y]`.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A value is not finite. X + Y + Z is 0. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_chromaticity_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double xyz[3] = {40.0, 30.0, 20.0};
double out[2];
if (rm_thinfilm_chromaticity(xyz, out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out[0], out[1]);
```

```text
0.4444444444 0.3333333333
```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:**

  ```c
  int32_t rm_thinfilm_cielab(const double xyz[3], const double white[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `const double[3]` | none (Y of a perfect reflector is 100) | The colour values `[X, Y, Z]` of the sample. | Finite, and 0 or more for `cielab`. Not NULL. The library only reads it. |
  | `white` | `const double[3]` | same as the colour values | The colour values of the white light. | Finite, above 0. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[3]`): [L*, a*, b*]
  - Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_cielab_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double xyz[3] = {40.0, 30.0, 20.0};
const double white[3] = {95.0, 100.0, 109.0};
double out[3];
if (rm_thinfilm_cielab(xyz, white, out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g %.10g\n", out[0], out[1], out[2]);
```

```text
61.65422221 40.03970174 20.2378841
```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `xyz_from_cielab`

- **In plain words:** Tells you the CIE XYZ colour values of a CIELAB colour. You need it to go back from a colour difference space to light values.
- **Call:**

  ```c
  int32_t rm_thinfilm_xyz_from_cielab(const double lab[3], const double white[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `const double[3]` | none | The CIELAB colour L*, a*, b*, three numbers in a row. | Finite. Not NULL. The library only reads it. |
  | `white` | `const double[3]` | same as the colour values | The white point X, Y, Z, three numbers in a row. | Finite, above 0. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[3]`): [X, Y, Z]
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_xyz_from_cielab_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double lab[3] = {50.0, 20.0, -30.0};
const double white[3] = {95.0, 100.0, 109.0};
double out[3];
if (rm_thinfilm_xyz_from_cielab(lab, white, out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g %.10g\n", out[0], out[1], out[2]);
```

```text
21.4536756 18.41865185 40.50892163
```

- **Method:** It inverts the CIELAB formulas for the given white point.

### `cielch`

- **In plain words:** Tells you the lightness, chroma and hue angle of a CIELAB colour. You need it to talk about colour as lightness, strength and hue.
- **Call:**

  ```c
  int32_t rm_thinfilm_cielch(const double lab[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `const double[3]` | none | The CIELAB colour L*, a*, b*, three numbers in a row. | Finite. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[3]`): [L*, C*, h]
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_cielch_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double lab[3] = {50.0, 20.0, -30.0};
double out[3];
if (rm_thinfilm_cielch(lab, out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g %.10g\n", out[0], out[1], out[2]);
```

```text
50 36.05551275 5.300391584
```

- **Method:** It uses C = hypot(a, b) and h = atan2(b, a), with h in [0, 2 pi).

### `delta_e76`

- **In plain words:** Tells you how different two colours look, with the simple CIE 1976 distance. You need it for a quick colour match check.
- **Call:**

  ```c
  int32_t rm_thinfilm_delta_e76(const double lab1[3], const double lab2[3], double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `const double[3]` | none | The first CIELAB colour. | Finite. Not NULL. The library only reads it. |
  | `lab2` | `const double[3]` | none | The second CIELAB colour. | Finite. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): CIE 1976 colour difference
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_delta_e76_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double lab1[3] = {50.0, 20.0, -30.0};
const double lab2[3] = {52.0, 18.0, -28.0};
double out;
if (rm_thinfilm_delta_e76(lab1, lab2, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
3.464101615
```

- **Method:** It takes the Euclidean distance between the two CIELAB colours.

### `delta_e2000`

- **In plain words:** Tells you how different two colours look, with the CIEDE2000 formula, which follows the eye better than the simple distance. You need it for a careful colour match check.
- **Call:**

  ```c
  int32_t rm_thinfilm_delta_e2000(const double lab1[3], const double lab2[3], double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `const double[3]` | none | The first CIELAB colour. | Finite. Not NULL. The library only reads it. |
  | `lab2` | `const double[3]` | none | The second CIELAB colour. | Finite. Not NULL. The library only reads it. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): CIEDE2000 colour difference
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_delta_e2000_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
const double lab1[3] = {50.0, 20.0, -30.0};
const double lab2[3] = {52.0, 18.0, -28.0};
double out;
if (rm_thinfilm_delta_e2000(lab1, lab2, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
2.260555474
```

- **Method:** It uses the CIEDE2000 formula with the weights kL = kC = kH = 1.

### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:**

  ```c
  int32_t rm_thinfilm_quarter_wave_thickness(double index, double wavelength, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `double` | none | Refractive index of the layer. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Wavelength of the light in vacuum. | Finite, above 0. |
  | `tangential_index` | `double` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): thickness (wavelength unit)
  - The thickness, in the same length unit as the wavelength.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): `tangential_index` is equal to or more than `index`. A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_quarter_wave_thickness_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_quarter_wave_thickness(1.5, 550.0, 0.0,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
91.66666667
```

- **Method:** It divides the wavelength by four times the normal index.

### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:**

  ```c
  int32_t rm_thinfilm_bragg_reflectance(double high, double low, uint32_t pairs, double ambient, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `double` | none | Index of the high-index layer, next to the ambient. | Finite, above 0. |
  | `low` | `double` | none | Index of the low-index layer. | Finite, above 0. |
  | `pairs` | `uint32_t` | count | Number of high and low layer pairs. | A whole number. |
  | `ambient` | `double` | none | Refractive index of the medium that the light comes from. | Finite, above 0. |
  | `substrate` | `double` | none | Real refractive index of the substrate. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): design-wavelength power R
  - A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_bragg_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_bragg_reflectance(2.4, 1.38, 4,
        1.0, 1.5, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.9686368593
```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:**

  ```c
  int32_t rm_thinfilm_bragg_bandwidth(double high, double low, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `double` | none | Index of the high-index layer. | Finite, above 0. |
  | `low` | `double` | none | Index of the low-index layer. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): fractional band width in lambda0/lambda
  - The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): A result that is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_bragg_bandwidth_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_bragg_bandwidth(2.4, 1.38, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.3478849267
```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### `ideal_ar_index`

- **In plain words:** Tells you which refractive index one anti-reflection layer needs, so that it reflects no light at its design wavelength. You need it to choose the coating material.
- **Call:**

  ```c
  int32_t rm_thinfilm_ideal_ar_index(double ambient, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `substrate` | `double` | none | Refractive index of the substrate. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): ideal single-layer index sqrt(ambient substrate)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_ideal_ar_index_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_ideal_ar_index(1.0, 1.5, &out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
1.224744871
```

- **Method:** It takes the square root of the product of the ambient index and the substrate index.

### `quarter_wave_ar_reflectance`

- **In plain words:** Tells you how much light a quarter-wave anti-reflection layer still reflects at its design wavelength. You need it to check a single-layer coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_quarter_wave_ar_reflectance(double ambient, double film, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `film` | `double` | none | Real refractive index of the film. | Finite, above 0. |
  | `substrate` | `double` | none | Refractive index of the substrate. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double *`): reflectance of a quarter-wave film
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): The result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_quarter_wave_ar_reflectance_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out;
if (rm_thinfilm_quarter_wave_ar_reflectance(1.0, 1.38, 1.5,
        &out, NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g\n", out);
```

```text
0.01411045864
```

- **Method:** It uses R = ((n0 ns - n1^2) / (n0 ns + n1^2))^2, with the ambient index n0, the film index n1 and the substrate index ns.

### `v_coat_thicknesses`

- **In plain words:** Tells you the two layer thicknesses of a V-coat. A V-coat has two layers and reflects no light at one wavelength. You need it to design a narrow-band anti-reflection coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_v_coat_thicknesses(double ambient, double outer, double inner, double substrate, double wavelength, double out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | Real refractive index of the medium in front of the coating. | Finite, above 0. |
  | `outer` | `double` | none | Refractive index of the outer layer. | Finite, above 0. |
  | `inner` | `double` | none | Refractive index of the inner layer. | Finite, above 0. |
  | `substrate` | `double` | none | Refractive index of the substrate. | Finite, above 0. |
  | `wavelength` | `double` | caller length unit, the same as the thickness | Vacuum wavelength of the light. | Finite, above 0. |
  | `detail` | `rm_thinfilm_error_detail *` | none | Place for the error details. | May be NULL. The caller owns it. |

- **Result:** The return value is a status code (`int32_t`, 0 means success). On success the function writes `out` (`double[2]`): [outer, inner] thickness (wavelength unit)
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` (1): An input is outside the limits in the table above. Use values inside the limits of the table. `code >> 8` is the position of the wrong argument plus one.
  - `RM_THINFILM_NO_VALUE` (2): No pair of thicknesses gives zero reflection for these indices, or a result is not a finite number. Change the inputs so that a result exists.
  - `RM_THINFILM_NULL_POINTER` (3): A required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Single precision:** `rm_thinfilm_v_coat_thicknesses_f32` takes `float` where this function takes `double`, and the `_f32` types of the structs. It gives the same result in `float`.
- **Example:**

```c
double out[2];
if (rm_thinfilm_v_coat_thicknesses(1.0, 1.2, 1.3,
        1.5, 550.0, out,
        NULL) != RM_THINFILM_OK) {
    return 1;
}
(void)printf("%.10g %.10g\n", out[0], out[1]);
```

```text
83.49391804 43.48021155
```

- **Method:** It solves for the phase of each layer so that the reflection is zero, then turns each phase into a thickness.

## Errors

`RM_THINFILM_OK` (0) means success. A failure is `kind + 256 * (position + 1)`, where `position` is the zero-based position of the C argument that is wrong. If no argument is named, the code is the kind alone. `code >> 8` gives the position plus one, or zero when no argument is named. The output pointer and the length arguments count as positions.

| Constant | Kind | Name returned by `rm_thinfilm_error_kind_name` | Meaning |
|---|---|---|---|
| `RM_THINFILM_OK` | 0 | `ok` | Success. |
| `RM_THINFILM_INVALID_INPUT` | 1 | `invalid_input` | An input is outside its limits. |
| `RM_THINFILM_NO_VALUE` | 2 | `no_value` | The inputs are valid but no result exists. An example is a critical angle from a lower index to a higher index. |
| `RM_THINFILM_NULL_POINTER` | 3 | `null_pointer` | A required pointer is NULL. |
| `RM_THINFILM_PANIC` | 4 | `panic` | The library caught an internal panic (only with `std`). |
| `RM_THINFILM_UNKNOWN_ERROR` | 5 | `unknown_error` | Another error. |

- `rm_thinfilm_error_kind(code)` gives the low byte of the code, the kind.
- `rm_thinfilm_error_kind_name(code)` decodes the full code and returns a name. It returns `unknown` for a kind that it does not know.
- `rm_thinfilm_version()` returns the version of the package.
- These three functions have no `detail` argument. They return static, nul-terminated strings. Do not free or change them.

Every other function takes `rm_thinfilm_error_detail *detail` as its last argument. You own it. It may be NULL. Both precisions use the same struct. It is 208 bytes long and has these fields:

| Field | C type | Offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | Encoded return code. |
| `set` | `uint32_t` | 4 | Bits that mark the numeric fields that are present. |
| `expected` | `uint64_t` | 8 | Expected integer. |
| `found` | `uint64_t` | 16 | Found integer. |
| `index` | `uint64_t` | 24 | Item index. |
| `expected_value` | `double` | 32 | Expected floating-point value. |
| `found_value` | `double` | 40 | Found floating-point value. |
| `field` | `char[32]` | 48 | Name of the argument in the Rust function, nul-terminated UTF-8. |
| `reason` | `char[128]` | 80 | Reason, nul-terminated UTF-8. |

- The `set` bits are `RM_THINFILM_DETAIL_EXPECTED` (1), `RM_THINFILM_DETAIL_FOUND` (2), `RM_THINFILM_DETAIL_INDEX` (4), `RM_THINFILM_DETAIL_EXPECTED_VALUE` (8) and `RM_THINFILM_DETAIL_FOUND_VALUE` (16). A missing field is zero.
- Errors of the Rust functions hold no numbers, so their `set` is 0. A layer error names `layers`, not one part or one index.
- If `layers_len` is more than 64, `expected` is 64, `found` is the length that you gave, and both bits are set.
- `reason` holds the error text. For errors at the boundary it is `the pointer is null`, `the code is not 0 or 1` or `the library had an internal error`. The layer limit gives `must be at most 64`.
- The text is copied into the struct. You do not free it. Every field is zero after a successful call.

Rules for pointers and threads:

- A failed call leaves the numeric outputs unchanged.
- Every required input and output pointer must be non-NULL, also for a list of length zero.
- A non-NULL pointer must be aligned and valid for its size. Inputs must be initialized and outputs must be writable. The library cannot check this. A wrong pointer is not an error code. It is a fault in your program.
- An input may be the same memory as an output, because the library reads all inputs before it writes the output.
- `detail` must not overlap any other argument. Use one struct for each call in progress.
- With `std`, a Rust panic in the core is caught and returned as `panic`. Without `std` it is not caught.
- The library has no global state and allocates no memory. Calls may run on any thread, if no thread changes the memory that a call reads or writes. You own all buffers.

## Number types

- `double` is the type of the `double` functions. `float` is the type of the `_f32` functions.
- `int32_t` is the type of the status code and of the polarization.
- `size_t` is the type of `layers_len`, `len`, and the layer number of `stack_layer_absorptance`, `stack_flux_at` and `stack_absorption_density`.
- `uint32_t` is the type of `pairs` in `bragg_reflectance`.
- `rm_thinfilm_complex` and `rm_thinfilm_layer` (and their `_f32` forms) are structs of `double` or `float` fields. See the Functions section.
- Fixed arrays such as `double out[3]` are pointers to 3 values in a row.
- The `float` results have the bits of the Rust `f32` result. The `double` results have the bits of the Rust `f64` result.

## Accuracy

The tests compare the results with the mpmath library at 60 digits. They also check rules of physics, for example that R + T is 1 for layers that do not absorb. A result passes when its error is not more than 256 times the machine epsilon, scaled to the size of the result. The machine epsilon is 2^-52 for `double` and 2^-23 for `float`.

The largest error measured for the 30 functions of the Rust crate is 46.499 (in these units) for `double` and 28.494 for `float`, both for `film_transmittance`. The [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) lists the largest error of each function. The C library gives the same bits as the Rust library for every successful call. The tests replay all test values through the C boundary and compare the bits.

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

- **Unreleased:** nothing yet.
- **0.1.1 (2026-12-09):** The C library, static and shared, with a header. It has every function in `double` and `float`. It is in this repository and in no package registry. Build it from a checkout.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The C library did not exist yet.

## Help

If something is wrong or unclear, open an issue on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who change the C library.

- `capi/` is a thin layer over the Rust crate. It has no formula of its own. No Rust types cross the C boundary.
- The header is made from the declarations of the boundary. Do not edit it by hand. Make it and check it with `python3 -I tools/gen_capi.py` and `python3 -I tools/gen_capi.py --check`.
- The gate checks that the header is current and compiles it as C and as C++ when the compilers are installed.
- The gate builds the example `capi/examples/example.c` against the static and the shared library, and compares its output with the block above.
- The test `capi/tests/page_examples.rs` extracts each `c` block of this page that is followed by a `text` block, builds it, runs it and compares the output.
- The boundary checks run in this order: required pointers that are NULL, conversions at the boundary, then the call of the core. The core checks its inputs in the order of its signature.
- The build without `std` has a panic handler that spins. A panic is only caught with `std`.
