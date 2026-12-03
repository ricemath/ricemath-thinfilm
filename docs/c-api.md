# C library

`capi/` is a thin layer over the Rust crate: it has no formula of its own.
Each successful result has the bits of the corresponding Rust result in the same
precision. The library allocates nothing and stores no state. Static and shared
libraries are available; the C library is not published.

## Build and link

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

For a microcontroller, install the Rust target first, then build the `no_std`
static library (link it into firmware with the target's toolchain):

```sh
cargo rustc --release -p ricemath-thinfilm-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The output is `target/thumbv7em-none-eabihf/release/libricemath_thinfilm_capi.a`.
The bare-metal library provides a panic handler that spins; link one Rust static
library into the firmware. Panic capture requires `std`.

The header [ricemath_thinfilm.h](../capi/include/ricemath_thinfilm.h) is generated
from the boundary declarations, never edited by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The gate checks that it is current and compiles it as C and C++ when the compilers
are installed. No Rust types cross the C boundary.

## Names, arguments and units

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

The conventions are those of [PLAN.md](../PLAN.md): time factor
`exp(-i omega t)`, passive refractive index `N = n + i k`, `n > 0`, `k >= 0`.
Indices are dimensionless. Ambient and slab exit indices are real and lossless.
Thickness and vacuum wavelength share any caller length unit; angles are radians
from the normal. The tangential index is `n0 sin(theta0)`. The forward normal
index has nonnegative real and imaginary parts. The p reflection convention gives
`r_p = -r_s` at normal incidence.

## Functions

The table lists all 44 functions by Rust module. Names omit `rm_thinfilm_` and
the optional `_f32` suffix. Arguments below are the f64 inputs in C order;
append the output pointer described in the last column, then
`rm_thinfilm_error_detail *detail`. For f32 replace `double` with `float` and
complex/layer types with their `_f32` variants. The specifications in
[spec/](../spec/) define the input domains and mathematical results.

### `interface`

| Function | Input arguments | Output and result |
|---|---|---|
| `normal_index` | `const rm_thinfilm_complex *index, double tangential_index` | `rm_thinfilm_complex *out`: forward normal index q |
| `fresnel_reflection` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `rm_thinfilm_complex *out`: amplitude r |
| `fresnel_transmission` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `rm_thinfilm_complex *out`: amplitude t |
| `interface_reflectance` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `double *out`: power R |
| `interface_transmittance` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index` | `double *out`: power T |
| `rough_reflection` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: rough amplitude r |
| `debye_waller_reflection` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: Debye-Waller amplitude r |
| `rough_transmission` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `rm_thinfilm_complex *out`: rough amplitude t |
| `rough_interface_reflectance` | `int32_t polarization, const rm_thinfilm_complex *incident, const rm_thinfilm_complex *transmitted, double tangential_index, double wavelength, double roughness` | `double *out`: rough power R |

### `film`

| Function | Input arguments | Output and result |
|---|---|---|
| `film_reflection` | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude r |
| `film_transmission` | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude t |
| `film_reflectance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power R |
| `film_transmittance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *film, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power T |
| `film_phase_thickness` | `double ambient, const rm_thinfilm_layer *film, double wavelength, double angle` | `rm_thinfilm_complex *out`: complex phase thickness |
| `film_extremum_wavelength` | `double ambient, double film_index, double thickness, double angle, double order` | `double *out`: extremum wavelength (film length unit) |
| `film_thickness_from_fringes` | `double ambient, double film_index, double angle, double wavelength_1, double wavelength_2` | `double *out`: thickness (wavelength unit) |

### `stack`

| Function | Input arguments | Output and result |
|---|---|---|
| `stack_reflection` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude r |
| `stack_transmission` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `rm_thinfilm_complex *out`: amplitude t |
| `stack_reflectance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power R |
| `stack_transmittance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: power T |
| `stack_absorptance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: total A = 1 - R - T |
| `stack_layer_absorptance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer` | `double *out`: absorptance of one layer |
| `stack_layer_absorptances` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double *out`: `layers_len` values, absorptance of each layer |
| `stack_flux_at` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth` | `double *out`: net power flux at a depth in a layer |
| `stack_absorption_density` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle, size_t layer, double depth` | `double *out`: absorbed power per length at a depth in a layer |

### `incoherent`

| Function | Input arguments | Output and result |
|---|---|---|
| `internal_transmittance` | `const rm_thinfilm_layer *layer, double tangential_index, double wavelength` | `double *out`: single-pass intensity attenuation |
| `cascade_reflectance` | `double front_reflectance, double front_transmittance, double front_reflectance_back, double front_transmittance_back, double back_reflectance, double internal` | `double *out`: incoherent power R |
| `cascade_transmittance` | `double front_transmittance, double front_reflectance_back, double back_reflectance, double back_transmittance, double internal` | `double *out`: incoherent power T |
| `slab_reflectance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle` | `double *out`: incoherent power R |
| `slab_transmittance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *slab, double exit, double wavelength, double angle` | `double *out`: incoherent power T |
| `incoherent_stack_reflectance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent power R |
| `incoherent_stack_transmittance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent power T |
| `incoherent_stack_absorptance` | `int32_t polarization, double ambient, const rm_thinfilm_layer *layers, size_t layers_len, double exit, double wavelength, double angle` | `double *out`: incoherent absorptance 1 - R - T |

### `ellipsometry`

| Function | Input arguments | Output and result |
|---|---|---|
| `ellipsometric_angles` | `const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s` | `double out[2]`: [psi, delta] (rad) |
| `pseudo_dielectric` | `const rm_thinfilm_complex *r_p, const rm_thinfilm_complex *r_s, double ambient, double angle` | `rm_thinfilm_complex *out`: pseudo dielectric function |
| `stack_ellipsometric_angles` | `double ambient, const rm_thinfilm_layer *layers, size_t layers_len, const rm_thinfilm_complex *substrate, double wavelength, double angle` | `double out[2]`: [psi, delta] (rad) of a stack |
| `rho_from_angles` | `double psi, double delta` | `rm_thinfilm_complex *out`: ratio rho = tan(psi) exp(i delta) |
| `ellipsometric_nsc` | `double psi, double delta` | `double out[3]`: [N, S, C] = [cos 2psi, sin 2psi cos delta, sin 2psi sin delta] |
| `pseudo_dielectric_from_angles` | `double psi, double delta, double ambient, double angle` | `rm_thinfilm_complex *out`: pseudo dielectric function from psi and delta |

### `angles`

| Function | Input arguments | Output and result |
|---|---|---|
| `brewster_angle` | `double incident, double transmitted` | `double *out`: Brewster angle (rad) |
| `critical_angle` | `double incident, double transmitted` | `double *out`: critical angle (rad) |
| `refraction_angle` | `double incident, double transmitted, double angle` | `double *out`: refraction angle (rad) |
| `tir_phase_shifts` | `double incident, double transmitted, double angle` | `double out[2]`: [s, p] phase shifts (rad) |
| `tir_phase_difference` | `double incident, double transmitted, double angle` | `double *out`: p minus s phase shift (rad) |
| `penetration_depth` | `double incident, double transmitted, double angle, double wavelength` | `double *out`: evanescent depth (wavelength unit) |

### `color`

| Function | Input arguments | Output and result |
|---|---|---|
| `tristimulus` | `const double *spectrum, const double *x_weights, const double *y_weights, const double *z_weights, size_t len` | `double out[3]`: [X, Y, Z], perfect reflector Y = 100 |
| `chromaticity` | `const double xyz[3]` | `double out[2]`: [x, y] |
| `cielab` | `const double xyz[3], const double white[3]` | `double out[3]`: [L*, a*, b*] |
| `xyz_from_cielab` | `const double lab[3], const double white[3]` | `double out[3]`: [X, Y, Z] |
| `cielch` | `const double lab[3]` | `double out[3]`: [L*, C*, h] |
| `delta_e76` | `const double lab1[3], const double lab2[3]` | `double *out`: CIE 1976 colour difference |
| `delta_e2000` | `const double lab1[3], const double lab2[3]` | `double *out`: CIEDE2000 colour difference |

### `quarterwave`

| Function | Input arguments | Output and result |
|---|---|---|
| `quarter_wave_thickness` | `double index, double wavelength, double tangential_index` | `double *out`: thickness (wavelength unit) |
| `bragg_reflectance` | `double high, double low, uint32_t pairs, double ambient, double substrate` | `double *out`: design-wavelength power R |
| `bragg_bandwidth` | `double high, double low` | `double *out`: fractional band width in lambda0/lambda |
| `ideal_ar_index` | `double ambient, double substrate` | `double *out`: ideal single-layer index sqrt(ambient substrate) |
| `quarter_wave_ar_reflectance` | `double ambient, double film, double substrate` | `double *out`: reflectance of a quarter-wave film |
| `v_coat_thicknesses` | `double ambient, double outer, double inner, double substrate, double wavelength` | `double out[2]`: [outer, inner] thickness (wavelength unit) |

## Status codes and error details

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

## Outputs, pointers, panics and threads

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

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It prints interface and film reflectances, a stack amplitude, a Brewster angle,
a float result and an undefined critical angle with its error details. All
lengths in this example are nanometres. The gate compiles it against both the
static and shared libraries and compares each output with this block.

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
