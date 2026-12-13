# ricemath.thinfilm, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.


## Install

The binding is in this repository, in no package registry. Build it from a checkout.
The commands below target Linux. Other platforms need their native static library and system link flags.
A prebuilt Octave gateway works only with the matching host architecture and Octave MEX interface.
MATLAB uses its own `mex` compiler. The two programs use the same function names.
No `import` statement is required. Call the full `ricemath.thinfilm` package name.

### Octave

Octave 8 or later, `mkoctfile`, Cargo, a C compiler and Python 3 for the generated function list are required to build the package. The `--offline` option needs dependencies in the Cargo cache. For a first build, omit that option to fetch the locked dependencies. From the repository root, use these Linux commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-thinfilm-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_thinfilm_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_thinfilm_mex.mex
```

In Octave, from the same directory:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_thinfilm_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-thinfilm');
disp(ricemath.thinfilm.version());
```

`build_pkg(out_dir, mex_file)` returns the absolute path to `ricemath-thinfilm-0.1.1.tar.gz`. It stages the source helpers, generated package namespace, supplied MEX binary, DESCRIPTION, INDEX from the generator's `--list`, and both licences beneath `out_dir`. It removes the staging directory on exit. The output must
be outside the checkout, including through symlinks. Installation uses Octave's local package prefix; a later session needs only `pkg load ricemath-thinfilm`. Remove it with `pkg uninstall -local ricemath-thinfilm`. Python and Cargo are build requirements, not runtime package dependencies.

### MATLAB

Build the C static library with Cargo as above. Create `target/matlab` with the `mkdir` command above. On Linux, run this in MATLAB from the repository root (adapt the native library and system link flags for other platforms):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_thinfilm_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_thinfilm_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Use MATLAB R2018a or later with a configured C MEX compiler. The Octave package builder uses Octave packaging functions; MATLAB users add the helper, generated and MEX directories directly.

## Quick start

Run this complete script after the path setup above. Lengths are in nanometres.
The last call shows the two-output error form.

```matlab
% Thin-film optics in nanometres and radians.
% Copyright (c) 2026 Kevin J. Rice
angle = ricemath.thinfilm.brewster_angle(1, 1.5);
fprintf('Brewster: %.12g rad\n', angle);
thickness = ricemath.thinfilm.quarter_wave_thickness(1.38, 550, 0);
fprintf('Quarter wave: %.12g nm\n', thickness);
film = struct('index', struct('re', 1.38, 'im', 0), 'thickness', thickness);
substrate = struct('re', 1.5, 'im', 0);
reflectance = ricemath.thinfilm.film_reflectance(0, 1, film, substrate, 550, 0);
fprintf('Film S: %.12g\n', reflectance);
xy = ricemath.thinfilm.chromaticity([95 100 109]);
fprintf('Chromaticity: %.12g %.12g\n', xy(1), xy(2));
[result, err] = ricemath.thinfilm.critical_angle(1, 1.5);
fprintf('Critical: %.12g %s\n', err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
Brewster: 0.982793723247 rad
Quarter wave: 99.6376811594 nm
Film S: 0.0141104586418
Chromaticity: 0.3125 0.328947368421
Critical: 2 no value: no total internal reflection
```

Here is a separate program that catches an exception.

<!-- run-example -->
```matlab
try
    value = ricemath.thinfilm.brewster_angle(-1, 1.5);
catch err
    fprintf('%s\n', err.identifier);
end
```
```text
ricemath:thinfilm:invalid_input
```

## Functions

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

Use `0` for S and `1` for P. A complex input is a struct with `re` and `im` fields.
A layer is a struct with `index` (a complex struct) and `thickness`.
A stack is one layer struct whose three numeric components are equal-length vectors.
The first layer faces the ambient. Use at most 64 layers. Empty vectors give an empty stack.
All lengths in a call use one unit. All angles use radians. Indices have no unit.
Use passive indices n + i*k: n > 0 and k >= 0. The time convention is exp(-i*omega*t).
Colour weights and material indices come from you; the library holds no tables.

