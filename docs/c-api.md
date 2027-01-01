# ricemath-thinfilm, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This page is for the C library. The header `ricemath_thinfilm.h` also works in C++ (it has `extern "C"` guards). The library has every function in double precision (`double`, `rm_thinfilm_<function>`) and in single precision (`float`, `rm_thinfilm_<function>_f32`).

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout.

- **Needs:** Rust 1.85 or newer (the `cargo` tool) and a C99 compiler (`cc`).
- **Platforms:** Linux. The build gives a static library and a shared library. For a microcontroller, see [Technical notes](#technical-notes).
- **Import line:** `#include "ricemath_thinfilm.h"` (the header is in `capi/include/`).

Build from the repository root (the default `std` feature supports panic capture):

```sh
cargo build --release -p ricemath-thinfilm-capi
```

This produces `target/release/libricemath_thinfilm_capi.a` and, on Linux,
`target/release/libricemath_thinfilm_capi.so`. Include `ricemath_thinfilm.h` in
`prog.c`. Link the static library on Linux with:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_thinfilm_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself, not its build folder: on Linux it has the SONAME `libricemath_thinfilm_capi.so`, and on macOS its install name is `@rpath/libricemath_thinfilm_capi.dylib`. A program finds it through the library path or an rpath set at link time, or in a standard folder where it is installed.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-thinfilm/releases).
Each archive contains the C99 header in `include/` and the libraries in `lib/`.
The optional header `ricemath_thinfilm_uncertain.h` is in `include/` too.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

The archive name is `ricemath-thinfilm-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-thinfilm-capi-<version>-<target>.zip`.

| Target | Libraries |
|---|---|
| `x86_64-unknown-linux-gnu` | Shared `.so` and static `.a` |
| `aarch64-unknown-linux-gnu` | Shared `.so` and static `.a` |
| `x86_64-apple-darwin` | Shared `.dylib` and static `.a` |
| `aarch64-apple-darwin` | Shared `.dylib` and static `.a` |
| `x86_64-pc-windows-msvc` | Shared `.dll`, import `.dll.lib`, and static `.lib` when produced |
| `aarch64-pc-windows-msvc` | Shared `.dll`, import `.dll.lib`, and static `.lib` when produced |

The normal archive is the baseline build. It runs on every processor of its target, and it is the recommended download.
The level archives are for Linux and Windows on x86-64 only.
Their name is `ricemath-thinfilm-capi-<version>-<target>-<level>.tar.gz` (`.zip` on Windows).

| Archive | Level | Use |
|---|---|---|
| Normal (recommended) | baseline | Every processor of the target. Name without a level. |
| `x86-64-v3` | AVX2 class | Processors with avx, avx2, bmi1, bmi2, f16c, fma, lzcnt and movbe. |
| `x86-64-v4` | AVX-512 class | v3 and avx512f, avx512bw, avx512cd, avx512dq and avx512vl. |

The level builds do not use fused multiply-add, so the results are bit-equal to the baseline results.
To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help` and read the list of supported levels.
A program stops on a processor below the level of its archive. Use the normal archive if you are not sure.
A release text can say `built and not run` for a level: the build machine had no such processor, so that archive was not tested.

Download all ten archives and `SHA256SUMS.txt` from the same release.
Put them in one directory.
Run this command in that directory before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
For one archive, check only its line in `SHA256SUMS.txt`.
Use a SHA-256 tool on Windows if `sha256sum` is not available.
Extract the archive for your target.
Use the header and libraries from the same version.
The Linux archives need glibc from Ubuntu 24.04 or a compatible system.

Tag pushes with `v<version>` or `c-v<version>` attach the archives to a release.
The tag version must match the C library and root package versions.
A manual workflow run builds artifacts only.
It does not create or update a release.

## Quick start

This program gets a result. It finds the Brewster angle, the angle where P light does not reflect, for a boundary from air (index 1.0) to glass (index 1.5).

```c
#include <stdint.h>
#include <stdio.h>
#include "ricemath_thinfilm.h"

int main(void) {
    double angle;
    int32_t code = rm_thinfilm_brewster_angle(1.0, 1.5, &angle, NULL);
    if (code != RM_THINFILM_OK) {
        printf("error: %s\n", rm_thinfilm_error_kind_name(code));
        return 1;
    }
    printf("Brewster angle: %.17g rad\n", angle);
    return 0;
}
```

```text
Brewster angle: 0.98279372324732905 rad
```

This program shows an error. Light cannot reach a critical angle when it goes from a lower index to a higher index. The call returns `RM_THINFILM_NO_VALUE`, and `detail` tells why.

```c
#include <stdint.h>
#include <stdio.h>
#include "ricemath_thinfilm.h"