| Function | Result |
|---|---|
| [bragg_bandwidth](#bragg_bandwidth) | See its section |
| [bragg_reflectance](#bragg_reflectance) | See its section |
| [brewster_angle](#brewster_angle) | See its section |
| [cascade_reflectance](#cascade_reflectance) | See its section |
| [cascade_transmittance](#cascade_transmittance) | See its section |
| [chromaticity](#chromaticity) | See its section |
| [cielab](#cielab) | See its section |
| [cielch](#cielch) | See its section |
| [critical_angle](#critical_angle) | See its section |
| [debye_waller_reflection](#debye_waller_reflection) | See its section |
| [delta_e2000](#delta_e2000) | See its section |
| [delta_e76](#delta_e76) | See its section |
| [ellipsometric_angles](#ellipsometric_angles) | See its section |
| [ellipsometric_nsc](#ellipsometric_nsc) | See its section |
| [film_extremum_wavelength](#film_extremum_wavelength) | See its section |
| [film_phase_thickness](#film_phase_thickness) | See its section |
| [film_reflectance](#film_reflectance) | See its section |
| [film_reflection](#film_reflection) | See its section |
| [film_thickness_from_fringes](#film_thickness_from_fringes) | See its section |
| [film_transmission](#film_transmission) | See its section |
| [film_transmittance](#film_transmittance) | See its section |
| [fresnel_reflection](#fresnel_reflection) | See its section |
| [fresnel_transmission](#fresnel_transmission) | See its section |
| [ideal_ar_index](#ideal_ar_index) | See its section |
| [incoherent_stack_absorptance](#incoherent_stack_absorptance) | See its section |
| [incoherent_stack_reflectance](#incoherent_stack_reflectance) | See its section |
| [incoherent_stack_transmittance](#incoherent_stack_transmittance) | See its section |
| [interface_reflectance](#interface_reflectance) | See its section |
| [interface_transmittance](#interface_transmittance) | See its section |
| [internal_transmittance](#internal_transmittance) | See its section |
| [normal_index](#normal_index) | See its section |
| [penetration_depth](#penetration_depth) | See its section |
| [pseudo_dielectric](#pseudo_dielectric) | See its section |
| [pseudo_dielectric_from_angles](#pseudo_dielectric_from_angles) | See its section |
| [quarter_wave_ar_reflectance](#quarter_wave_ar_reflectance) | See its section |
| [quarter_wave_thickness](#quarter_wave_thickness) | See its section |
| [refraction_angle](#refraction_angle) | See its section |
| [rho_from_angles](#rho_from_angles) | See its section |
| [rough_interface_reflectance](#rough_interface_reflectance) | See its section |
| [rough_reflection](#rough_reflection) | See its section |
| [rough_transmission](#rough_transmission) | See its section |
| [slab_reflectance](#slab_reflectance) | See its section |
| [slab_transmittance](#slab_transmittance) | See its section |
| [stack_absorptance](#stack_absorptance) | See its section |
| [stack_absorption_density](#stack_absorption_density) | See its section |
| [stack_ellipsometric_angles](#stack_ellipsometric_angles) | See its section |
| [stack_flux_at](#stack_flux_at) | See its section |
| [stack_layer_absorptance](#stack_layer_absorptance) | See its section |
| [stack_layer_absorptances](#stack_layer_absorptances) | See its section |
| [stack_reflectance](#stack_reflectance) | See its section |
| [stack_reflection](#stack_reflection) | See its section |
| [stack_transmission](#stack_transmission) | See its section |
| [stack_transmittance](#stack_transmittance) | See its section |
| [tir_phase_difference](#tir_phase_difference) | See its section |
| [tir_phase_shifts](#tir_phase_shifts) | See its section |
| [tristimulus](#tristimulus) | See its section |
| [v_coat_thicknesses](#v_coat_thicknesses) | See its section |
| [version](#version) | Character string |
| [xyz_from_cielab](#xyz_from_cielab) | See its section |

### `bragg_bandwidth`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Call:** `out = ricemath.thinfilm.bragg_bandwidth(high, low)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | real numeric; scalar or compatible arrays; single or double | no unit | index of the high-index layer. | A finite number above 0. Use full real components. |
| `low` | real numeric; scalar or compatible arrays; single or double | no unit | index of the low-index layer. | A finite number above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.bragg_bandwidth(2.1, 1.38);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.265345421347 
```

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### `bragg_reflectance`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Call:** `out = ricemath.thinfilm.bragg_reflectance(high, low, pairs, ambient, substrate)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | real numeric; scalar or compatible arrays; single or double | no unit | index of the high-index layer, next to the ambient. | A finite number above 0. Use full real components. |
| `low` | real numeric; scalar or compatible arrays; single or double | no unit | index of the low-index layer. | A finite number above 0. Use full real components. |
| `pairs` | real numeric; scalar or compatible arrays; single or double | no unit | Number of layer pairs. | Whole number from 0 to 4294967295. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `substrate` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.bragg_reflectance(2.1, 1.38, 5, 1, 1.5);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.960743293342 
```

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `brewster_angle`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Call:** `out = ricemath.thinfilm.brewster_angle(incident, transmitted)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The angle in radians, above 0 and below pi/2. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.brewster_angle(1, 1.5);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.982793723247 
```

**Method:** It takes the arctangent of the ratio of the two indices.

### `cascade_reflectance`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `out = ricemath.thinfilm.cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `front_reflectance` | real numeric; scalar or compatible arrays; single or double | no unit | reflectance of the front surface from outside. | A finite number from 0 to 1. Use full real components. |
| `front_transmittance` | real numeric; scalar or compatible arrays; single or double | no unit | transmittance of the front surface from outside. | A finite number from 0 to 1. Use full real components. |
| `front_reflectance_back` | real numeric; scalar or compatible arrays; single or double | no unit | reflectance of the front surface from inside. | A finite number from 0 to 1. Use full real components. |
| `front_transmittance_back` | real numeric; scalar or compatible arrays; single or double | no unit | transmittance of the front surface from inside. | A finite number from 0 to 1. Use full real components. |
| `back_reflectance` | real numeric; scalar or compatible arrays; single or double | no unit | reflectance of the back surface from inside. | A finite number from 0 to 1. Use full real components. |
| `internal` | real numeric; scalar or compatible arrays; single or double | no unit | internal transmittance of the layer. | A finite number from 0 to 1. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number: the total reflectance. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is not finite or is outside 0 to 1. The result is not finite. The bounce series has no value when 1 - front_reflectance_back*back_reflectance*internal^2 <= 0. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0698985885708 
```

**Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `out = ricemath.thinfilm.cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `front_transmittance` | real numeric; scalar or compatible arrays; single or double | no unit | transmittance of the front surface from outside. | A finite number from 0 to 1. Use full real components. |
| `front_reflectance_back` | real numeric; scalar or compatible arrays; single or double | no unit | reflectance of the front surface from inside. | A finite number from 0 to 1. Use full real components. |
| `back_reflectance` | real numeric; scalar or compatible arrays; single or double | no unit | reflectance of the back surface from inside. | A finite number from 0 to 1. Use full real components. |
| `back_transmittance` | real numeric; scalar or compatible arrays; single or double | no unit | transmittance of the back surface from inside. | A finite number from 0 to 1. Use full real components. |
| `internal` | real numeric; scalar or compatible arrays; single or double | no unit | internal transmittance of the layer. | A finite number from 0 to 1. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number: the total transmittance. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is not finite or is outside 0 to 1. The result is not finite. The bounce series has no value when 1 - front_reflectance_back*back_reflectance*internal^2 <= 0. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.830516349189 
```

**Method:** It adds the power of all bounces between the two surfaces.

### `chromaticity`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Call:** `out = ricemath.thinfilm.chromaticity(xyz)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | real 3-element vector; single or double | no unit | the three colour values `[X, Y, Z]`. | Finite numbers. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. Two numbers `[x, y]`. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A value is not finite. X + Y + Z is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.chromaticity([20 30 40]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.222222222222 0.333333333333 
```

**Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Call:** `out = ricemath.thinfilm.cielab(xyz, white)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | real 3-element vector; single or double | no unit | the colour values `[X, Y, Z]` of the sample. | Finite numbers, 0 or more. Use full real components. |
| `white` | real 3-element vector; single or double | no unit | the colour values of the white light. | Finite numbers above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.cielab([20 30 40], [95.047 100 108.883]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
61.6542222095 -37.3213364364 -9.35307609792 
```

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `cielch`

**In plain words:** Tells you the lightness, colour strength and hue of a CIELAB colour.

**Call:** `out = ricemath.thinfilm.cielch(lab)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab` | real 3-element vector; single or double | no unit | CIELAB coordinates [L*, a*, b*]. | All finite. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [L*, C*, h]. C* is colour strength. h is hue in radians, from 0 to 2*pi. L* and C* have no unit; h is in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.cielch([50 10 -20]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
50 22.360679775 5.17603658939 
```

**Method:** It converts the two colour coordinates to polar coordinates.

### `critical_angle`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Call:** `out = ricemath.thinfilm.critical_angle(incident, transmitted)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. It must be less than `incident`. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The angle in radians, above 0 and below pi/2. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.critical_angle(1.5, 1);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.729727656227 
```

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `debye_waller_reflection`

**In plain words:** Tells you how surface roughness changes the reflection wave at a boundary.

**Call:** `out = ricemath.thinfilm.debye_waller_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `roughness` | real numeric; scalar or compatible arrays; single or double | caller length | Root mean square surface height. | Finite and at least 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The result is a complex amplitude coefficient, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.debye_waller_reflection(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0, 550, 2);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re -0.199791297503 im 0
```

**Method:** It uses the Debye-Waller reflection factor.

### `delta_e2000`

**In plain words:** Tells you how different two colours look, with corrections for how the eye sees colour.

**Call:** `out = ricemath.thinfilm.delta_e2000(lab1, lab2)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab1` | real 3-element vector; single or double | no unit | First CIELAB colour [L*, a*, b*]. | All finite. Use full real components. |
| `lab2` | real 3-element vector; single or double | no unit | Second CIELAB colour [L*, a*, b*]. | All finite. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a colour difference, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.delta_e2000([50 10 -20], [52 12 -18]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
3.31825287196 
```

**Method:** It uses CIEDE2000 with kL, kC and kH equal to 1.

### `delta_e76`

**In plain words:** Tells you how far apart two colours are in CIELAB.

**Call:** `out = ricemath.thinfilm.delta_e76(lab1, lab2)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab1` | real 3-element vector; single or double | no unit | First CIELAB colour [L*, a*, b*]. | All finite. Use full real components. |
| `lab2` | real 3-element vector; single or double | no unit | Second CIELAB colour [L*, a*, b*]. | All finite. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a colour difference, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.delta_e76([50 10 -20], [52 12 -18]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
3.46410161514 
```

**Method:** It uses the Euclidean distance in CIELAB.

### `ellipsometric_angles`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Call:** `out = ricemath.thinfilm.ellipsometric_angles(r_p, r_s)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_p` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | complex reflection coefficient for P light. | Finite parts. It is not 0. Use full real components. |
| `r_s` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | complex reflection coefficient for S light. | Finite parts. It is not 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.ellipsometric_angles(struct('re', 0.1, 'im', 0.02), struct('re', -0.2, 'im', 0.01));
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.471032715983 -2.89423869802 
```

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `ellipsometric_nsc`

**In plain words:** Tells you three normalized values that describe measured polarization.

**Call:** `out = ricemath.thinfilm.ellipsometric_nsc(psi, delta)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer angle. | Finite and in [0, pi/2). Use full real components. |
| `delta` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer phase difference. | Finite. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [N, C, S], with no unit. Some instruments reverse the sign of S. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.ellipsometric_nsc(0.5, 1.2);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.540302305868 0.304913536512 0.784283847548 
```

**Method:** It uses [cos(2*psi), sin(2*psi)*cos(delta), sin(2*psi)*sin(delta)].

### `film_extremum_wavelength`

**In plain words:** Tells you the wavelength of a maximum or minimum in the reflection of a clear film.

**Call:** `out = ricemath.thinfilm.film_extremum_wavelength(ambient, film_index, thickness, angle, order)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film_index` | real numeric; scalar or compatible arrays; single or double | no unit | Real film index. | Finite and above 0. Use full real components. |
| `thickness` | real numeric; scalar or compatible arrays; single or double | caller length | Film thickness. | Finite and above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `order` | real numeric; scalar or compatible arrays; single or double | no unit | Interference order. | Finite whole number at least 1. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a vacuum wavelength, in the thickness unit. Odd and even orders exchange maxima and minima with the index order. The length unit is the caller length unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The film index must be above ambient*sin(angle). Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_extremum_wavelength(1, 1.5, 100, 0.4, 1);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
579.427766635 
```

**Method:** It uses wavelength = 4*d*q/order for a film with a constant index.

### `film_phase_thickness`

**In plain words:** Tells you how much the light wave changes phase as it crosses one film.

**Call:** `out = ricemath.thinfilm.film_phase_thickness(ambient, film, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The complex phase thickness is in radians. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_phase_thickness(1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), 550, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 1.51243800658 im 0
```

**Method:** It uses beta = 2*pi*d*q/wavelength.

### `film_reflectance`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Call:** `out = ricemath.thinfilm.film_reflectance(polarization, ambient, film, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1: the share of the light power that is reflected. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_reflectance(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0184915056351 
```

**Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_reflection`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Call:** `out = ricemath.thinfilm.film_reflection(polarization, ambient, film, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the amplitude reflection coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_reflection(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re -0.135885943315 im -0.00514937322673
```

**Method:** It adds the reflections inside the film with the Airy formula.

### `film_thickness_from_fringes`

**In plain words:** Tells you the thickness of a clear film from two nearby reflection peaks or two nearby dips.

**Call:** `out = ricemath.thinfilm.film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, wavelength_2)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film_index` | real numeric; scalar or compatible arrays; single or double | no unit | Real film index. | Finite and above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `wavelength_1` | real numeric; scalar or compatible arrays; single or double | caller length | First extremum vacuum wavelength. | Finite and above 0. Use full real components. |
| `wavelength_2` | real numeric; scalar or compatible arrays; single or double | caller length | Next extremum of the same kind. | Finite and above 0; different from wavelength_1. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a thickness, in the wavelength unit. Use adjacent extrema of the same kind and a constant film index. The length unit is the caller length unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The film index must be above ambient*sin(angle). Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_thickness_from_fringes(1, 1.5, 0.4, 400, 600);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
414.201758735 
```

**Method:** It uses d = wavelength_1*wavelength_2/(2*q*abs(wavelength_1-wavelength_2)).

### `film_transmission`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Call:** `out = ricemath.thinfilm.film_transmission(polarization, ambient, film, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the amplitude transmission coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_transmission(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.0468232561884 im 0.7886011136
```

**Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_transmittance`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Call:** `out = ricemath.thinfilm.film_transmittance(polarization, ambient, film, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1: the share of the light power that goes through. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.film_transmittance(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.981508494365 
```

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `fresnel_reflection`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Call:** `out = ricemath.thinfilm.fresnel_reflection(polarization, incident, transmitted, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the Fresnel amplitude reflection coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.fresnel_reflection(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re -0.2 im 0
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Call:** `out = ricemath.thinfilm.fresnel_transmission(polarization, incident, transmitted, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the Fresnel amplitude transmission coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.fresnel_transmission(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.8 im 0
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `ideal_ar_index`

**In plain words:** Tells you the ideal index for a single layer that removes reflection at normal incidence.

**Call:** `out = ricemath.thinfilm.ideal_ar_index(ambient, substrate)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `substrate` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a real refractive index, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.ideal_ar_index(1, 1.5);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
1.22474487139 
```

**Method:** It takes the geometric mean of the ambient and substrate indices.

### `incoherent_stack_absorptance`

**In plain words:** Tells you how much light a stack of thick layers absorbs, without interference fringes.

**Call:** `out = ricemath.thinfilm.incoherent_stack_absorptance(polarization, ambient, layers, exit, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `exit` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium behind the plate. | No unit. A finite number above 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A nonpositive incident power flux or a bounce series that does not converge has no value. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.incoherent_stack_absorptance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), 1.5, 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.030421773611 
```

**Method:** It combines the power reflection and transmission of successive layers by the incoherent cascade.

### `incoherent_stack_reflectance`

**In plain words:** Tells you how much light a stack of thick layers reflects, without interference fringes.

**Call:** `out = ricemath.thinfilm.incoherent_stack_reflectance(polarization, ambient, layers, exit, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `exit` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium behind the plate. | No unit. A finite number above 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A nonpositive incident power flux or a bounce series that does not converge has no value. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.incoherent_stack_reflectance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), 1.5, 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.101520050504 
```

**Method:** It combines the power reflection and transmission of successive layers by the incoherent cascade.

### `incoherent_stack_transmittance`

**In plain words:** Tells you how much light a stack of thick layers transmits, without interference fringes.

**Call:** `out = ricemath.thinfilm.incoherent_stack_transmittance(polarization, ambient, layers, exit, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `exit` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium behind the plate. | No unit. A finite number above 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A nonpositive incident power flux or a bounce series that does not converge has no value. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.incoherent_stack_transmittance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), 1.5, 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.868058175885 
```

**Method:** It combines the power reflection and transmission of successive layers by the incoherent cascade.

### `interface_reflectance`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Call:** `out = ricemath.thinfilm.interface_reflectance(polarization, incident, transmitted, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.interface_reflectance(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.04 
```

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Call:** `out = ricemath.thinfilm.interface_transmittance(polarization, incident, transmitted, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.interface_transmittance(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.96 
```

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `internal_transmittance`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Call:** `out = ricemath.thinfilm.internal_transmittance(layer, tangential_index, wavelength)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layer` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.internal_transmittance(struct('index', struct('re', 1.5, 'im', 0.02), 'thickness', 1000), 0, 550);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.633206344407 
```

**Method:** It takes the exponential of minus the absorption along the path in the layer.

### `normal_index`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Call:** `out = ricemath.thinfilm.normal_index(index, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the index of the wave along the normal. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The result is not finite. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.normal_index(struct('re', 1.5, 'im', 0), 0);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 1.5 im 0
```

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `penetration_depth`

**In plain words:** Tells you how far the light field reaches beyond a surface during total internal reflection.

**Call:** `out = ricemath.thinfilm.penetration_depth(incident, transmitted, angle, wavelength)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is the distance for the field amplitude to fall by a factor of e, in the wavelength unit. The length unit is the caller length unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The transmitted index must be below the incident index, and the angle must be above the critical angle. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.penetration_depth(1.5, 1, 1, 550);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
113.656686983 
```

**Method:** It uses wavelength/(2*pi*incident*sqrt(sin(angle)^2-(transmitted/incident)^2)).

### `pseudo_dielectric`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Call:** `out = ricemath.thinfilm.pseudo_dielectric(r_p, r_s, ambient, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_p` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | complex reflection coefficient for P light. | Finite parts. Use full real components. |
| `r_s` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | complex reflection coefficient for S light. | Finite parts. It is not 0. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of incidence in radians. | Above 0 and less than pi/2. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the pseudo dielectric function. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.pseudo_dielectric(struct('re', 0.1, 'im', 0.02), struct('re', -0.2, 'im', 0.01), 1, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.330086791529 im 0.135525894519
```

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `pseudo_dielectric_from_angles`

**In plain words:** Tells you the material property of a bare surface that would give the measured angles.

**Call:** `out = ricemath.thinfilm.pseudo_dielectric_from_angles(psi, delta, ambient, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer angle. | Finite and in [0, pi/2). Use full real components. |
| `delta` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer phase difference. | Finite. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The result is the complex pseudo dielectric function, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The inversion has no value when rho is -1. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.pseudo_dielectric_from_angles(0.5, 1.2, 1, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.146501915856 im -0.0134916618654
```

**Method:** It converts the angles to rho and applies the two-phase inversion.

### `quarter_wave_ar_reflectance`

**In plain words:** Tells you how much light a quarter-wave coating reflects at normal incidence.

**Call:** `out = ricemath.thinfilm.quarter_wave_ar_reflectance(ambient, film, substrate)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `film` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |
| `substrate` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a reflected power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.quarter_wave_ar_reflectance(1, 1.38, 1.5);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0141104586418 
```

**Method:** It squares (ambient*substrate-film^2)/(ambient*substrate+film^2).

### `quarter_wave_thickness`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Call:** `out = ricemath.thinfilm.quarter_wave_thickness(index, wavelength, tangential_index)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The thickness, in the same length unit as the wavelength. The length unit is the caller length unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.quarter_wave_thickness(1.38, 550, 0);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
99.6376811594 
```

**Method:** It divides the wavelength by four times the normal index.

### `refraction_angle`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Call:** `out = ricemath.thinfilm.refraction_angle(incident, transmitted, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The angle of the bent ray in radians, from the normal. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.refraction_angle(1, 1.5, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.262620641825 
```

**Method:** It uses Snell's law, which links the two angles and the two indices.

### `rho_from_angles`

**In plain words:** Tells you the complex ratio of P reflection to S reflection from measured angles.

**Call:** `out = ricemath.thinfilm.rho_from_angles(psi, delta)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer angle. | Finite and in [0, pi/2). Use full real components. |
| `delta` | real numeric; scalar or compatible arrays; single or double | radian | Ellipsometer phase difference. | Finite. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The result is the complex reflection ratio, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.rho_from_angles(0.5, 1.2);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.197956943485 im 0.509175273296
```

**Method:** It uses rho = tan(psi)*exp(i*delta).

### `rough_interface_reflectance`

**In plain words:** Tells you how surface roughness changes the reflected power at a boundary.

**Call:** `out = ricemath.thinfilm.rough_interface_reflectance(polarization, incident, transmitted, tangential_index, wavelength, roughness)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `roughness` | real numeric; scalar or compatible arrays; single or double | caller length | Root mean square surface height. | Finite and at least 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.rough_interface_reflectance(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0, 550, 2);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0398749091263 
```

**Method:** It uses the squared size of the Nevot-Croce reflection coefficient.

### `rough_reflection`

**In plain words:** Tells you how surface roughness changes the reflection wave at a boundary.

**Call:** `out = ricemath.thinfilm.rough_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `roughness` | real numeric; scalar or compatible arrays; single or double | caller length | Root mean square surface height. | Finite and at least 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The result is a complex amplitude coefficient, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.rough_reflection(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0, 550, 2);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re -0.199687027937 im 0
```

**Method:** It uses the Nevot-Croce reflection factor.

### `rough_transmission`

**In plain words:** Tells you how surface roughness changes the transmission wave at a boundary.

**Call:** `out = ricemath.thinfilm.rough_transmission(polarization, incident, transmitted, tangential_index, wavelength, roughness)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `incident` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `transmitted` | struct: re, im numeric components; scalar or compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `tangential_index` | real numeric; scalar or compatible arrays; single or double | no unit | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `roughness` | real numeric; scalar or compatible arrays; single or double | caller length | Root mean square surface height. | Finite and at least 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. The result is a complex amplitude coefficient, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.rough_transmission(0, struct('re', 1, 'im', 0), struct('re', 1.5, 'im', 0), 0, 550, 2);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.80005220457 im 0
```

**Method:** It uses the roughness transmission factor.

### `slab_reflectance`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Call:** `out = ricemath.thinfilm.slab_reflectance(polarization, ambient, slab, exit, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `slab` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `exit` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium behind the plate. | No unit. A finite number above 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. A nonpositive incident power flux or a bounce series that does not converge has no value. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.slab_reflectance(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), 1.5, 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0340948289725 
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Call:** `out = ricemath.thinfilm.slab_transmittance(polarization, ambient, slab, exit, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar or compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `slab` | struct: index, thickness; scalar or compatible arrays; single or double | index: no unit; thickness: caller length | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. | One layer: index.re > 0, index.im >= 0, thickness >= 0, all finite. Use full real components. |
| `exit` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium behind the plate. | No unit. A finite number above 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. A nonpositive incident power flux or a bounce series that does not converge has no value. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.slab_transmittance(0, 1, struct('index', struct('re', 1.38, 'im', 0), 'thickness', 100), 1.5, 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.965905171027 
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### `stack_absorptance`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Call:** `out = ricemath.thinfilm.stack_absorptance(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1: one minus the reflectance minus the transmittance. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_absorptance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0318098964921 
```

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `stack_absorption_density`

**In plain words:** Tells you how much light power a layer absorbs per unit of depth at one position.

**Call:** `out = ricemath.thinfilm.stack_absorption_density(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `layer` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Zero-based layer index. | Whole number from 0 to the number of layers minus 1; at most 63. Use full real components. |
| `depth` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | Depth from the top of the selected layer. | Finite, from 0 to that layer thickness. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is absorbed power per length divided by incoming power. Its unit is the inverse of the thickness unit. The unit is inverse caller length.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_absorption_density(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4, 0, 50);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0 
```

**Method:** It takes the negative analytic derivative of the net normal power flux.

### `stack_ellipsometric_angles`

**In plain words:** Tells you the two ellipsometer angles of a stack of films.

**Call:** `out = ricemath.thinfilm.stack_ellipsometric_angles(ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [psi, delta] in radians. psi is in [0, pi/2]; delta is in [-pi, pi]. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The angles have no value if either reflection coefficient is zero. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_ellipsometric_angles(1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.785258126874 -3.12933943385 
```

**Method:** It calculates the P and S stack reflection coefficients and their size ratio and phase difference.

### `stack_flux_at`

**In plain words:** Tells you how much light power flows forward at a depth inside one layer.

**Call:** `out = ricemath.thinfilm.stack_flux_at(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `layer` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Zero-based layer index. | Whole number from 0 to the number of layers minus 1; at most 63. Use full real components. |
| `depth` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | Depth from the top of the selected layer. | Finite, from 0 to that layer thickness. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is the net power flux divided by incoming flux, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_flux_at(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4, 0, 50);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.956812353616 
```

**Method:** It calculates the net normal Poynting flux from the forward and backward waves.

### `stack_layer_absorptance`

**In plain words:** Tells you the share of incoming light power that one layer absorbs.

**Call:** `out = ricemath.thinfilm.stack_layer_absorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |
| `layer` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Zero-based layer index. | Whole number from 0 to the number of layers minus 1; at most 63. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is an absorbed power fraction, with no unit. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_layer_absorptance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4, 0);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0 
```

**Method:** It subtracts the net normal power flux at the bottom of the layer from that at the top.

### `stack_layer_absorptances`

**In plain words:** Tells you the share of incoming light power that each layer absorbs.

**Call:** `out = ricemath.thinfilm.stack_layer_absorptances(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A numeric column vector, one value per layer. The numeric class is the selected precision. The result is a column vector with one absorbed power fraction per layer, in ambient-to-substrate order. An empty stack returns a 0-by-1 vector. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_layer_absorptances(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0 0.0318098964921 
```

**Method:** It calculates the difference in net normal power flux across each layer.

### `stack_reflectance`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Call:** `out = ricemath.thinfilm.stack_reflectance(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_reflectance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.0431876463839 
```

**Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_reflection`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Call:** `out = ricemath.thinfilm.stack_reflection(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the amplitude reflection coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_reflection(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re 0.207426699598 im -0.012720482606
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Call:** `out = ricemath.thinfilm.stack_transmission(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A struct with numeric `re` and `im` fields for the real and imaginary parts. Both fields have the input shape. The numeric class is the selected precision. A complex number: the amplitude transmission coefficient. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_transmission(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('re %.12g im %.12g\n', out.re, out.im);
```
```text
re -0.766877916584 im -0.00731395756842
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmittance`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Call:** `out = ricemath.thinfilm.stack_transmittance(polarization, ambient, layers, substrate, wavelength, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | S or P polarization. | Use numeric 0 for S or 1 for P. Use full real components. |
| `ambient` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `layers` | struct with three matching vectors; single or double | index: no unit; thickness: caller length | Layers in ambient-to-substrate order. | At most 64. Matching vectors; re > 0, im >= 0, thickness >= 0, all finite. Empty vectors are valid. Use full real components. |
| `substrate` | struct: re, im numeric components; scalar for slice calls, otherwise compatible arrays; single or double | no unit | Complex refractive index. | Finite re > 0 and im >= 0. Use full real components. |
| `wavelength` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar for slice calls, otherwise compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. A number from 0 to 1. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.stack_transmittance(0, 1, struct('index', struct('re', [1.38 2.1], 'im', [0 0.02]), 'thickness', [100 70]), struct('re', 1.5, 'im', 0), 550, 0.4);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
0.925002457124 
```

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `tir_phase_difference`

**In plain words:** Tells you the difference between the P and S phase changes during total internal reflection.

**Call:** `out = ricemath.thinfilm.tir_phase_difference(incident, transmitted, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A real numeric array with the expanded input shape; a scalar for slice calls. The numeric class is the selected precision. The result is a phase difference in radians. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The transmitted index must be below the incident index, and the angle must be above the critical angle. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.tir_phase_difference(1.5, 1, 1);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
-0.746820374259 
```

**Method:** It subtracts the S phase shift from the P phase shift.

### `tir_phase_shifts`

**In plain words:** Tells you the phase changes of S and P light during total internal reflection.

**Call:** `out = ricemath.thinfilm.tir_phase_shifts(incident, transmitted, angle)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the first medium. | No unit. A finite number above 0. Use full real components. |
| `transmitted` | real numeric; scalar or compatible arrays; single or double | no unit | real refractive index of the second medium. | No unit. A finite number above 0. Use full real components. |
| `angle` | real numeric; scalar or compatible arrays; single or double | radian | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [s, p] phase shifts in radians. Angles and phases are in radians.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The transmitted index must be below the incident index, and the angle must be above the critical angle. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.tir_phase_shifts(1.5, 1, 1);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
-1.51983858185 -2.26665895611 
```

**Method:** It takes the arguments of the complex Fresnel reflection coefficients.

### `tristimulus`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Call:** `out = ricemath.thinfilm.tristimulus(spectrum, x_weights, y_weights, z_weights)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spectrum` | real row or column vector; single or double | no unit | reflectance or transmittance at each sample wavelength. | No unit. A list that is not empty, with finite numbers. Use full real components. |
| `x_weights` | real row or column vector; single or double | no unit | weights for X at the same wavelengths (colour-matching function times light source times step). | A list of the same length, with finite numbers. Use full real components. |
| `y_weights` | real row or column vector; single or double | no unit | the same for Y. | the same for Y. Use full real components. |
| `z_weights` | real row or column vector; single or double | no unit | the same for Z. | the same for Z. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Slice calls need vector slices and scalar other inputs.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.tristimulus([0.2 0.3 0.4], [0.3 0.5 0.2], [0.2 0.6 0.2], [0.6 0.3 0.1]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
29 30 25 
```

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `v_coat_thicknesses`

**In plain words:** Tells you the thicknesses of two clear layers that remove reflection at one wavelength.

**Call:** `out = ricemath.thinfilm.v_coat_thicknesses(ambient, outer, inner, substrate, wavelength)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | real numeric; scalar or compatible arrays; single or double | no unit | refractive index of the medium that the light comes from. | No unit. A finite number above 0. Use full real components. |
| `outer` | real numeric; scalar or compatible arrays; single or double | no unit | Real index of the layer next to the ambient. | Finite and above 0. Use full real components. |
| `inner` | real numeric; scalar or compatible arrays; single or double | no unit | Real index of the layer next to the substrate. | Finite and above 0. Use full real components. |
| `substrate` | real numeric; scalar or compatible arrays; single or double | no unit | Real refractive index. | Finite and above 0. Use full real components. |
| `wavelength` | real numeric; scalar or compatible arrays; single or double | caller length | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [outer, inner] thicknesses in the wavelength unit. The outer layer faces the ambient. The length unit is the caller length unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. The indices must admit a zero-reflection solution with both phases in (0, pi/2]. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.v_coat_thicknesses(1, 2.2, 1.38, 4, 550);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
38.3559378334 22.0429336134 
```

**Method:** It solves the two-layer zero-reflection equations for phases in (0, pi/2].

### `version`

**In plain words:** Tells you the version of the library that is loaded.

**Call:** `out = ricemath.thinfilm.version()`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No input | No limit |

**Result:** The result is a character row vector with no unit.

**Errors:** No numeric domain error. A missing gateway gives a MATLAB or Octave loader error; build the gateway and add its folder to the path.

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.version();
fprintf('%s\n', out);
```
```text
0.1.1
```

**Method:** It reads the version string from the loaded library.

### `xyz_from_cielab`

**In plain words:** Tells you the XYZ colour values from a CIELAB colour and its white light.

**Call:** `out = ricemath.thinfilm.xyz_from_cielab(lab, white)`.

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab` | real 3-element vector; single or double | no unit | CIELAB coordinates [L*, a*, b*]. | All finite. Use full real components. |
| `white` | real 3-element vector; single or double | no unit | the colour values of the white light. | Finite numbers above 0. Use full real components. |

Numeric inputs use `double` or `single`. Any `single` component selects single precision for the whole call.
Scalar components expand to compatible array shapes.

**Result:** A numeric array with the listed components along dimension 3. For scalar inputs, use `out(:)` to read them in order. The numeric class is the selected precision. The components are [X, Y, Z], in the scale of white. The result has no unit.

**Errors:** `ricemath:thinfilm:arguments` for a wrong argument count, type or shape; use the input table. `ricemath:thinfilm:invalid_input` for values outside the input limits; correct the named input. `ricemath:thinfilm:no_value` for a nonfinite or undefined result; change the physical inputs. Use the catch or two-output form in [Errors](#errors).

**Example:**

<!-- run-example -->
```matlab
out = ricemath.thinfilm.xyz_from_cielab([50 10 -20], [95.047 100 108.883]);
fprintf('%.12g ', out(:));
fprintf('\n');
```
```text
19.418157486 18.4186518512 32.5965227796 
```

**Method:** It reverses the CIE cube-root and linear formulas.

## Errors

`out = ricemath.thinfilm.function(...)` returns the numerical result or throws with identifier `ricemath:thinfilm:<kind_name>`, such as `ricemath:thinfilm:invalid_input` or `ricemath:thinfilm:no_value`. `[out, err] = ricemath.thinfilm.function(...)` returns `err = []` on success. On a C status failure it returns `out =
[]` and this call-owned error struct:

| Field | Meaning |
|---|---|
| `status` | Full encoded C status: kind + 256 * (position + 1) |
| `kind_name` | C kind name: `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown` |
| `field`, `reason` | Core argument name and native explanation |
| `message` | Same text as the one-output exception |
| `position` | Optional zero-based C argument position; inserted slice lengths count |
| `expected`, `found`, `index` | Optional `uint64` details, present only when set by C |
| `expected_value`, `found_value` | Optional double details, present only when set by C |

Shape, type, integer-conversion and argument failures before the core call can still throw in either form. Wrapper argument errors use `ricemath:thinfilm:arguments`; integer and polarization checks use `ricemath:thinfilm:invalid_input`. For an array failure no partial numerical result is returned. Error details belong
to each call; the C library stores no error state. `version()` has just one output and no error form. The C-only `rm_thinfilm_error_kind` and `rm_thinfilm_error_kind_name` helpers have no separate MATLAB function; the gateway places their decoded kind in `err`.


## Number types

Use full real numeric components. A native MATLAB complex value is not accepted.
Use `struct('re', n, 'im', k)` for a complex value.
All-double inputs select 64-bit arithmetic. Any single component selects 32-bit arithmetic.
The wrapper converts every component to that precision. Results use the same numeric class.
There is no `_f32` suffix. Avoid integer arrays; use single or double for numeric inputs.
In a fixed vector, components are elements, not separate independent calls.
Fixed multi-component results use dimension 3. Slice buffer results are columns.

<!-- run-example -->
```matlab
out = ricemath.thinfilm.brewster_angle(single(1), single(1.5));
fprintf('%s %.8g\n', class(out), out);
```
```text
single 0.98279375
```

## Accuracy

For the same input bits and precision, the binding returns the same result bits as the Rust library, including signed zero.
Tests compare every numeric function in both precisions with a native library run.
The largest binding difference is zero bits. This measures conversion and call accuracy.
The original 30 functions were also compared with independent 60-digit calculations.
The largest measured error in that report is 46.499 times machine precision times the input-sensitivity scale, for double film transmittance.
Its allowed bound is 256 times that scale. The scale includes the result size and its sensitivity to input rounding. These are scaled errors, not relative percentages.
See the [numeric report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).
The core uses `libm` for transcendental functions.

## Release notes

### 0.1.1

The MATLAB and Octave binding is in this repository, in no package registry. Build it from a checkout.

### 0.1.0

The first core release calculates boundary, film, stack, thick-layer, angle, colour and quarter-wave results.
It supports single and double precision. Bad inputs return checked errors.

Read the full [release notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

Report problems on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

## Technical notes

The wrappers perform input conversion and shape handling, with no optical formulas. For the same input bits and precision, results have the Rust core's bits, including signed zero. The Rust core routes transcendental operations through `libm`. `matlab/tests/test_replay.m` compares every fixture-stream row in both
precisions against a native Rust run, checking result bits, status and error detail fields. This checks binding fidelity; independent oracle accuracy is covered by the core's [validation routes](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md#check-accuracy-and-validation).

## Lint and tests

Run `tools/gate.sh`. Its MATLAB steps check generated files with `python3 -I tools/matlab/gen_mex.py --check`, then run miss_hit `mh_style`, `mh_lint` and `mh_metric --ci` when installed, C gateway lint, MEX compilation and fixture replay. Lint exceptions require a reason and use only `%| pragma Justify(mh_metric,
"<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

To run the Octave suite after the build above:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_THINFILM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks that the following script equals the example file, compares its captured output line by line and checks every function from the generator's `--list` is named in this document. Its negative test changes one output line in memory and checks
the line diagnostic. `test_pkg.m` builds, installs, loads and calls the package in a temporary prefix and package list, verifies the installed functions are used, then uninstalls and removes its temporary folders with `onCleanup`. The new documentation and package tests run in under one minute.


The functions call the Rust core through one MEX gateway linked to the C static library.
The generated wrappers contain no optical formulas. MATLAB compilation and `checkcode` require separate MATLAB validation.
The Octave package builder requires Python and Cargo only at build time.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