int main(void) {
    double angle;
    rm_thinfilm_error_detail detail;
    int32_t code = rm_thinfilm_critical_angle(1.0, 1.5, &angle, &detail);
    if (code != RM_THINFILM_OK) {
        printf("%s (kind %d, argument %d): %s\n", rm_thinfilm_error_kind_name(code),
               (int)rm_thinfilm_error_kind(code), (int)(code >> 8), detail.reason);
        return 1;
    }
    printf("Critical angle: %.17g rad\n", angle);
    return 0;
}
```

```text
no_value (kind 2, argument 0): no total internal reflection
```

The complete program [capi/examples/example.c](https://github.com/ricemath/ricemath-thinfilm/blob/main/capi/examples/example.c) shows more calls. All lengths in it are nanometres.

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

## Words to know

- **Refractive index:** a number that tells how much a material slows light. Air is about 1. Glass is about 1.5.
- **Complex index (n + i k):** the refractive index for a material that absorbs light. The part n slows the light. The part k says how much the material absorbs.
- **Wavelength:** the distance between two peaks of a light wave. It sets the colour. Visible light is about 400 to 700 nanometres.
- **Angle of incidence:** the angle between the light ray and the normal. The normal is the line at a right angle to the surface. This library uses radians.
- **Radian:** a unit of angle. 180 degrees is pi radians (about 3.14159).
- **Polarization (S and P):** the way the light wave swings. S light swings across the plane of the ray and the normal. P light swings in that plane.
- **Reflectance:** the share of the light power that bounces back. It is a number from 0 to 1.
- **Transmittance:** the share of the light power that goes through. It is a number from 0 to 1.
- **Absorptance:** the share of the light power that the material takes in. It is a number from 0 to 1.
- **Amplitude coefficient:** the size and phase of a light wave, as a complex number. Its square size is the power share.
- **Phase:** the position in the wave cycle. It decides if two waves add up or cancel out.
- **Substrate:** the thick material that holds the coating, for example a glass plate.
- **Ambient:** the medium in front of the coating, often air.
- **Fresnel coefficients:** the formulas for the reflection and the transmission at one flat boundary.
- **Airy formula:** the formula that adds all the bounces of light inside one layer.
- **Coherent and incoherent:** coherent light waves keep their phase, so they make fringes. For incoherent light, in a thick layer, you add the power and not the waves.
- **Total internal reflection:** all the light stays inside a dense material at a steep angle.
- **Brewster angle:** the angle where P light does not reflect.
- **Quarter-wave layer:** a layer that is one quarter of a wavelength thick. A stack of them is a Bragg mirror.
- **Ellipsometry:** a measurement of a film from the change in polarization of reflected light. It gives the angles psi and delta.
- **CIE colour values (XYZ, CIELAB):** standard numbers for colour, from the International Commission on Illumination.

## Functions

The library has 58 functions. The tables list them by group. Names omit `rm_thinfilm_` and the optional `_f32` suffix. Each name links to its section. The table shows the double-precision inputs in C order; add the output pointer and then `rm_thinfilm_error_detail *detail`. For single precision, replace `double` with `float` and the complex and layer types with their `_f32` types. The specifications in [spec/](https://github.com/ricemath/ricemath-thinfilm/blob/main/spec/) define the input domains and the mathematical results.

#### `interface`

| Function | Input arguments | Output and result |
|---|---|---|
| [`normal_index`](#normal_index) | `const rm_thinfilm_complex *index, double tangential_index` | `rm_thinfilm_complex *out`: forward normal index q |
| [`fresnel_reflection`](#fresnel_reflection) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `rm_thinfilm_complex *out`: amplitude r |
| [`fresnel_transmission`](#fresnel_transmission) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `rm_thinfilm_complex *out`: amplitude t |
| [`interface_reflectance`](#interface_reflectance) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `double *out`: power R |
| [`interface_transmittance`](#interface_transmittance) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `double *out`: power T |
| [`rough_reflection`](#rough_reflection) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: rough amplitude r |
| [`debye_waller_reflection`](#debye_waller_reflection) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: Debye-Waller amplitude r |
| [`rough_transmission`](#rough_transmission) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: rough amplitude t |
| [`rough_interface_reflectance`](#rough_interface_reflectance) | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `double *out`: rough power R |

#### `film`

| Function | Input arguments | Output and result |
|---|---|---|
| [`film_reflection`](#film_reflection) | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude r |
| [`film_transmission`](#film_transmission) | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude t |
| [`film_reflectance`](#film_reflectance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power R |
| [`film_transmittance`](#film_transmittance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power T |
| [`film_phase_thickness`](#film_phase_thickness) | `double ambient, const rm_thinfilm_layer *film, double wavelength, double angle` | `rm_thinfilm_complex *out`: complex phase thickness |
| [`film_extremum_wavelength`](#film_extremum_wavelength) | `double ambient, double film_index, double thickness, double angle, double order` | `double *out`: extremum wavelength (film length unit) |
| [`film_thickness_from_fringes`](#film_thickness_from_fringes) | `double ambient, double film_index, double angle, double wavelength_1, double wavelength_2` | `double *out`: thickness (wavelength unit) |

#### `stack`

| Function | Input arguments | Output and result |
|---|---|---|
| [`stack_reflection`](#stack_reflection) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude r |
| [`stack_transmission`](#stack_transmission) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude t |
| [`stack_reflectance`](#stack_reflectance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power R |
| [`stack_transmittance`](#stack_transmittance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power T |
| [`stack_absorptance`](#stack_absorptance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: total A = 1 - R - T |
| [`stack_layer_absorptance`](#stack_layer_absorptance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer` | `double *out`: absorptance of one layer |
| [`stack_layer_absorptances`](#stack_layer_absorptances) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: `layers_len` values, absorptance of each layer |
| [`stack_flux_at`](#stack_flux_at) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth` | `double *out`: net power flux at a depth in a layer |
| [`stack_absorption_density`](#stack_absorption_density) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth` | `double *out`: absorbed power per length at a depth in a layer |

#### `incoherent`

| Function | Input arguments | Output and result |
|---|---|---|
| [`internal_transmittance`](#internal_transmittance) | `const rm_thinfilm_layer *layer, double tangential_index, double wavelength` | `double *out`: single-pass intensity attenuation |
| [`cascade_reflectance`](#cascade_reflectance) | `double front_reflectance, double front_transmittance, double front_reflectance_back, double front_transmittance_back, double back_reflectance, double internal` | `double *out`: incoherent power R |
| [`cascade_transmittance`](#cascade_transmittance) | `double front_transmittance, double front_reflectance_back, double back_reflectance, double back_transmittance, double internal` | `double *out`: incoherent power T |
| [`slab_reflectance`](#slab_reflectance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle` | `double *out`: incoherent power R |
| [`slab_transmittance`](#slab_transmittance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle` | `double *out`: incoherent power T |
| [`incoherent_stack_reflectance`](#incoherent_stack_reflectance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent power R |
| [`incoherent_stack_transmittance`](#incoherent_stack_transmittance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent power T |
| [`incoherent_stack_absorptance`](#incoherent_stack_absorptance) | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent absorptance 1 - R - T |

#### `ellipsometry`

| Function | Input arguments | Output and result |
|---|---|---|
| [`ellipsometric_angles`](#ellipsometric_angles) | `const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s` | `double out[2]`: [psi, delta] (rad) |
| [`pseudo_dielectric`](#pseudo_dielectric) | `const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double ambient, double angle` | `rm_thinfilm_complex *out`: pseudo dielectric function |
| [`stack_ellipsometric_angles`](#stack_ellipsometric_angles) | `double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double out[2]`: [psi, delta] (rad) of a stack |
| [`rho_from_angles`](#rho_from_angles) | `double psi, double delta` | `rm_thinfilm_complex *out`: ratio rho = tan(psi) exp(i delta) |
| [`ellipsometric_nsc`](#ellipsometric_nsc) | `double psi, double delta` | `double out[3]`: [N, S, C] = [cos 2psi, sin 2psi cos delta, sin 2psi sin delta] |
| [`pseudo_dielectric_from_angles`](#pseudo_dielectric_from_angles) | `double psi, double delta, double ambient, double angle` | `rm_thinfilm_complex *out`: pseudo dielectric function from psi and delta |

#### `angles`

| Function | Input arguments | Output and result |
|---|---|---|
| [`brewster_angle`](#brewster_angle) | `double incident, double transmitted` | `double *out`: Brewster angle (rad) |
| [`critical_angle`](#critical_angle) | `double incident, double transmitted` | `double *out`: critical angle (rad) |
| [`refraction_angle`](#refraction_angle) | `double incident, double transmitted, double angle` | `double *out`: refraction angle (rad) |
| [`tir_phase_shifts`](#tir_phase_shifts) | `double incident, double transmitted, double angle` | `double out[2]`: [s, p] phase shifts (rad) |
| [`tir_phase_difference`](#tir_phase_difference) | `double incident, double transmitted, double angle` | `double *out`: p minus s phase shift (rad) |
| [`penetration_depth`](#penetration_depth) | `double incident, double transmitted, double angle, double wavelength` | `double *out`: evanescent depth (wavelength unit) |

#### `color`

| Function | Input arguments | Output and result |
|---|---|---|
| [`tristimulus`](#tristimulus) | `const double *spectrum, const double *x_weights, const double *y_weights, const double *z_weights, size_t len` | `double out[3]`: [X, Y, Z], perfect reflector Y = 100 |
| [`chromaticity`](#chromaticity) | `const double xyz[3]` | `double out[2]`: [x, y] |
| [`cielab`](#cielab) | `const double xyz[3], const double white[3]` | `double out[3]`: [L*, a*, b*] |
| [`xyz_from_cielab`](#xyz_from_cielab) | `const double lab[3], const double white[3]` | `double out[3]`: [X, Y, Z] |
| [`cielch`](#cielch) | `const double lab[3]` | `double out[3]`: [L*, C*, h] |
| [`delta_e76`](#delta_e76) | `const double lab1[3], const double lab2[3]` | `double *out`: CIE 1976 colour difference |
| [`delta_e2000`](#delta_e2000) | `const double lab1[3], const double lab2[3]` | `double *out`: CIEDE2000 colour difference |

#### `quarterwave`

| Function | Input arguments | Output and result |
|---|---|---|
| [`quarter_wave_thickness`](#quarter_wave_thickness) | `double index, double wavelength, double tangential_index` | `double *out`: thickness (wavelength unit) |
| [`bragg_reflectance`](#bragg_reflectance) | `double high, double low, uint32_t pairs, double ambient, double substrate` | `double *out`: design-wavelength power R |
| [`bragg_bandwidth`](#bragg_bandwidth) | `double high, double low` | `double *out`: fractional band width in lambda0/lambda |
| [`ideal_ar_index`](#ideal_ar_index) | `double ambient, double substrate` | `double *out`: ideal single-layer index sqrt(ambient substrate) |
| [`quarter_wave_ar_reflectance`](#quarter_wave_ar_reflectance) | `double ambient, double film, double substrate` | `double *out`: reflectance of a quarter-wave film |
| [`v_coat_thicknesses`](#v_coat_thicknesses) | `double ambient, double outer, double inner, double substrate, double wavelength` | `double out[2]`: [outer, inner] thickness (wavelength unit) |
### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:**

  ```c
  int32_t rm_thinfilm_normal_index(const rm_thinfilm_complex *index, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_normal_index_f32(const rm_thinfilm_complex_f32 *index, float tangential_index, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is forward normal index q. A complex number: the index of the wave along the normal.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The result is not finite. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex index = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_normal_index(&index, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  1.52 0
  ```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:**

  ```c
  int32_t rm_thinfilm_fresnel_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_fresnel_reflection_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light comes from | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light enters | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude r. A complex number: the Fresnel amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_fresnel_reflection(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.20634920634920637 0
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:**

  ```c
  int32_t rm_thinfilm_fresnel_transmission(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_fresnel_transmission_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light comes from | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light enters | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude t. A complex number: the Fresnel amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_fresnel_transmission(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.79365079365079361 0
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:**

  ```c
  int32_t rm_thinfilm_interface_reflectance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_interface_reflectance_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light comes from | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light enters | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power R. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_interface_reflectance(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.042579994960947345
  ```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:**

  ```c
  int32_t rm_thinfilm_interface_transmittance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_interface_transmittance_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light comes from | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the medium that the light enters | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power T. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_interface_transmittance(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.95742000503905256
  ```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `rough_reflection`

- **In plain words:** Tells you the reflected wave at a rough boundary. You need it to see how surface roughness lowers the reflection.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_rough_reflection_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float wavelength, float roughness, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | real refractive index of the first medium | Finite and above 0. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | real refractive index of the second medium | Finite and above 0. Not NULL. |
  | `tangential_index` | `double` | none | tangential index n0 sin(theta0) | Finite. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `roughness` | `double` | caller length unit | root-mean-square roughness of the boundary | Finite and 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is rough amplitude r.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_rough_reflection(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, 550.0, 2.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.20602199664477563 0
  ```

- **Method:** It multiplies the Fresnel reflection r by exp(-2 k1 k2 sigma^2), with k = 2 pi q / wavelength and sigma the roughness.

### `debye_waller_reflection`

- **In plain words:** Tells you the reflected wave at a rough boundary, with the Debye-Waller factor. You need it for short roughness that scatters little light.
- **Call:**

  ```c
  int32_t rm_thinfilm_debye_waller_reflection(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_debye_waller_reflection_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float wavelength, float roughness, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | real refractive index of the first medium | Finite and above 0. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | real refractive index of the second medium | Finite and above 0. Not NULL. |
  | `tangential_index` | `double` | none | tangential index n0 sin(theta0) | Finite. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `roughness` | `double` | caller length unit | root-mean-square roughness of the boundary | Finite and 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is Debye-Waller amplitude r.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_debye_waller_reflection(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, 550.0, 2.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.20613387837572825 0
  ```

- **Method:** It multiplies the Fresnel reflection r by exp(-2 k1^2 sigma^2).

### `rough_transmission`

- **In plain words:** Tells you the transmitted wave at a rough boundary. You need it to see how surface roughness changes the light that goes through.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_transmission(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_rough_transmission_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float wavelength, float roughness, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | real refractive index of the first medium | Finite and above 0. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | real refractive index of the second medium | Finite and above 0. Not NULL. |
  | `tangential_index` | `double` | none | tangential index n0 sin(theta0) | Finite. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `roughness` | `double` | caller length unit | root-mean-square roughness of the boundary | Finite and 0 or more. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is rough amplitude t.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_rough_transmission(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, 550.0, 2.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.79370681013165079 0
  ```

- **Method:** It multiplies the Fresnel transmission t by exp((k1 - k2)^2 sigma^2 / 2).

### `rough_interface_reflectance`

- **In plain words:** Tells you how much light a rough boundary reflects. You need it to compare a rough surface with a smooth one.
- **Call:**

  ```c
  int32_t rm_thinfilm_rough_interface_reflectance(int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_rough_interface_reflectance_f32(int32_t polarization, const rm_thinfilm_complex_f32 *incident, const rm_thinfilm_complex_f32 *transmitted, float tangential_index, float wavelength, float roughness, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `incident` | `const rm_thinfilm_complex *` | none | real refractive index of the first medium | Finite and above 0. Not NULL. |
  | `transmitted` | `const rm_thinfilm_complex *` | none | real refractive index of the second medium | Finite and above 0. Not NULL. |
  | `tangential_index` | `double` | none | tangential index n0 sin(theta0) | Finite. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `roughness` | `double` | caller length unit | root-mean-square roughness of the boundary | Finite and 0 or more. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is rough power R.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex incident = {1.0, 0.0};
  rm_thinfilm_complex transmitted = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_rough_interface_reflectance(RM_THINFILM_POLARIZATION_S, &incident, &transmitted, 0.0, 550.0, 2.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.042445063101499945
  ```

- **Method:** It takes the squared size of the rough amplitude reflection.

### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_reflection(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_reflection_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *film, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `film` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | n finite and above 0, k finite and 0 or more, thickness finite and 0 or more. Not NULL. |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude r. A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_film_reflection(RM_THINFILM_POLARIZATION_S, 1.0, &film, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.14005124811916306 -0.010422688138596195
  ```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_transmission(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_transmission_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *film, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `film` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | n finite and above 0, k finite and 0 or more, thickness finite and 0 or more. Not NULL. |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude t. A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_film_transmission(RM_THINFILM_POLARIZATION_S, 1.0, &film, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.077445395832266908 0.76838525735109175
  ```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_reflectance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *film, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `film` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | n finite and above 0, k finite and 0 or more, thickness finite and 0 or more. Not NULL. |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power R. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_film_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, &film, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.019722984527769809
  ```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_transmittance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *film, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `film` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | n finite and above 0, k finite and 0 or more, thickness finite and 0 or more. Not NULL. |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power T. A number from 0 to 1: the share of the light power that goes through.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_film_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, &film, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.98027701547223034
  ```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `film_phase_thickness`

- **In plain words:** Tells you the phase that the light gains when it crosses one film. You need it to find the thickness where the light adds up or cancels out.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_phase_thickness(double ambient, const rm_thinfilm_layer *film, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_phase_thickness_f32(float ambient, const rm_thinfilm_layer_f32 *film, float wavelength, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `film` | `const rm_thinfilm_layer *` | thickness in caller length unit | real refractive index of the film | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is complex phase thickness.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_film_phase_thickness(1.0, &film, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  1.4723997213268425 0
  ```

- **Method:** It computes 2 pi N d cos(theta) / wavelength for the film.

### `film_extremum_wavelength`

- **In plain words:** Tells you the wavelength where a film reflects the most or the least. You need it to place the peaks and valleys of a thin-film spectrum.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_extremum_wavelength(double ambient, double film_index, double thickness, double angle, double order, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_extremum_wavelength_f32(float ambient, float film_index, float thickness, float angle, float order, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `film_index` | `double` | none | real refractive index of the film | Finite and above 0. |
  | `thickness` | `double` | caller length unit | film thickness | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `order` | `double` | none | interference order | Finite. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is extremum wavelength (film length unit).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_film_extremum_wavelength(1.0, 2.0, 275.0, 0.0, 4.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  550
  ```

- **Method:** It solves the interference condition for the given order.

### `film_thickness_from_fringes`

- **In plain words:** Tells you the thickness of a film from two neighbouring fringe wavelengths. You need it to measure a film from its spectrum.
- **Call:**

  ```c
  int32_t rm_thinfilm_film_thickness_from_fringes(double ambient, double film_index, double angle, double wavelength_1, double wavelength_2, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_film_thickness_from_fringes_f32(float ambient, float film_index, float angle, float wavelength_1, float wavelength_2, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `film_index` | `double` | none | real refractive index of the film | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `wavelength_1` | `double` | caller length unit | first fringe wavelength | Finite and above 0. |
  | `wavelength_2` | `double` | caller length unit | second fringe wavelength | Finite, above 0 and not equal to `wavelength_1`. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is thickness (wavelength unit).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. The two wavelengths are equal. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_film_thickness_from_fringes(1.0, 2.0, 0.0, 400.0, 600.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  300
  ```

- **Method:** It uses the spacing of two adjacent interference extrema.

### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_reflection(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_reflection_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude r. A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_stack_reflection(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.17442251386288651 -0.13643000462504548
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_transmission(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_transmission_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is amplitude t. A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_stack_transmission(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.7308835236769371 0.21068535094091717
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_reflectance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power R. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.04903635950423877
  ```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_transmittance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is power T. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.95096364049576165
  ```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_absorptance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | complex refractive index (n + i k) of the material under the layers | n is finite and above 0. k is finite and 0 or more. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is total A = 1 - R - T. A number from 0 to 1: one minus the reflectance minus the transmittance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -4.4408920985006262e-16
  ```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `stack_layer_absorptance`

- **In plain words:** Tells you how much light one chosen layer of a stack absorbs. You need it to find where the light energy goes.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_layer_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_layer_absorptance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, size_t layer, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | real refractive index of the substrate | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `layer` | `size_t` | count (zero-based) | zero-based number of one layer | Less than `layers_len`. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is absorptance of one layer.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. `layer` is not less than `layers_len`. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_layer_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, 0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It takes the net power flux at the two faces of the layer and subtracts them.

### `stack_layer_absorptances`

- **In plain words:** Tells you how much light each layer of a stack absorbs. You need it to find where the light energy goes, in one call.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_layer_absorptances(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_layer_absorptances_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | real refractive index of the substrate | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is `layers_len` values, absorptance of each layer.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out[2];
  int32_t code = rm_thinfilm_stack_layer_absorptances(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out[0], out[1]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0 -1.1102230246251565e-16
  ```

- **Method:** It repeats the one-layer absorptance for each layer.

### `stack_flux_at`

- **In plain words:** Tells you the net light power flow at a depth inside one layer of a stack. You need it to follow the light through the coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_flux_at(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_flux_at_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, size_t layer, float depth, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | real refractive index of the substrate | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `layer` | `size_t` | count (zero-based) | zero-based number of one layer | Less than `layers_len`. |
  | `depth` | `double` | caller length unit | depth inside the layer, from its top | From 0 to the layer thickness. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is net power flux at a depth in a layer.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. `layer` is not less than `layers_len`. `depth` is outside 0 to the layer thickness (it counts from the top of the layer). A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_flux_at(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, 0, 50.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.9509636404957611
  ```

- **Method:** It sums the forward and backward waves at the depth and takes the net flow.

### `stack_absorption_density`

- **In plain words:** Tells you how much power the material absorbs per unit length at a depth inside one layer. You need it to find hot spots in a coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_absorption_density(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_absorption_density_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, size_t layer, float depth, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | real refractive index of the substrate | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `layer` | `size_t` | count (zero-based) | zero-based number of one layer | Less than `layers_len`. |
  | `depth` | `double` | caller length unit | depth inside the layer, from its top | From 0 to the layer thickness. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is absorbed power per length at a depth in a layer.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. `layer` is not less than `layers_len`. `depth` is outside 0 to the layer thickness (it counts from the top of the layer). A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_absorption_density(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, &substrate, 550.0, 0.5, 0, 50.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It uses the field at the depth and the absorption of the layer.

### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:**

  ```c
  int32_t rm_thinfilm_internal_transmittance(const rm_thinfilm_layer *layer, double tangential_index, double wavelength, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_internal_transmittance_f32(const rm_thinfilm_layer_f32 *layer, float tangential_index, float wavelength, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layer` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | Less than `layers_len`. Not NULL. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is single-pass intensity attenuation. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layer = {{1.38, 0.0}, 99.6};
  double out;
  int32_t code = rm_thinfilm_internal_transmittance(&layer, 0.0, 550.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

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

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_cascade_reflectance_f32(float front_reflectance, float front_transmittance, float front_reflectance_back, float front_transmittance_back, float back_reflectance, float internal, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_reflectance` | `double` | none | reflectance of the front surface from outside | A finite number from 0 to 1. |
  | `front_transmittance` | `double` | none | transmittance of the front surface from outside | A finite number from 0 to 1. |
  | `front_reflectance_back` | `double` | none | reflectance of the front surface from inside | A finite number from 0 to 1. |
  | `front_transmittance_back` | `double` | none | transmittance of the front surface from inside | A finite number from 0 to 1. |
  | `back_reflectance` | `double` | none | reflectance of the back surface from inside | A finite number from 0 to 1. |
  | `internal` | `double` | none | internal transmittance of the layer | A finite number from 0 to 1. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power R. A number: the total reflectance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is not finite or is outside 0 to 1. The result is not finite. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.069898588570787748
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:**

  ```c
  int32_t rm_thinfilm_cascade_transmittance(double front_transmittance, double front_reflectance_back, double back_reflectance, double back_transmittance, double internal, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_cascade_transmittance_f32(float front_transmittance, float front_reflectance_back, float back_reflectance, float back_transmittance, float internal, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_transmittance` | `double` | none | transmittance of the front surface from outside | A finite number from 0 to 1. |
  | `front_reflectance_back` | `double` | none | reflectance of the front surface from inside | A finite number from 0 to 1. |
  | `back_reflectance` | `double` | none | reflectance of the back surface from inside | A finite number from 0 to 1. |
  | `back_transmittance` | `double` | none | transmittance of the back surface from inside | A finite number from 0 to 1. |
  | `internal` | `double` | none | internal transmittance of the layer | A finite number from 0 to 1. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power T. A number: the total transmittance.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is not finite or is outside 0 to 1. The result is not finite. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.83051634918854833
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:**

  ```c
  int32_t rm_thinfilm_slab_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_slab_reflectance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *slab, float exit, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `slab` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | Not NULL. |
  | `exit` | `double` | none | refractive index of the medium behind the plate | A finite number above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power R. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer slab = {{1.38, 0.0}, 99.6};
  double out;
  int32_t code = rm_thinfilm_slab_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, &slab, 1.5, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.038815883490187129
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:**

  ```c
  int32_t rm_thinfilm_slab_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_slab_transmittance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *slab, float exit, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `slab` | `const rm_thinfilm_layer *` | thickness in caller length unit | one layer: complex index, then thickness | Not NULL. |
  | `exit` | `double` | none | refractive index of the medium behind the plate | A finite number above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power T. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer slab = {{1.38, 0.0}, 99.6};
  double out;
  int32_t code = rm_thinfilm_slab_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, &slab, 1.5, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.96118411650981284
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `incoherent_stack_reflectance`

- **In plain words:** Tells you how much light a stack of thick layers reflects, when you add power and not waves. You need it for thick plates, such as window glass.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_reflectance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_incoherent_stack_reflectance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, float exit, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `exit` | `double` | none | real refractive index of the medium after the last layer | Finite and above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power R.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  double out;
  int32_t code = rm_thinfilm_incoherent_stack_reflectance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, 1.5, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.11096762577966154
  ```

- **Method:** It cascades the power of each interface and layer, with no phase.

### `incoherent_stack_transmittance`

- **In plain words:** Tells you how much light a stack of thick layers lets through, when you add power and not waves. You need it for thick plates, such as window glass.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_transmittance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_incoherent_stack_transmittance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, float exit, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `exit` | `double` | none | real refractive index of the medium after the last layer | Finite and above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent power T.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  double out;
  int32_t code = rm_thinfilm_incoherent_stack_transmittance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, 1.5, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.88903237422033821
  ```

- **Method:** It cascades the power of each interface and layer, with no phase.

### `incoherent_stack_absorptance`

- **In plain words:** Tells you how much light a stack of thick layers absorbs, when you add power and not waves. You need it to find the heat that a thick plate takes in.
- **Call:**

  ```c
  int32_t rm_thinfilm_incoherent_stack_absorptance(int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_incoherent_stack_absorptance_f32(int32_t polarization, float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, float exit, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `int32_t` | none | light polarization code | 0 (`RM_THINFILM_POLARIZATION_S`) or 1 (`RM_THINFILM_POLARIZATION_P`). |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `exit` | `double` | none | real refractive index of the medium after the last layer | Finite and above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is incoherent absorptance 1 - R - T.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_INVALID_INPUT`: `polarization` is not 0 or 1. Pass `RM_THINFILM_POLARIZATION_S` or `RM_THINFILM_POLARIZATION_P`.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  double out;
  int32_t code = rm_thinfilm_incoherent_stack_absorptance(RM_THINFILM_POLARIZATION_S, 1.0, layers, 2, 1.5, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  2.2204460492503131e-16
  ```

- **Method:** It computes 1 - R - T from the incoherent R and T.

### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_ellipsometric_angles(const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double out[2], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_ellipsometric_angles_f32(const rm_thinfilm_complex_f32 *r_p, const rm_thinfilm_complex_f32 *r_s, float out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | `const rm_thinfilm_complex *` | none | complex reflection coefficient for P light | Finite parts. It is not 0. Not NULL. |
  | `r_s` | `const rm_thinfilm_complex *` | none | complex reflection coefficient for S light | Finite parts. It is not 0. Not NULL. |

- **Result:** written to `out` (`double[2]`) only when the return code is 0. It is [psi, delta] (rad). Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex r_p = {0.2, 0.1};
  rm_thinfilm_complex r_s = {-0.3, 0.05};
  double out[2];
  int32_t code = rm_thinfilm_ellipsometric_angles(&r_p, &r_s, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out[0], out[1]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.63397111924445526 -2.5127963671743601
  ```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_pseudo_dielectric(const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double ambient, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_pseudo_dielectric_f32(const rm_thinfilm_complex_f32 *r_p, const rm_thinfilm_complex_f32 *r_s, float ambient, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | `const rm_thinfilm_complex *` | none | complex reflection coefficient for P light | Finite parts. Not NULL. |
  | `r_s` | `const rm_thinfilm_complex *` | none | complex reflection coefficient for S light | Finite parts. It is not 0. Not NULL. |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `angle` | `double` | radians | angle of incidence in radians | Above 0 and less than pi/2. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is pseudo dielectric function. A complex number: the pseudo dielectric function.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex r_p = {0.2, 0.1};
  rm_thinfilm_complex r_s = {-0.3, 0.05};
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_pseudo_dielectric(&r_p, &r_s, 1.0, 1.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -6.7612897229558584 11.056689928785872
  ```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `stack_ellipsometric_angles`

- **In plain words:** Tells you the ellipsometer angles psi and delta of a whole stack. You need it to compare a stack model with a measurement.
- **Call:**

  ```c
  int32_t rm_thinfilm_stack_ellipsometric_angles(double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_stack_ellipsometric_angles_f32(float ambient, const rm_thinfilm_layer_f32 *layers, size_t layers_len, const rm_thinfilm_complex_f32 *substrate, float wavelength, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `layers` | `const rm_thinfilm_layer *` | thickness in caller length unit | array of layers, from the ambient side | `layers_len` entries; not NULL. Not NULL. |
  | `layers_len` | `size_t` | count | number of layers in `layers` | At most `RM_THINFILM_MAX_LAYERS` (64). |
  | `substrate` | `const rm_thinfilm_complex *` | none | real refractive index of the substrate | Finite and above 0. Not NULL. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is [psi, delta] (rad) of a stack.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. The P or S reflection is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_layer layers[2] = {{{1.38, 0.0}, 99.6}, {{2.1, 0.0}, 60.0}};
  rm_thinfilm_complex substrate = {1.52, 0.0};
  double out;
  int32_t code = rm_thinfilm_stack_ellipsometric_angles(1.0, layers, 2, &substrate, 550.0, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.77264748373055792
  ```

- **Method:** It finds the P and S stack reflections, then takes their ratio.

### `rho_from_angles`

- **In plain words:** Tells you the complex ratio rho of the two reflections from the ellipsometer angles psi and delta. You need it to go from measured angles back to the reflection ratio.
- **Call:**

  ```c
  int32_t rm_thinfilm_rho_from_angles(double psi, double delta, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_rho_from_angles_f32(float psi, float delta, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | ellipsometer angle psi | Finite. |
  | `delta` | `double` | radians | ellipsometer angle delta | Finite. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is ratio rho = tan(psi) exp(i delta).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_rho_from_angles(0.5, 1.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.29516849496410602 0.45969769413186023
  ```

- **Method:** It computes rho = tan(psi) exp(i delta).

### `ellipsometric_nsc`

- **In plain words:** Tells you the three numbers N, S and C of an ellipsometer measurement from psi and delta. You need them to compare measurements that use this form.
- **Call:**

  ```c
  int32_t rm_thinfilm_ellipsometric_nsc(double psi, double delta, double out[3], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_ellipsometric_nsc_f32(float psi, float delta, float out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | ellipsometer angle psi | Finite. |
  | `delta` | `double` | radians | ellipsometer angle delta | Finite. |

- **Result:** written to `out` (`double[3]`) only when the return code is 0. It is [N, S, C] = [cos 2psi, sin 2psi cos delta, sin 2psi sin delta].
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out[3];
  int32_t code = rm_thinfilm_ellipsometric_nsc(0.5, 1.0, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.54030230586813977 0.45464871341284091 0.70807341827357118
  ```

- **Method:** It computes N = cos 2psi, S = sin 2psi cos delta and C = sin 2psi sin delta.

### `pseudo_dielectric_from_angles`

- **In plain words:** Tells you the pseudo dielectric function of a surface from the ellipsometer angles psi and delta. You need it to read a measurement as one complex number.
- **Call:**

  ```c
  int32_t rm_thinfilm_pseudo_dielectric_from_angles(double psi, double delta, double ambient, double angle, rm_thinfilm_complex *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_pseudo_dielectric_from_angles_f32(float psi, float delta, float ambient, float angle, rm_thinfilm_complex_f32 *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `double` | radians | ellipsometer angle psi | Finite. |
  | `delta` | `double` | radians | ellipsometer angle delta | Finite. |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`rm_thinfilm_complex *`) only when the return code is 0. It is pseudo dielectric function from psi and delta.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  rm_thinfilm_complex out;
  int32_t code = rm_thinfilm_pseudo_dielectric_from_angles(0.5, 1.0, 1.0, 1.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out.re, out.im);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.53808114395090823 -0.62102887443513477
  ```

- **Method:** It forms rho from psi and delta, then applies the two-phase pseudo dielectric formula.

### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:**

  ```c
  int32_t rm_thinfilm_brewster_angle(double incident, double transmitted, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_brewster_angle_f32(float incident, float transmitted, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | A finite number above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | A finite number above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is Brewster angle (rad). The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_brewster_angle(1.0, 1.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.98279372324732905
  ```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:**

  ```c
  int32_t rm_thinfilm_critical_angle(double incident, double transmitted, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_critical_angle_f32(float incident, float transmitted, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | A finite number above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | A finite number above 0. It must be less than `incident`. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is critical angle (rad). The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_critical_angle(1.5, 1.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.72972765622696634
  ```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:**

  ```c
  int32_t rm_thinfilm_refraction_angle(double incident, double transmitted, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_refraction_angle_f32(float incident, float transmitted, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | A finite number above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | A finite number above 0. |
  | `angle` | `double` | radians | angle of the light from the normal (the line at a right angle to the surface) | At least 0 and less than pi/2 (90 degrees). |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is refraction angle (rad). The angle of the bent ray in radians, from the normal.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_refraction_angle(1.0, 1.5, 0.5, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.32532528522279924
  ```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `tir_phase_shifts`

- **In plain words:** Tells you how much the S and P waves shift in phase when light is totally reflected inside a dense material. You need it for prisms and light guides.
- **Call:**

  ```c
  int32_t rm_thinfilm_tir_phase_shifts(double incident, double transmitted, double angle, double out[2], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_tir_phase_shifts_f32(float incident, float transmitted, float angle, float out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | Finite and above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double[2]`) only when the return code is 0. It is [s, p] phase shifts (rad).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. The angle is below the critical angle (no total internal reflection). A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_thinfilm_tir_phase_shifts(1.5, 1.0, 0.8, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out[0], out[1]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.72659486366003334 -1.4152267837217392
  ```

- **Method:** It uses the Fresnel phase formulas for total internal reflection.

### `tir_phase_difference`

- **In plain words:** Tells you the phase gap between P and S light after total internal reflection. You need it for devices that change polarization with a prism.
- **Call:**

  ```c
  int32_t rm_thinfilm_tir_phase_difference(double incident, double transmitted, double angle, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_tir_phase_difference_f32(float incident, float transmitted, float angle, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | Finite and above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is p minus s phase shift (rad).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. The angle is below the critical angle. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_tir_phase_difference(1.5, 1.0, 0.8, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  -0.68863192006170582
  ```

- **Method:** It subtracts the S phase shift from the P phase shift.

### `penetration_depth`

- **In plain words:** Tells you how far the light field reaches into the second material after total internal reflection. You need it for sensors that use the evanescent wave.
- **Call:**

  ```c
  int32_t rm_thinfilm_penetration_depth(double incident, double transmitted, double angle, double wavelength, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_penetration_depth_f32(float incident, float transmitted, float angle, float wavelength, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `double` | none | real refractive index of the first medium | Finite and above 0. |
  | `transmitted` | `double` | none | real refractive index of the second medium | Finite and above 0. |
  | `angle` | `double` | radians | angle of the light from the normal | At least 0 and less than pi/2. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is evanescent depth (wavelength unit).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. The angle is below the critical angle. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_penetration_depth(1.5, 1.0, 0.8, 550.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  220.32372588786862
  ```

- **Method:** It uses the decay length of the evanescent wave.

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:**

  ```c
  int32_t rm_thinfilm_tristimulus(const double *spectrum, const double *x_weights, const double *y_weights, const double *z_weights, size_t len, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_tristimulus_f32(const float *spectrum, const float *x_weights, const float *y_weights, const float *z_weights, size_t len, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `spectrum` | `const double *` | none | reflectance or transmittance at each sample wavelength | A list that is not empty, with finite numbers. Not NULL. |
  | `x_weights` | `const double *` | none | weights for X at the same wavelengths (colour-matching function times light source times step) | A list of the same length, with finite numbers. Not NULL. |
  | `y_weights` | `const double *` | none | the same for Y | Not NULL. |
  | `z_weights` | `const double *` | none | the same for Z | Not NULL. |
  | `len` | `size_t` | count | number of values in each list | 1 or more. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is [X, Y, Z], perfect reflector Y = 100. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double spectrum[3] = {0.2, 0.5, 0.3};
  double x_weights[3] = {10.0, 20.0, 30.0};
  double y_weights[3] = {20.0, 30.0, 50.0};
  double z_weights[3] = {30.0, 40.0, 30.0};
  double out;
  int32_t code = rm_thinfilm_tristimulus(spectrum, x_weights, y_weights, z_weights, 3, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  21
  ```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:**

  ```c
  int32_t rm_thinfilm_chromaticity(const double xyz[3], double out[2], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_chromaticity_f32(const float xyz[3], float out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `const double[3]` | none | the three colour values `[X, Y, Z]` | Finite numbers. Not NULL. |

- **Result:** written to `out` (`double[2]`) only when the return code is 0. It is [x, y]. Two numbers `[x, y]`.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: A value is not finite. X + Y + Z is 0. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double xyz[3] = {40.0, 50.0, 60.0};
  double out[2];
  int32_t code = rm_thinfilm_chromaticity(xyz, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out[0], out[1]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.26666666666666666 0.33333333333333331
  ```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:**

  ```c
  int32_t rm_thinfilm_cielab(const double xyz[3], const double white[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_cielab_f32(const float xyz[3], const float white[3], float out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `const double[3]` | none | the colour values `[X, Y, Z]` of the sample | Finite numbers, 0 or more. Not NULL. |
  | `white` | `const double[3]` | none | the colour values of the white light | Finite numbers above 0. Not NULL. |

- **Result:** written to `out` (`double[3]`) only when the return code is 0. It is [L*, a*, b*]. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double xyz[3] = {40.0, 50.0, 60.0};
  double white[3] = {95.0, 100.0, 109.0};
  double out[3];
  int32_t code = rm_thinfilm_cielab(xyz, white, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  76.069261014155572 -22.094086207734453 -5.1696920757710041
  ```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `xyz_from_cielab`

- **In plain words:** Tells you the colour values X, Y and Z from the CIELAB values and a white point. You need it to go back from Lab to XYZ.
- **Call:**

  ```c
  int32_t rm_thinfilm_xyz_from_cielab(const double lab[3], const double white[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_xyz_from_cielab_f32(const float lab[3], const float white[3], float out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `const double[3]` | none | colour values [L*, a*, b*] | 3 finite values. Not NULL. |
  | `white` | `const double[3]` | none | white point [X, Y, Z] | 3 finite values; Y above 0. Not NULL. |

- **Result:** written to `out` (`double[3]`) only when the return code is 0. It is [X, Y, Z].
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double lab[3] = {50.0, 10.0, -5.0};
  double white[3] = {95.0, 100.0, 109.0};
  double out[3];
  int32_t code = rm_thinfilm_xyz_from_cielab(lab, white, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  19.408555358563287 18.418651851244416 22.840741356887328
  ```

- **Method:** It inverts the CIELAB formulas.

### `cielch`

- **In plain words:** Tells you the lightness, chroma and hue of a colour from its CIELAB values. You need it to describe a colour in polar form.
- **Call:**

  ```c
  int32_t rm_thinfilm_cielch(const double lab[3], double out[3], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_cielch_f32(const float lab[3], float out[3], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `const double[3]` | none | colour values [L*, a*, b*] | 3 finite values. Not NULL. |

- **Result:** written to `out` (`double[3]`) only when the return code is 0. It is [L*, C*, h].
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double lab[3] = {50.0, 10.0, -5.0};
  double out[3];
  int32_t code = rm_thinfilm_cielch(lab, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  50 11.180339887498949 5.8195376981787801
  ```

- **Method:** It converts (a*, b*) to a length and an angle.

### `delta_e76`

- **In plain words:** Tells you how far apart two colours are, with the CIE 1976 formula. You need it to judge if two coatings look the same.
- **Call:**

  ```c
  int32_t rm_thinfilm_delta_e76(const double lab1[3], const double lab2[3], double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_delta_e76_f32(const float lab1[3], const float lab2[3], float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `const double[3]` | none | first colour [L*, a*, b*] | 3 finite values. Not NULL. |
  | `lab2` | `const double[3]` | none | second colour [L*, a*, b*] | 3 finite values. Not NULL. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is CIE 1976 colour difference.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double lab1[3] = {50.0, 10.0, -5.0};
  double lab2[3] = {52.0, 8.0, -3.0};
  double out;
  int32_t code = rm_thinfilm_delta_e76(lab1, lab2, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  3.4641016151377544
  ```

- **Method:** It takes the distance between two CIELAB points.

### `delta_e2000`

- **In plain words:** Tells you how far apart two colours are, with the CIEDE2000 formula. You need it to judge colour match, closer to how the eye sees it.
- **Call:**

  ```c
  int32_t rm_thinfilm_delta_e2000(const double lab1[3], const double lab2[3], double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_delta_e2000_f32(const float lab1[3], const float lab2[3], float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `const double[3]` | none | first colour [L*, a*, b*] | 3 finite values. Not NULL. |
  | `lab2` | `const double[3]` | none | second colour [L*, a*, b*] | 3 finite values. Not NULL. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is CIEDE2000 colour difference.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double lab1[3] = {50.0, 10.0, -5.0};
  double lab2[3] = {52.0, 8.0, -3.0};
  double out;
  int32_t code = rm_thinfilm_delta_e2000(lab1, lab2, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  3.0075338393966944
  ```

- **Method:** It applies the CIEDE2000 equations to two CIELAB colours.

### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:**

  ```c
  int32_t rm_thinfilm_quarter_wave_thickness(double index, double wavelength, double tangential_index, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_quarter_wave_thickness_f32(float index, float wavelength, float tangential_index, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `double` | none | refractive index of the layer | A finite number above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | A finite number above 0. |
  | `tangential_index` | `double` | none | the ambient index times the sine of the angle of incidence | A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is thickness (wavelength unit). The thickness, in the same length unit as the wavelength.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_quarter_wave_thickness(1.38, 550.0, 0.0, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  99.637681159420296
  ```

- **Method:** It divides the wavelength by four times the normal index.

### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:**

  ```c
  int32_t rm_thinfilm_bragg_reflectance(double high, double low, uint32_t pairs, double ambient, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_bragg_reflectance_f32(float high, float low, uint32_t pairs, float ambient, float substrate, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `double` | none | index of the high-index layer, next to the ambient | A finite number above 0. |
  | `low` | `double` | none | index of the low-index layer | A finite number above 0. |
  | `pairs` | `uint32_t` | count | number of high and low layer pairs | A whole number, 0 or more. |
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | A finite number above 0. |
  | `substrate` | `double` | none | real refractive index of the substrate | A finite number above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is design-wavelength power R. A number from 0 to 1.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_bragg_reflectance(2.3, 1.45, 4, 1.0, 1.52, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.93643845993567865
  ```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:**

  ```c
  int32_t rm_thinfilm_bragg_bandwidth(double high, double low, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_bragg_bandwidth_f32(float high, float low, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `double` | none | index of the high-index layer | A finite number above 0. |
  | `low` | `double` | none | index of the low-index layer | A finite number above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is fractional band width in lambda0/lambda. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside the limits above. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_bragg_bandwidth(2.3, 1.45, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.2911311896503288
  ```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### `ideal_ar_index`

- **In plain words:** Tells you the best refractive index for a single anti-reflection layer. You need it to choose a coating material.
- **Call:**

  ```c
  int32_t rm_thinfilm_ideal_ar_index(double ambient, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_ideal_ar_index_f32(float ambient, float substrate, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `substrate` | `double` | none | real refractive index of the substrate | Finite and above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is ideal single-layer index sqrt(ambient substrate).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_ideal_ar_index(1.0, 1.52, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  1.2328828005937953
  ```

- **Method:** It takes the square root of the product of the two indices.

### `quarter_wave_ar_reflectance`

- **In plain words:** Tells you how much light a quarter-wave layer reflects at its design wavelength. You need it to judge a simple anti-reflection coating.
- **Call:**

  ```c
  int32_t rm_thinfilm_quarter_wave_ar_reflectance(double ambient, double film, double substrate, double *out, rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_quarter_wave_ar_reflectance_f32(float ambient, float film, float substrate, float *out, rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `film` | `double` | none | real refractive index of the film | Finite and above 0. |
  | `substrate` | `double` | none | real refractive index of the substrate | Finite and above 0. |

- **Result:** written to `out` (`double *`) only when the return code is 0. It is reflectance of a quarter-wave film.
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out;
  int32_t code = rm_thinfilm_quarter_wave_ar_reflectance(1.0, 1.38, 1.52, &out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g\n", out);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  0.01260079021463029
  ```

- **Method:** It uses the closed form for one quarter-wave layer between two media.

### `v_coat_thicknesses`

- **In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that works at one wavelength. You need it to make a coating with two layers.
- **Call:**

  ```c
  int32_t rm_thinfilm_v_coat_thicknesses(double ambient, double outer, double inner, double substrate, double wavelength, double out[2], rm_thinfilm_error_detail *detail);
  ```

  Single precision: the same call with `float` values and the `_f32` types.

  ```c
  int32_t rm_thinfilm_v_coat_thicknesses_f32(float ambient, float outer, float inner, float substrate, float wavelength, float out[2], rm_thinfilm_error_detail *detail);
  ```

- **Inputs:** `detail` is the last argument. It is a caller-owned `rm_thinfilm_error_detail *` and may be NULL. `out` comes just before it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `double` | none | refractive index of the medium that the light comes from | Finite and above 0. |
  | `outer` | `double` | none | real refractive index of the outer layer | Finite and above 0. |
  | `inner` | `double` | none | real refractive index of the inner layer | Finite and above 0. |
  | `substrate` | `double` | none | real refractive index of the substrate | Finite and above 0. |
  | `wavelength` | `double` | caller length unit | wavelength of the light in vacuum | Finite and above 0. |

- **Result:** written to `out` (`double[2]`) only when the return code is 0. It is [outer, inner] thickness (wavelength unit).
- **Errors:**
  - `RM_THINFILM_INVALID_INPUT` or `RM_THINFILM_NO_VALUE`: An input is outside its limits. No thickness pair gives zero reflection. A result that is not a finite number. Correct the input. Read `detail->field` and `detail->reason` to see which argument and why.
  - `RM_THINFILM_NULL_POINTER`: a required pointer is NULL. Pass a valid pointer. Only `detail` may be NULL.
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_thinfilm_v_coat_thicknesses(1.0, 2.2, 1.38, 4.0, 550.0, out, NULL);
  if (code == RM_THINFILM_OK) {
      printf("%.17g %.17g\n", out[0], out[1]);
  } else {
      printf("error: %s\n", rm_thinfilm_error_kind_name(code));
  }
  ```

  Printed result:

  ```text
  38.355937833361644 22.042933613413886
  ```

- **Method:** It finds the two thicknesses that give zero reflection at the design wavelength.

## Errors

`RM_THINFILM_OK` (0) means success. Failure is encoded as
`kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position. If no argument is identified, the code is the kind alone.
`code >> 8` gives the position plus one, or zero for an unassigned error.
This includes an output pointer's position; the added length arguments count.

| Constant | Kind | Name returned by `rm_thinfilm_error_kind_name` |
|---|---|---|
| `RM_THINFILM_OK` | 0 | `ok` |
| `RM_THINFILM_INVALID_INPUT` | 1 | `invalid_input` |
| `RM_THINFILM_NO_VALUE` | 2 | `no_value` |
| `RM_THINFILM_NULL_POINTER` | 3 | `null_pointer` |
| `RM_THINFILM_PANIC` | 4 | `panic` |
| `RM_THINFILM_UNKNOWN_ERROR` | 5 | `unknown_error` |

`rm_thinfilm_error_kind(code)` extracts the low byte;
`rm_thinfilm_error_kind_name(code)` decodes the full code and returns `unknown`
for an unrecognized kind. `rm_thinfilm_version()` returns the package version.
These three functions have no `detail` argument. Their returned strings are
static, nul-terminated, and must not be freed or modified.

All other functions take a caller-owned `rm_thinfilm_error_detail *detail` last;
`NULL` is allowed. The struct is shared by both precisions, size 208 bytes,
with these fields and byte offsets:

| Field | C type | Offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | Encoded return code |
| `set` | `uint32_t` | 4 | Bits marking present numeric fields |
| `expected` | `uint64_t` | 8 | Expected integer |
| `found` | `uint64_t` | 16 | Found integer |
| `index` | `uint64_t` | 24 | Item index |
| `expected_value` | `double` | 32 | Expected floating-point value |
| `found_value` | `double` | 40 | Found floating-point value |
| `field` | `char[32]` | 48 | Core argument name, nul-terminated UTF-8 |
| `reason` | `char[128]` | 80 | Reason, nul-terminated UTF-8 |

The `set` bits `RM_THINFILM_DETAIL_EXPECTED` (1), `RM_THINFILM_DETAIL_FOUND` (2),
`RM_THINFILM_DETAIL_INDEX` (4), `RM_THINFILM_DETAIL_EXPECTED_VALUE` (8), and
`RM_THINFILM_DETAIL_FOUND_VALUE` (16) mark the corresponding numeric fields.
Absent fields are zero. Core errors hold no numbers, so their `set` is 0;
a layer error names `layers` rather than an individual component or index.
The code identifies the C argument position while `field` preserves the core
name. A `layers_len` above 64 sets `expected` to 64 and `found` to the supplied
length, with both corresponding bits set.

`reason` holds the core error text, or `the pointer is null`,
`the code is not 0 or 1`, or `the library had an internal error` for boundary
failures. The layer limit uses `must be at most 64`. Text is copied into the
struct; it needs no freeing. Every field is zero after a successful call.

Outputs are written only on success; failures leave numerical outputs unchanged.
Checks proceed through required null pointers, boundary conversions, then the
core call. Core inputs are checked in signature order. Valid inputs can still
give `no_value` (for example, a critical angle from a lower to a higher index).

All required input and output pointers must be non-null, even slices of length
zero. A non-null pointer must be aligned and valid for its declared extent;
inputs must be initialized and outputs writable. The library cannot validate
dangling pointers, alignment or extent. Inputs may alias outputs because inputs
are read before the successful output write. `detail` must not overlap any
other argument; use one separate struct for each call in progress.

With `std`, a Rust unwinding panic in the core call is captured and returned as
`panic`. Without `std` it is not captured. Pointer-contract violations are not
recoverable status errors. The library has no global error state: independent
calls can run on any thread, with no concurrent mutation of pointed-to memory.
Callers own all buffers and coordinate access to them.
## Number types

`rm_thinfilm_<function>` uses f64 (`double`); `rm_thinfilm_<function>_f32` uses
f32 (`float`). Arguments follow the Rust function's order, with the outputs,
then `detail`. Every fallible function returns `int32_t`, a status code rather
than the numerical result. Read `out` only on success.

- Polarization is an `int32_t` code: `RM_THINFILM_POLARIZATION_S` (0) or
  `RM_THINFILM_POLARIZATION_P` (1).
- A struct input is passed by `const` pointer. A fixed array `[T; N]` is passed
  as a pointer to N contiguous values; array outputs need N writable values.
- A layer slice becomes `layers, layers_len`, with length of type `size_t`.
  Layers start at the ambient side. `RM_THINFILM_MAX_LAYERS` is 64.
- `tristimulus` takes four pointers (`spectrum`, `x_weights`, `y_weights`,
  `z_weights`) and one shared `size_t len`. The caller supplies colour weights;
  there are no built-in colour-matching or illuminant tables.
- `bragg_reflectance` takes the pair count as `uint32_t`, high-index layer first.

`rm_thinfilm_complex` has `double re` (real part) and `double im` (imaginary
part), in that order. `rm_thinfilm_layer` has `rm_thinfilm_complex index` then
`double thickness`. Their `_f32` variants have the same fields with `float`
components and `rm_thinfilm_complex_f32 index`.

The conventions are: time factor
`exp(-i omega t)`, passive refractive index `N = n + i k`, `n > 0`, `k >= 0`.
Indices are dimensionless. Ambient and slab exit indices are real and lossless.
Thickness and vacuum wavelength share any caller length unit; angles are radians
from the normal. The tangential index is `n0 sin(theta0)`. The forward normal
index has nonnegative real and imaginary parts. The p reflection convention gives
`r_p = -r_s` at normal incidence.
## Accuracy

The C library has no formula of its own. It calls the Rust library. A test compares each C result with the Rust result in the same precision. The bits are the same.

The validation report records 30 functions. It compares each result with a calculation at 60 digits (mpmath) on thousands of rows, in `f64` and in `f32`.

- The allowed error is at most 256 units, where one unit is the machine epsilon times a scale that fits the case.
- The machine epsilon is 2^-52 for `f64` and 2^-23 for `f32`.
- The largest error found is 46.499 units for `f64` and 28.494 units for `f32`.

The report shows measurements of its own rows. It is not a bound for every input. The [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) has the numbers for each function.

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Numbers with an uncertainty

The calls above take plain numbers. The optional header `ricemath_thinfilm_uncertain.h` adds calls that take a number and its standard deviation. It includes `ricemath_thinfilm.h`, and the plain calls do not change. The archive has both headers in `include/`, and the same library has both sets of calls.

A measured number is a `rm_thinfilm_measured` with `value` then `std_dev`. A measured call has the name of the plain call with `_u` at the end (`_f32_u` for `float`). It takes measured inputs, writes a measured output, and adds `int32_t *note` (one entry for each output) before `detail`.

This program makes the plain call and the measured call side by side. The measured call has the same `value`. It also gives `std_dev`.

```c
#include <stdint.h>
#include <stdio.h>
#include "ricemath_thinfilm_uncertain.h"

int main(void) {
    double plain;
    rm_thinfilm_measured in = {1.0, 0.01};
    rm_thinfilm_measured glass = {1.5, 0.01};
    rm_thinfilm_measured out;
    int32_t note[1] = {0};
    int32_t code = rm_thinfilm_brewster_angle(1.0, 1.5, &plain, NULL);
    if (code != RM_THINFILM_OK) {
        printf("error: %s\n", rm_thinfilm_error_kind_name(code));
        return 1;
    }
    code = rm_thinfilm_brewster_angle_u(in, glass, &out, note, NULL);
    if (code != RM_THINFILM_OK) {
        printf("error: %s\n", rm_thinfilm_error_kind_name(code));
        return 1;
    }
    printf("plain: %.6f rad\n", plain);
    printf("measured: %.6f +- %.6f rad\n", out.value, out.std_dev);
    printf("same value: %d\n", plain == out.value);
    if (note[0] != 0) {
        printf("note: %s\n", rm_thinfilm_uncertain_note_text(note[0]));
    } else {
        printf("note: none\n");
    }
    return 0;
}
```

```text
plain: 0.982794 rad
measured: 0.982794 +- 0.005547 rad
same value: 1
note: none
```

### Inspect the notes

A call with a good result returns 0 even when it has a note. Always read `note` after status 0. A note is `kind + 256 * (input position + 1)`. The low byte is the kind:

- `RM_THINFILM_NOTE_NEAR_LIMIT` (1): a corner or an input limit is within 2 standard deviations. This is a warning. The value and `std_dev` are valid.
- `RM_THINFILM_NOTE_UNAVAILABLE` (2): this one output has no result when the call has other outputs. Its value, `std_dev` and gradient row are NaN. The other outputs are valid. This is partial availability, not a failure.

Use `rm_thinfilm_uncertain_note_text(note)` for a static text. Do not free it.

### Warning and error

A warning is a note with status 0. An error is a nonzero status. The kinds 1 to 5 are the same as in the plain calls. The new kinds are `RM_THINFILM_BAD_STD_DEV` (6, a standard deviation that is negative or not finite), `RM_THINFILM_BAD_CORRELATION` (7) and `RM_THINFILM_UNAVAILABLE` (8, no output remains). A nominal value outside its range is an error, and so is a jump of the only output. After an error, the output memory is unchanged.

### Correlated inputs

The lower-level `_propagate` calls take plain arrays: `value`, `std_dev`, then `correlation` (`NULL` for no correlation, or an n by n matrix in row-major order). They write `out_value`, `out_std_dev`, `out_note` and, when you ask, the `gradient` (outputs by inputs, row-major). For example, `rm_thinfilm_brewster_angle_propagate` has two inputs. Use this form when two inputs are correlated.

The following Rust colour forms are not exported by the C library. Their measured
array and caller-workspace interfaces require separate C bindings:

- `chromaticity_u`: not exported; use caller Monte Carlo with the plain C function.
- `cielab_u`: not exported; use caller Monte Carlo with the plain C function.
- `xyz_from_cielab_u`: not exported; use caller Monte Carlo with the plain C function.
- `cielch_u`: not exported; use caller Monte Carlo with the plain C function.
- `delta_e76_u`: not exported; use caller Monte Carlo with the plain C function.
- `delta_e2000_u`: not exported; use caller Monte Carlo with the plain C function.
- `tristimulus_u`: not exported; use caller Monte Carlo with the plain C function.


## Release notes

### Unreleased

- Nothing yet.

### 0.1.1 (2026-12-09)

- A C library (static and shared, with a header) is in this repository. It has every function in `f64` and `f32`. It is in no package registry. Build it from a checkout.

### 0.1.0 (2026-12-08)

- The first release was the Rust crate only. It had no C library.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

To ask a question or report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

## Technical notes

### Build for a microcontroller

For a microcontroller, install the Rust target first, then build the `no_std`
static library (link it into firmware with the target's toolchain):

```sh
cargo rustc --release -p ricemath-thinfilm-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_thinfilm_capi.a`.
The bare-metal library provides a panic handler that spins; link one Rust static
library into the firmware. Panic capture requires `std`.

### Example checks

The example is `capi/examples/example.c`. Its expected output is in [Quick start](#quick-start).

The gate compiles it against the static and the shared library and compares each output with this block.

### The header and the gate checks

The header [ricemath_thinfilm.h](https://github.com/ricemath/ricemath-thinfilm/blob/main/capi/include/ricemath_thinfilm.h) is generated
from the boundary declarations, never edited by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The gate checks that it is current and compiles it as C and C++ when the compilers
are installed. No Rust types cross the C boundary.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- number-types:start -->
## Number types

The plain C names use `double`. Names ending in `_f32` take and return `float`
(including float fields in structures). These existing forms use native f32 arithmetic.
A finite value above the float range cannot be represented: converting it to float
produces infinity, and checked optical functions reject it.

Names ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }` for each
real input. A zero denominator is an input error. For an exact formula the output
is a reduced `rm_ratio` with a positive denominator. If either output integer does
not fit int64_t, the call returns `no_value` and preserves the output buffer.
For other formulas each ratio is rounded once to double and the output has the
plain function's double layout, including complex fields and fixed output arrays.
An integral ratio that double cannot represent exactly is an input error.

Names ending in `_i64` take `int64_t` for each real input and return the same type
as `_ratio`. An `int32_t` enters this form without loss. These names are necessary
because C converts int64_t to double without a message, including above 2^53.
The integer 9007199254740993 is refused by rounded forms; exact formulas keep it
exact or return an error. Existing count and index parameters keep their types.
All forms use caller-owned error details and write outputs only on success.

```c
float single = 0.0f;
double integer = 0.0;
rm_ratio exact = {0, 1};
int32_t status = rm_thinfilm_ideal_ar_index_f32(1.0f, 4.0f, &single, NULL);
status |= rm_thinfilm_ideal_ar_index_i64(1, 4, &integer, NULL);
status |= rm_thinfilm_quarter_wave_ar_reflectance_ratio(
    (rm_ratio){1, 1}, (rm_ratio){2, 1}, (rm_ratio){4, 1}, &exact, NULL);
printf("%d %.1f %.1f %lld/%lld\n", (int)status, (double)single, integer,
       (long long)exact.num, (long long)exact.den);
```

```text
0 2.0 2.0 0/1
```

The following functions retain their existing double and float aggregate input
layouts. They have no ratio or integer form because those layouts contain floating
fields or slices; the present C binding cannot carry exact aggregate inputs:
`tristimulus`, `pseudo_dielectric`, `stack_ellipsometric_angles`, `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`, `film_phase_thickness`, `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`, `rough_reflection`, `debye_waller_reflection`, `rough_transmission`, `rough_interface_reflectance`, `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`, `stack_layer_absorptance`, `stack_flux_at`, `stack_absorption_density`.

Functions whose form is `-` in `docs/number-forms.tsv` have no new form.

These listed functions have no existing plain C binding, so their number forms are unavailable here: .

<!-- number-types:end -->
