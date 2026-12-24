# ricemath-thinfilm, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This page is for MATLAB and Octave. The calls have the form `ricemath.thinfilm.<name>(...)`.

## Install

The package is in this repository. It is in no package registry and has no File Exchange upload. Build it from a checkout.

- **Supported:** Octave 8 or later, and MATLAB with `mex` and a C compiler (the MATLAB build uses the `-R2018a` option). The Octave package is tested on Linux. A prebuilt MEX file fits only the architecture and the MEX version of the machine that built it, so build it on each target machine.
- **You need:** Cargo, a C compiler, Python 3 (for the generated function list) and, for Octave, `mkoctfile`. Python and Cargo are build tools, not run-time dependencies.
- **Import line:** none. After you add the folders to the path (or load the Octave package), call `ricemath.thinfilm.<name>(...)` directly.

### Build and install with Octave

Octave 8 or later, `mkoctfile`, Cargo, a C compiler and Python 3 for the generated function list are required to build the package. From the repository root, the Linux build commands used by the gate are:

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
ricemath.thinfilm.version()
```

`build_pkg(out_dir, mex_file)` returns the absolute path to `ricemath-thinfilm-0.1.1.tar.gz`. It stages the source helpers, generated package namespace, supplied MEX binary, DESCRIPTION, INDEX from the generator's `--list`, and both licences beneath `out_dir`. It removes the staging directory on exit. The output must be outside the checkout, including through symlinks. Installation uses Octave's local package prefix; a later session needs only `pkg load ricemath-thinfilm`. Remove it with `pkg uninstall -local ricemath-thinfilm`. Python and Cargo are build requirements, not runtime package dependencies.

### Build with MATLAB

Build the C static library with Cargo as above. On Linux, run this in MATLAB from the repository root (adapt the native library and system link flags for other platforms):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_thinfilm_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_thinfilm_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

The gate does not run MATLAB: no MATLAB licence is available to it. MATLAB compilation and `checkcode` are owner validation steps (decision D54). The Octave package builder uses Octave packaging functions; MATLAB users add the helper, generated and MEX directories directly.


## Quick start

The first program makes calls in angles, coating design, film optics and colour. It also handles an undefined critical angle with the two-output form. It is the file [matlab/examples/example.m](https://github.com/ricemath/ricemath-thinfilm/blob/main/matlab/examples/example.m). All printed numbers use `%.12g`. Lengths are in nanometres and angles are in radians.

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

The next program shows an error. A bad input throws an error with an identifier. The program catches it and prints the identifier.

**Error example:**

```matlab
try
    ricemath.thinfilm.brewster_angle(-1, 1.5);
catch err
    disp(err.identifier);
end
```

```text
ricemath:thinfilm:invalid_input
```

## Functions

All calls use `ricemath.thinfilm.<name>(...)`. Lengths and the vacuum wavelength share one unit that you choose. Angles are in radians. Indices and power fractions have no unit. Passive indices are `n + i*k` with `n > 0` and `k >= 0`, in the time convention `exp(-i*omega*t)`. Colour weights and material indices are inputs that you give.

| Function | MATLAB call | Result |
|---|---|---|
| [`normal_index`](#normal_index) | `ricemath.thinfilm.normal_index(index, tangential_index)` | `re`, `im` |
| [`fresnel_reflection`](#fresnel_reflection) | `ricemath.thinfilm.fresnel_reflection(polarization, incident, transmitted, tangential_index)` | `re`, `im` |
| [`fresnel_transmission`](#fresnel_transmission) | `ricemath.thinfilm.fresnel_transmission(polarization, incident, transmitted, tangential_index)` | `re`, `im` |
| [`interface_reflectance`](#interface_reflectance) | `ricemath.thinfilm.interface_reflectance(polarization, incident, transmitted, tangential_index)` | real numeric array |
| [`interface_transmittance`](#interface_transmittance) | `ricemath.thinfilm.interface_transmittance(polarization, incident, transmitted, tangential_index)` | real numeric array |
| [`brewster_angle`](#brewster_angle) | `ricemath.thinfilm.brewster_angle(incident, transmitted)` | real numeric array |
| [`critical_angle`](#critical_angle) | `ricemath.thinfilm.critical_angle(incident, transmitted)` | real numeric array |
| [`refraction_angle`](#refraction_angle) | `ricemath.thinfilm.refraction_angle(incident, transmitted, angle)` | real numeric array |
| [`film_reflection`](#film_reflection) | `ricemath.thinfilm.film_reflection(polarization, ambient, film, substrate, wavelength, angle)` | `re`, `im` |
| [`film_transmission`](#film_transmission) | `ricemath.thinfilm.film_transmission(polarization, ambient, film, substrate, wavelength, angle)` | `re`, `im` |
| [`film_reflectance`](#film_reflectance) | `ricemath.thinfilm.film_reflectance(polarization, ambient, film, substrate, wavelength, angle)` | real numeric array |
| [`film_transmittance`](#film_transmittance) | `ricemath.thinfilm.film_transmittance(polarization, ambient, film, substrate, wavelength, angle)` | real numeric array |
| [`internal_transmittance`](#internal_transmittance) | `ricemath.thinfilm.internal_transmittance(layer, tangential_index, wavelength)` | real numeric array |
| [`cascade_reflectance`](#cascade_reflectance) | `ricemath.thinfilm.cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)` | real numeric array |
| [`cascade_transmittance`](#cascade_transmittance) | `ricemath.thinfilm.cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)` | real numeric array |
| [`slab_reflectance`](#slab_reflectance) | `ricemath.thinfilm.slab_reflectance(polarization, ambient, slab, exit, wavelength, angle)` | real numeric array |
| [`slab_transmittance`](#slab_transmittance) | `ricemath.thinfilm.slab_transmittance(polarization, ambient, slab, exit, wavelength, angle)` | real numeric array |
| [`pseudo_dielectric`](#pseudo_dielectric) | `ricemath.thinfilm.pseudo_dielectric(r_p, r_s, ambient, angle)` | `re`, `im` |
| [`quarter_wave_thickness`](#quarter_wave_thickness) | `ricemath.thinfilm.quarter_wave_thickness(index, wavelength, tangential_index)` | real numeric array |
| [`bragg_reflectance`](#bragg_reflectance) | `ricemath.thinfilm.bragg_reflectance(high, low, pairs, ambient, substrate)` | real numeric array |
| [`bragg_bandwidth`](#bragg_bandwidth) | `ricemath.thinfilm.bragg_bandwidth(high, low)` | real numeric array |
| [`ellipsometric_angles`](#ellipsometric_angles) | `ricemath.thinfilm.ellipsometric_angles(r_p, r_s)` | [psi, delta] (rad) |
| [`chromaticity`](#chromaticity) | `ricemath.thinfilm.chromaticity(xyz)` | [x, y] |
| [`cielab`](#cielab) | `ricemath.thinfilm.cielab(xyz, white)` | [L*, a*, b*] |
| [`stack_reflection`](#stack_reflection) | `ricemath.thinfilm.stack_reflection(polarization, ambient, layers, substrate, wavelength, angle)` | `re`, `im` |
| [`stack_transmission`](#stack_transmission) | `ricemath.thinfilm.stack_transmission(polarization, ambient, layers, substrate, wavelength, angle)` | `re`, `im` |
| [`stack_reflectance`](#stack_reflectance) | `ricemath.thinfilm.stack_reflectance(polarization, ambient, layers, substrate, wavelength, angle)` | real numeric array |
| [`stack_transmittance`](#stack_transmittance) | `ricemath.thinfilm.stack_transmittance(polarization, ambient, layers, substrate, wavelength, angle)` | real numeric array |
| [`stack_absorptance`](#stack_absorptance) | `ricemath.thinfilm.stack_absorptance(polarization, ambient, layers, substrate, wavelength, angle)` | real numeric array |
| [`tristimulus`](#tristimulus) | `ricemath.thinfilm.tristimulus(spectrum, x_weights, y_weights, z_weights)` | [X, Y, Z] |
| [`ideal_ar_index`](#ideal_ar_index) | `ricemath.thinfilm.ideal_ar_index(ambient, substrate)` | real numeric array |
| [`quarter_wave_ar_reflectance`](#quarter_wave_ar_reflectance) | `ricemath.thinfilm.quarter_wave_ar_reflectance(ambient, film, substrate)` | real numeric array |
| [`v_coat_thicknesses`](#v_coat_thicknesses) | `ricemath.thinfilm.v_coat_thicknesses(ambient, outer, inner, substrate, wavelength)` | [outer, inner] thickness |
| [`rho_from_angles`](#rho_from_angles) | `ricemath.thinfilm.rho_from_angles(psi, delta)` | `re`, `im` |
| [`ellipsometric_nsc`](#ellipsometric_nsc) | `ricemath.thinfilm.ellipsometric_nsc(psi, delta)` | [N, S, C] |
| [`pseudo_dielectric_from_angles`](#pseudo_dielectric_from_angles) | `ricemath.thinfilm.pseudo_dielectric_from_angles(psi, delta, ambient, angle)` | `re`, `im` |
| [`incoherent_stack_reflectance`](#incoherent_stack_reflectance) | `ricemath.thinfilm.incoherent_stack_reflectance(polarization, ambient, layers, exit, wavelength, angle)` | real numeric array |
| [`incoherent_stack_transmittance`](#incoherent_stack_transmittance) | `ricemath.thinfilm.incoherent_stack_transmittance(polarization, ambient, layers, exit, wavelength, angle)` | real numeric array |
| [`incoherent_stack_absorptance`](#incoherent_stack_absorptance) | `ricemath.thinfilm.incoherent_stack_absorptance(polarization, ambient, layers, exit, wavelength, angle)` | real numeric array |
| [`stack_layer_absorptance`](#stack_layer_absorptance) | `ricemath.thinfilm.stack_layer_absorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)` | real numeric array |
| [`stack_flux_at`](#stack_flux_at) | `ricemath.thinfilm.stack_flux_at(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` | real numeric array |
| [`stack_absorption_density`](#stack_absorption_density) | `ricemath.thinfilm.stack_absorption_density(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` | real numeric array |
| [`stack_layer_absorptances`](#stack_layer_absorptances) | `ricemath.thinfilm.stack_layer_absorptances(polarization, ambient, layers, substrate, wavelength, angle)` | column: one absorptance per layer |
| [`stack_ellipsometric_angles`](#stack_ellipsometric_angles) | `ricemath.thinfilm.stack_ellipsometric_angles(ambient, layers, substrate, wavelength, angle)` | [psi, delta] (rad) |
| [`tir_phase_shifts`](#tir_phase_shifts) | `ricemath.thinfilm.tir_phase_shifts(incident, transmitted, angle)` | [s, p] (rad) |
| [`tir_phase_difference`](#tir_phase_difference) | `ricemath.thinfilm.tir_phase_difference(incident, transmitted, angle)` | real numeric array |
| [`penetration_depth`](#penetration_depth) | `ricemath.thinfilm.penetration_depth(incident, transmitted, angle, wavelength)` | real numeric array |
| [`xyz_from_cielab`](#xyz_from_cielab) | `ricemath.thinfilm.xyz_from_cielab(lab, white)` | [X, Y, Z] |
| [`cielch`](#cielch) | `ricemath.thinfilm.cielch(lab)` | [L*, C*, h] (h in rad) |
| [`delta_e76`](#delta_e76) | `ricemath.thinfilm.delta_e76(lab1, lab2)` | real numeric array |
| [`delta_e2000`](#delta_e2000) | `ricemath.thinfilm.delta_e2000(lab1, lab2)` | real numeric array |
| [`rough_reflection`](#rough_reflection) | `ricemath.thinfilm.rough_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)` | `re`, `im` |
| [`debye_waller_reflection`](#debye_waller_reflection) | `ricemath.thinfilm.debye_waller_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)` | `re`, `im` |
| [`rough_transmission`](#rough_transmission) | `ricemath.thinfilm.rough_transmission(polarization, incident, transmitted, tangential_index, wavelength, roughness)` | `re`, `im` |
| [`rough_interface_reflectance`](#rough_interface_reflectance) | `ricemath.thinfilm.rough_interface_reflectance(polarization, incident, transmitted, tangential_index, wavelength, roughness)` | real numeric array |
| [`film_phase_thickness`](#film_phase_thickness) | `ricemath.thinfilm.film_phase_thickness(ambient, film, wavelength, angle)` | `re`, `im` |
| [`film_extremum_wavelength`](#film_extremum_wavelength) | `ricemath.thinfilm.film_extremum_wavelength(ambient, film_index, thickness, angle, order)` | real numeric array |
| [`film_thickness_from_fringes`](#film_thickness_from_fringes) | `ricemath.thinfilm.film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, wavelength_2)` | real numeric array |
| [`version`](#version) | `ricemath.thinfilm.version()` | character string |

### Words to know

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

### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `ricemath.thinfilm.normal_index(index, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `index` | struct (complex) | none | complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |

- **Result:** A complex number: the index of the wave along the normal. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. The result is not finite. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.normal_index(struct('re', 1.5, 'im', 0.1), 0.3);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  1.46983491158 0.102052277312
  ```
- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `ricemath.thinfilm.fresnel_reflection(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |

- **Result:** A complex number: the Fresnel amplitude reflection coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.fresnel_reflection(0, struct('re', 1, 'im', 0), struct('re', ...
      1.5, 'im', 0), 0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.2 0
  ```
- **Method:** It uses the Fresnel formulas with the normal indices of the two media.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `ricemath.thinfilm.fresnel_transmission(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |

- **Result:** A complex number: the Fresnel amplitude transmission coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.fresnel_transmission(0, struct('re', 1, 'im', 0), struct('re', ...
      1.5, 'im', 0), 0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  0.8 0
  ```
- **Method:** It uses the Fresnel formulas with the normal indices of the two media.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `ricemath.thinfilm.interface_reflectance(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.interface_reflectance(0, struct('re', 1, 'im', 0), struct('re', ...
      1.5, 'im', 0), 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.04
  ```
- **Method:** It takes the square of the size of the Fresnel reflection coefficient.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `ricemath.thinfilm.interface_transmittance(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.interface_transmittance(0, struct('re', 1, 'im', 0), ...
      struct('re', 1.5, 'im', 0), 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.96
  ```
- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `ricemath.thinfilm.brewster_angle(incident, transmitted)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | real refractive index of the first medium. No unit. A finite number above 0. |
  | `transmitted` | double (real) | none | real refractive index of the second medium. No unit. A finite number above 0. |

- **Result:** The angle in radians, above 0 and below pi/2. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.brewster_angle(1, 1.5);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.982793723247
  ```
- **Method:** It takes the arctangent of the ratio of the two indices.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `ricemath.thinfilm.critical_angle(incident, transmitted)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | real refractive index of the first medium. No unit. A finite number above 0. |
  | `transmitted` | double (real) | none | real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`. |

- **Result:** The angle in radians, above 0 and below pi/2. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.critical_angle(1.5, 1);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.729727656227
  ```
- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `ricemath.thinfilm.refraction_angle(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | real refractive index of the first medium. No unit. A finite number above 0. |
  | `transmitted` | double (real) | none | real refractive index of the second medium. No unit. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** The angle of the bent ray in radians, from the normal. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.refraction_angle(1, 1.5, 0.5);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.325325285223
  ```
- **Method:** It uses Snell's law, which links the two angles and the two indices.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `ricemath.thinfilm.film_reflection(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A complex number: the amplitude reflection coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_reflection(0, 1, struct('index', struct('re', 1.38, 'im', ...
      0), 'thickness', 99.6), struct('re', 1.5, 'im', 0), 550, 0.3);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.128036814206 -0.00317115564413
  ```
- **Method:** It adds the reflections inside the film with the Airy formula.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `ricemath.thinfilm.film_transmission(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A complex number: the amplitude transmission coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_transmission(0, 1, struct('index', struct('re', 1.38, ...
      'im', 0), 'thickness', 99.6), struct('re', 1.5, 'im', 0), 550, 0.3);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  0.0300266366888 0.798789971223
  ```
- **Method:** It adds the transmitted waves inside the film with the Airy formula.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `ricemath.thinfilm.film_reflectance(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1: the share of the light power that is reflected. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_reflectance(0, 1, struct('index', struct('re', 1.38, 'im', ...
      0), 'thickness', 99.6), struct('re', 1.5, 'im', 0), 550, 0.3);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.01640348202
  ```
- **Method:** It takes the square of the size of the Airy reflection coefficient.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `ricemath.thinfilm.film_transmittance(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1: the share of the light power that goes through. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_transmittance(0, 1, struct('index', struct('re', 1.38, ...
      'im', 0), 'thickness', 99.6), struct('re', 1.5, 'im', 0), 550, 0.3);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.98359651798
  ```
- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `ricemath.thinfilm.internal_transmittance(layer, tangential_index, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `layer` | struct (layer) | thickness in length | a layer with a complex index and a thickness (limits as for a film). Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.internal_transmittance(struct('index', struct('re', 1.5, 'im', ...
      0.001), 'thickness', 1000000), 0, 550);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  1.19471105167e-10
  ```
- **Method:** It takes the exponential of minus the absorption along the path in the layer.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `ricemath.thinfilm.cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `front_reflectance` | double (real) | none | reflectance of the front surface from outside. A finite number from 0 to 1. |
  | `front_transmittance` | double (real) | none | transmittance of the front surface from outside. A finite number from 0 to 1. |
  | `front_reflectance_back` | double (real) | none | reflectance of the front surface from inside. A finite number from 0 to 1. |
  | `front_transmittance_back` | double (real) | none | transmittance of the front surface from inside. A finite number from 0 to 1. |
  | `back_reflectance` | double (real) | none | reflectance of the back surface from inside. A finite number from 0 to 1. |
  | `internal` | double (real) | none | internal transmittance of the layer. A finite number from 0 to 1. |

- **Result:** A number: the total reflectance. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is not finite or is outside 0 to 1. The result is not finite. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0698985885708
  ```
- **Method:** It adds the power of all bounces between the two surfaces.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `ricemath.thinfilm.cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `front_transmittance` | double (real) | none | transmittance of the front surface from outside. A finite number from 0 to 1. |
  | `front_reflectance_back` | double (real) | none | reflectance of the front surface from inside. A finite number from 0 to 1. |
  | `back_reflectance` | double (real) | none | reflectance of the back surface from inside. A finite number from 0 to 1. |
  | `back_transmittance` | double (real) | none | transmittance of the back surface from inside. A finite number from 0 to 1. |
  | `internal` | double (real) | none | internal transmittance of the layer. A finite number from 0 to 1. |

- **Result:** A number: the total transmittance. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is not finite or is outside 0 to 1. The result is not finite. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.830516349189
  ```
- **Method:** It adds the power of all bounces between the two surfaces.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `ricemath.thinfilm.slab_reflectance(polarization, ambient, slab, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `slab` | struct (layer) | thickness in length | the plate, with a complex index and a thickness (limits as for a film). Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `exit` | double (real) | none | refractive index of the medium behind the plate. No unit. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.slab_reflectance(0, 1, struct('index', struct('re', 1.5, 'im', ...
      0.001), 'thickness', 1000000), 1, 550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0400001536
  ```
- **Method:** It adds the power of all bounces between the two faces of the plate.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `ricemath.thinfilm.slab_transmittance(polarization, ambient, slab, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `slab` | struct (layer) | thickness in length | the plate, with a complex index and a thickness (limits as for a film). Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `exit` | double (real) | none | refractive index of the medium behind the plate. No unit. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.slab_transmittance(0, 1, struct('index', struct('re', 1.5, ...
      'im', 0.001), 'thickness', 1000000), 1, 550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  1.10104584224e-10
  ```
- **Method:** It adds the power of all bounces between the two faces of the plate.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `ricemath.thinfilm.pseudo_dielectric(r_p, r_s, ambient, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `r_p` | struct (complex) | none | complex reflection coefficient for P light. Finite parts. Pass `struct('re', n, 'im', k)`. |
  | `r_s` | struct (complex) | none | complex reflection coefficient for S light. Finite parts. It is not 0. Pass `struct('re', n, 'im', k)`. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `angle` | double (real) | radian | angle of incidence in radians. Above 0 and less than pi/2. |

- **Result:** A complex number: the pseudo dielectric function. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.pseudo_dielectric(struct('re', 0.3, 'im', -0.2), struct('re', ...
      -0.5, 'im', 0.1), 1, 1.0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -1.14676761647 -25.006005061
  ```
- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `ricemath.thinfilm.quarter_wave_thickness(index, wavelength, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `index` | struct (complex) | none | refractive index of the layer. No unit. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `tangential_index` | double (real) | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. |

- **Result:** The thickness, in the same length unit as the wavelength. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.quarter_wave_thickness(1.38, 550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  99.6376811594
  ```
- **Method:** It divides the wavelength by four times the normal index.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `ricemath.thinfilm.bragg_reflectance(high, low, pairs, ambient, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `high` | double (real) | none | index of the high-index layer, next to the ambient. A finite number above 0. |
  | `low` | double (real) | none | index of the low-index layer. A finite number above 0. |
  | `pairs` | double (whole number) | none | number of layer pairs. A whole number, 0 or more. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `substrate` | double (real) | none | real refractive index of the substrate. A finite number above 0. |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.bragg_reflectance(2.3, 1.38, 4, 1, 1.5);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.956196701781
  ```
- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `ricemath.thinfilm.bragg_bandwidth(high, low)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `high` | double (real) | none | index of the high-index layer. A finite number above 0. |
  | `low` | double (real) | none | index of the low-index layer. A finite number above 0. |

- **Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.bragg_bandwidth(2.3, 1.38);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.321722493021
  ```
- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

---
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `ricemath.thinfilm.ellipsometric_angles(r_p, r_s)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `r_p` | struct (complex) | none | complex reflection coefficient for P light. Finite parts. It is not 0. Pass `struct('re', n, 'im', k)`. |
  | `r_s` | struct (complex) | none | complex reflection coefficient for S light. Finite parts. It is not 0. Pass `struct('re', n, 'im', k)`. |

- **Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. MATLAB form: [psi, delta] (rad).
- **Errors:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.ellipsometric_angles(struct('re', 0.3, 'im', -0.2), ...
      struct('re', -0.5, 'im', 0.1));
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.61547970867 2.75098560989
  ```
- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `ricemath.thinfilm.chromaticity(xyz)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `xyz` | double vector, 3 values | none | the three colour values `[X, Y, Z]`. Finite numbers. |

- **Result:** Two numbers `[x, y]`. MATLAB form: [x, y].
- **Errors:** A value is not finite. X + Y + Z is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.chromaticity([95 100 109]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.3125 0.328947368421
  ```
- **Method:** It divides X and Y by the sum X + Y + Z.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `ricemath.thinfilm.cielab(xyz, white)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `xyz` | double vector, 3 values | none | the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more. |
  | `white` | double vector, 3 values | none | the colour values of the white light. Finite numbers above 0. |

- **Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. MATLAB form: [L*, a*, b*].
- **Errors:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.cielab([95 100 109], [95.047 100 108.883]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  100 -0.0824289547511 -0.0716108836281
  ```
- **Method:** It applies the CIE cube-root formula to each value divided by the white value.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `ricemath.thinfilm.stack_reflection(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A complex number: the amplitude reflection coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_reflection(0, 1, struct('index', struct('re', [2.4 1.38], ...
      'im', [0 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), 550, 0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.638784545638 -6.27065037331e-05
  ```
- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `ricemath.thinfilm.stack_transmission(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A complex number: the amplitude transmission coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_transmission(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.62820071712 0.000243360708428
  ```
- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `ricemath.thinfilm.stack_reflectance(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_reflectance(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.408045699678
  ```
- **Method:** It takes the square of the size of the stack reflection coefficient.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `ricemath.thinfilm.stack_transmittance(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_transmittance(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.591954300322
  ```
- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `ricemath.thinfilm.stack_absorptance(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). |

- **Result:** A number from 0 to 1: one minus the reflectance minus the transmittance. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_absorptance(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0.3);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0447894722999
  ```
- **Method:** It subtracts the reflected and the transmitted power from the incoming power.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `ricemath.thinfilm.tristimulus(spectrum, x_weights, y_weights, z_weights)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `spectrum` | double vector | none | reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers. |
  | `x_weights` | double vector | none | weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers. |
  | `y_weights` | double vector | none | the same for Y. |
  | `z_weights` | double vector | none | the same for Z. |

- **Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. MATLAB form: [X, Y, Z].
- **Errors:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.tristimulus([0.2 0.5 0.8 0.5], [0.1 0.3 0.6 0.2], ...
      [0.0 0.5 0.9 0.1], [0.5 0.2 0.0 0.0]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  50 68 13.3333333333
  ```
- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `ideal_ar_index`

- **In plain words:** Tells you the index that a single anti-reflection film needs on a substrate. You need it to choose a coating material.
- **Call:** `ricemath.thinfilm.ideal_ar_index(ambient, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `substrate` | double (real) | none | refractive index of the material under the layers. A finite number above 0. |

- **Result:** The film index, no unit. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.ideal_ar_index(1, 1.5);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  1.22474487139
  ```
- **Method:** It takes the square root of the product of the ambient and substrate indices.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `quarter_wave_ar_reflectance`

- **In plain words:** Tells you how much light a quarter-wave film reflects at the design wavelength. You need it to check an anti-reflection coating.
- **Call:** `ricemath.thinfilm.quarter_wave_ar_reflectance(ambient, film, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | refractive index of the film. A finite number above 0. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `substrate` | double (real) | none | refractive index of the material under the layers. A finite number above 0. |

- **Result:** Power reflectance, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.quarter_wave_ar_reflectance(1, 1.38, 1.5);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0141104586418
  ```
- **Method:** It applies the closed form of a quarter-wave film at normal incidence.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `v_coat_thicknesses`

- **In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating of two layers. You need it to build a coating that reflects no light at one wavelength.
- **Call:** `ricemath.thinfilm.v_coat_thicknesses(ambient, outer, inner, substrate, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `outer` | double (real) | none | real index of the outer film. A finite number above 0. |
  | `inner` | double (real) | none | real index of the inner film. A finite number above 0. |
  | `substrate` | double (real) | none | refractive index of the material under the layers. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |

- **Result:** The two layer thicknesses [outer, inner], in the length unit of the wavelength. MATLAB form: [outer, inner] thickness.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.v_coat_thicknesses(1, 1.38, 1.7, 2.0, 550);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  85.4395850308 27.1116161465
  ```
- **Method:** It solves the zero-reflection condition of two layers at the design wavelength.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `rho_from_angles`

- **In plain words:** Turns the ellipsometric angles psi and delta into the complex ratio rho. You need it to convert a measurement.
- **Call:** `ricemath.thinfilm.rho_from_angles(psi, delta)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | double (real) | radian | ellipsometric angle psi. Radians. A finite number from 0 to pi/2. |
  | `delta` | double (real) | radian | ellipsometric angle delta. Radians. A finite number. |

- **Result:** The ratio rho. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.rho_from_angles(0.6, 1.2);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  0.247902277626 0.637642245523
  ```
- **Method:** It takes rho = tan(psi) times exp(i delta).
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `ellipsometric_nsc`

- **In plain words:** Turns the angles psi and delta into the values N, S and C. You need them to fit a model to a measurement.
- **Call:** `ricemath.thinfilm.ellipsometric_nsc(psi, delta)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | double (real) | radian | ellipsometric angle psi. Radians. A finite number from 0 to pi/2. |
  | `delta` | double (real) | radian | ellipsometric angle delta. Radians. A finite number. |

- **Result:** Three values [N, S, C], no unit. MATLAB form: [N, S, C].
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.ellipsometric_nsc(0.6, 1.2);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.362357754477 0.337731590276 0.868696857771
  ```
- **Method:** It takes N = cos(2 psi), S = sin(2 psi) sin(delta) and C = sin(2 psi) cos(delta).
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `pseudo_dielectric_from_angles`

- **In plain words:** Gives the pseudo-dielectric function from psi and delta. You need it to read a measurement as an effective material.
- **Call:** `ricemath.thinfilm.pseudo_dielectric_from_angles(psi, delta, ambient, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | double (real) | radian | ellipsometric angle psi. Radians. A finite number from 0 to pi/2. |
  | `delta` | double (real) | radian | ellipsometric angle delta. Radians. A finite number. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** The pseudo-dielectric function, no unit. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.pseudo_dielectric_from_angles(0.6, 1.2, 1, 1.0);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  0.109849515832 -0.604200081836
  ```
- **Method:** It converts psi and delta to rho and then applies the two-phase formula.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `incoherent_stack_reflectance`

- **In plain words:** Tells you the reflectance of a stack of thick layers that add power, not waves. You need it for thick plates in broad-band light.
- **Call:** `ricemath.thinfilm.incoherent_stack_reflectance(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `exit` | double (real) | none | real refractive index of the medium that the light leaves into. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** Power reflectance, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.incoherent_stack_reflectance(0, 1, struct('index', struct('re', ...
      [1.5 2], 'im', [0.01 0.02]), 'thickness', [1000000 500000]), 1, 550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0400153597542
  ```
- **Method:** It adds the light power between the layers, with the single-pass attenuation of each.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `incoherent_stack_transmittance`

- **In plain words:** Tells you the transmittance of a stack of thick layers that add power, not waves.
- **Call:** `ricemath.thinfilm.incoherent_stack_transmittance(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `exit` | double (real) | none | real refractive index of the medium that the light leaves into. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** Power transmittance, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.incoherent_stack_transmittance(0, 1, struct('index', ...
      struct('re', [1.5 2], 'im', [0.01 0.02]), 'thickness', [1000000 500000]), 1, 550, ...
      0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  2.93377000076e-199
  ```
- **Method:** It adds the light power between the layers, with the single-pass attenuation of each.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `incoherent_stack_absorptance`

- **In plain words:** Tells you the share of light that a stack of thick layers absorbs. You need it to find the heat in thick plates.
- **Call:** `ricemath.thinfilm.incoherent_stack_absorptance(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `exit` | double (real) | none | real refractive index of the medium that the light leaves into. A finite number above 0. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** Absorptance, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.incoherent_stack_absorptance(0, 1, struct('index', struct('re', ...
      [1.5 2], 'im', [0.01 0.02]), 'thickness', [1000000 500000]), 1, 550, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.959984640246
  ```
- **Method:** It takes 1 minus the incoherent reflectance and transmittance.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_layer_absorptance`

- **In plain words:** Tells you the share of the light that one chosen layer of a coherent stack absorbs. You need it to find where the light is lost.
- **Call:** `ricemath.thinfilm.stack_layer_absorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | refractive index of the material under the layers. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `layer` | double (whole number) | none | index of the layer in the list, counting from 0. A whole number, 0 or more, less than the number of layers. |

- **Result:** Absorptance of that layer, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_layer_absorptance(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0.3, 0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0447894722999
  ```
- **Method:** It takes the difference of the power flux at the two sides of the layer.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_flux_at`

- **In plain words:** Tells you the net light power flow at a depth inside one layer. You need it to follow the power through a stack.
- **Call:** `ricemath.thinfilm.stack_flux_at(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | refractive index of the material under the layers. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `layer` | double (whole number) | none | index of the layer in the list, counting from 0. A whole number, 0 or more, less than the number of layers. |
  | `depth` | double (real) | length | depth below the top of that layer. Same length unit as the thicknesses. At least 0 and at most the layer thickness. |

- **Result:** Net power flux at that depth, as a share of the incident power. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_flux_at(0, 1, struct('index', struct('re', [2.4 1.38], ...
      'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), 550, 0.3, ...
      0, 10);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.583012289982
  ```
- **Method:** It finds the fields at that depth and forms the net power flux.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_absorption_density`

- **In plain words:** Tells you how much light power the material absorbs per length at a depth inside one layer. You need it for solar cell and sensor design.
- **Call:** `ricemath.thinfilm.stack_absorption_density(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | refractive index of the material under the layers. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `layer` | double (whole number) | none | index of the layer in the list, counting from 0. A whole number, 0 or more, less than the number of layers. |
  | `depth` | double (real) | length | depth below the top of that layer. Same length unit as the thicknesses. At least 0 and at most the layer thickness. |

- **Result:** Absorbed power per length, as a share of the incident power. The length unit is the unit of the thicknesses. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_absorption_density(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0.3, 0, 10);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.000422754047487
  ```
- **Method:** It takes the absorption of the field intensity at that depth.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_layer_absorptances`

- **In plain words:** Tells you the absorbed share of every layer of a stack at once.
- **Call:** `ricemath.thinfilm.stack_layer_absorptances(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | refractive index of the material under the layers. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** One absorptance for each layer, in the order of the layers. MATLAB form: column: one absorptance per layer.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_layer_absorptances(0, 1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 0.3);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0447894722999 -1.11022302463e-16
  ```
- **Method:** It takes the absorptance of each layer from the flux at its two sides.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `stack_ellipsometric_angles`

- **In plain words:** Tells you the ellipsometric angles psi and delta that a stack gives. You need it to predict an ellipsometer reading.
- **Call:** `ricemath.thinfilm.stack_ellipsometric_angles(ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `layers` | struct (layer slice) | thickness in length | layers Pass one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, at most 64 layers. |
  | `substrate` | struct (complex) | none | refractive index of the material under the layers. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** Two values [psi, delta], in radians. MATLAB form: [psi, delta] (rad).
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.stack_ellipsometric_angles(1, struct('index', struct('re', ...
      [2.4 1.38], 'im', [0.05 0]), 'thickness', [57.3 99.6]), struct('re', 1.5, 'im', 0), ...
      550, 1.0);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.404362557855 3.09851011627
  ```
- **Method:** It forms the ratio of the P and S reflection coefficients of the stack.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `tir_phase_shifts`

- **In plain words:** Tells you the phase shift of S and P light in total internal reflection. You need it for prisms and light guides.
- **Call:** `ricemath.thinfilm.tir_phase_shifts(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | refractive index of the first medium. A finite number above 0. |
  | `transmitted` | double (real) | none | refractive index of the second medium. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** Two values [s, p], in radians. MATLAB form: [s, p] (rad).
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.tir_phase_shifts(1.5, 1, 0.9);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  -1.1690391258 -1.95860108714
  ```
- **Method:** It takes the phase of the Fresnel coefficients above the critical angle.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `tir_phase_difference`

- **In plain words:** Tells you the difference between the P and S phase shifts in total internal reflection. You need it to design a Fresnel rhomb.
- **Call:** `ricemath.thinfilm.tir_phase_difference(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | refractive index of the first medium. A finite number above 0. |
  | `transmitted` | double (real) | none | refractive index of the second medium. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** The phase difference, in radians. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.tir_phase_difference(1.5, 1, 0.9);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  -0.789561961337
  ```
- **Method:** It subtracts the S phase shift from the P phase shift.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `penetration_depth`

- **In plain words:** Tells you how deep the evanescent wave goes into the second medium in total internal reflection. You need it for sensors.
- **Call:** `ricemath.thinfilm.penetration_depth(incident, transmitted, angle, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | double (real) | none | refractive index of the first medium. A finite number above 0. |
  | `transmitted` | double (real) | none | refractive index of the second medium. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |

- **Result:** Depth, in the length unit of the wavelength. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.penetration_depth(1.5, 1, 0.9, 550);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  141.888463135
  ```
- **Method:** It takes the wavelength divided by 2 pi times the decay rate of the field.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `xyz_from_cielab`

- **In plain words:** Turns CIELAB values back into XYZ colour values. You need it to go back from a colour difference to a colour.
- **Call:** `ricemath.thinfilm.xyz_from_cielab(lab, white)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab` | double vector, 3 values | none | CIELAB values [L*, a*, b*]. Finite numbers. |
  | `white` | double vector, 3 values | none | white point [Xn, Yn, Zn]. Finite numbers above 0. |

- **Result:** Three values [X, Y, Z]. MATLAB form: [X, Y, Z].
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.xyz_from_cielab([50 20 -30], [95.047 100 108.883]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  21.4642895201 18.4186518512 40.4654395761
  ```
- **Method:** It inverts the CIELAB formulas for the given white point.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `cielch`

- **In plain words:** Turns CIELAB values into lightness, chroma and hue. You need it to describe a colour in polar form.
- **Call:** `ricemath.thinfilm.cielch(lab)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab` | double vector, 3 values | none | CIELAB values [L*, a*, b*]. Finite numbers. |

- **Result:** Three values [L*, C*, h]; h is in radians. MATLAB form: [L*, C*, h] (h in rad).
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.cielch([50 20 -30]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  50 36.0555127546 5.30039158393
  ```
- **Method:** It converts a* and b* to a length and an angle.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `delta_e76`

- **In plain words:** Tells you how far apart two colours are, with the simple CIE 1976 distance.
- **Call:** `ricemath.thinfilm.delta_e76(lab1, lab2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab1` | double vector, 3 values | none | first CIELAB colour [L*, a*, b*]. Finite numbers. |
  | `lab2` | double vector, 3 values | none | second CIELAB colour [L*, a*, b*]. Finite numbers. |

- **Result:** The colour distance, no unit. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.delta_e76([50 20 -30], [55 25 -20]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  12.2474487139
  ```
- **Method:** It takes the straight distance in CIELAB space.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `delta_e2000`

- **In plain words:** Tells you how far apart two colours look, with the CIEDE2000 formula. You need it for tolerances in colour work.
- **Call:** `ricemath.thinfilm.delta_e2000(lab1, lab2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab1` | double vector, 3 values | none | first CIELAB colour [L*, a*, b*]. Finite numbers. |
  | `lab2` | double vector, 3 values | none | second CIELAB colour [L*, a*, b*]. Finite numbers. |

- **Result:** The colour distance, no unit. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.delta_e2000([50 2.6772 -79.7751], [50 0 -82.7485]);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  2.04245968016
  ```
- **Method:** It applies the CIEDE2000 equations.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `rough_reflection`

- **In plain words:** Tells you the reflected light wave at a rough boundary. You need it when a surface is not perfectly flat.
- **Call:** `ricemath.thinfilm.rough_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | refractive index of the first medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | refractive index of the second medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | ambient index times the sine of the angle of incidence. A finite number, 0 or more. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `roughness` | double (real) | length | root-mean-square height of the rough boundary. Same length unit as the wavelength. A finite number, 0 or more. |

- **Result:** The amplitude reflection coefficient of the rough boundary. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.rough_reflection(0, struct('re', 1, 'im', 0), struct('re', 1.5, ...
      'im', 0), 0, 550, 2);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.199687027937 0
  ```
- **Method:** It multiplies the Fresnel coefficient by a roughness factor.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `debye_waller_reflection`

- **In plain words:** Tells you the reflected light wave at a rough boundary with the Debye-Waller factor, the simple roughness model.
- **Call:** `ricemath.thinfilm.debye_waller_reflection(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | refractive index of the first medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | refractive index of the second medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | ambient index times the sine of the angle of incidence. A finite number, 0 or more. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `roughness` | double (real) | length | root-mean-square height of the rough boundary. Same length unit as the wavelength. A finite number, 0 or more. |

- **Result:** The amplitude reflection coefficient. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.debye_waller_reflection(0, struct('re', 1, 'im', 0), ...
      struct('re', 1.5, 'im', 0), 0, 550, 2);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  -0.199791297503 0
  ```
- **Method:** It multiplies the Fresnel coefficient by the Debye-Waller factor.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `rough_transmission`

- **In plain words:** Tells you the light wave that goes through a rough boundary.
- **Call:** `ricemath.thinfilm.rough_transmission(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | refractive index of the first medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | refractive index of the second medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | ambient index times the sine of the angle of incidence. A finite number, 0 or more. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `roughness` | double (real) | length | root-mean-square height of the rough boundary. Same length unit as the wavelength. A finite number, 0 or more. |

- **Result:** The amplitude transmission coefficient of the rough boundary. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.rough_transmission(0, struct('re', 1, 'im', 0), struct('re', ...
      1.5, 'im', 0), 0, 550, 2);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  0.80005220457 0
  ```
- **Method:** It multiplies the Fresnel coefficient by a roughness factor.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `rough_interface_reflectance`

- **In plain words:** Tells you the share of the light power that a rough boundary reflects.
- **Call:** `ricemath.thinfilm.rough_interface_reflectance(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | double (0 = S, 1 = P) | none | the way the light wave swings: 0 for S, 1 for P. |
  | `incident` | struct (complex) | none | refractive index of the first medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `transmitted` | struct (complex) | none | refractive index of the second medium. A finite number above 0. Pass `struct('re', n, 'im', k)`. |
  | `tangential_index` | double (real) | none | ambient index times the sine of the angle of incidence. A finite number, 0 or more. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `roughness` | double (real) | length | root-mean-square height of the rough boundary. Same length unit as the wavelength. A finite number, 0 or more. |

- **Result:** Power reflectance, from 0 to 1. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.rough_interface_reflectance(0, struct('re', 1, 'im', 0), ...
      struct('re', 1.5, 'im', 0), 0, 550, 2);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  0.0398749091263
  ```
- **Method:** It takes the square of the size of the rough reflection coefficient.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_phase_thickness`

- **In plain words:** Tells you the phase that the light gains in one pass through a film. You need it to see where the fringes are.
- **Call:** `ricemath.thinfilm.film_phase_thickness(ambient, film, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `film` | struct (layer) | thickness in length | refractive index of the film. A finite number above 0. Pass `struct('index', complex_struct, 'thickness', d)`. |
  | `wavelength` | double (real) | length (same as thicknesses) | wavelength of the light in vacuum. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |

- **Result:** The complex phase thickness of the film. MATLAB form: a struct with `re` and `im` fields.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_phase_thickness(1, struct('index', struct('re', 1.38, ...
      'im', 0), 'thickness', 99.6), 550, 0.3);
  fprintf('%.12g %.12g\n', out.re, out.im);
  ```

  ```text
  1.53377651764 0
  ```
- **Method:** It takes 2 pi times the film index and thickness, divided by the wavelength, with the angle correction.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_extremum_wavelength`

- **In plain words:** Tells you the wavelength of a maximum or minimum of the fringes of a film. You need it to predict the colour of a film.
- **Call:** `ricemath.thinfilm.film_extremum_wavelength(ambient, film_index, thickness, angle, order)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `film_index` | double (real) | none | real refractive index of the film. A finite number above 0. |
  | `thickness` | double (real) | length | thickness of the film. Finite, above 0. Same length unit as the wavelength. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `order` | double (real) | none | order of the extremum. A whole number, 1 or more. |

- **Result:** Wavelength, in the length unit of the thickness. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_extremum_wavelength(1, 1.38, 500, 0, 4);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  690
  ```
- **Method:** It solves the condition for the order of the fringe.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `film_thickness_from_fringes`

- **In plain words:** Tells you the thickness of a film from two neighbouring fringe extrema. You need it to measure a film with a spectrometer.
- **Call:** `ricemath.thinfilm.film_thickness_from_fringes(ambient, film_index, angle, wavelength_1, wavelength_2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | double (real) | none | refractive index of the medium that the light comes from. A finite number above 0. |
  | `film_index` | double (real) | none | real refractive index of the film. A finite number above 0. |
  | `angle` | double (real) | radian | angle of the light from the normal. At least 0 and less than pi/2. |
  | `wavelength_1` | double (real) | length | first wavelength of two neighbouring fringe extrema. Vacuum wavelength, a finite number above 0. |
  | `wavelength_2` | double (real) | length | second wavelength of two neighbouring fringe extrema. Vacuum wavelength, a finite number above 0. |

- **Result:** Thickness, in the length unit of the wavelengths. MATLAB form: a real numeric array of the broadcast shape.
- **Errors:** An input is outside the limits above, or the result is not a finite number. The error identifier is `ricemath:thinfilm:invalid_input` for a bad input and `ricemath:thinfilm:no_value` when the result has no value. A wrong number of arguments gives `ricemath:thinfilm:arguments`. Catch it with `try` and `catch` and read `err.identifier`, or call with two outputs and read the struct `err`. Correct the input that the Inputs table limits.
- **Example:**

  ```matlab
  out = ricemath.thinfilm.film_thickness_from_fringes(1, 1.5, 0, 600, 500);
  disp(strtrim(sprintf('%.12g ', out(:))));
  ```

  ```text
  1000
  ```
- **Method:** It takes the thickness from the spacing of the two wavelengths.
- **Single precision:** if any input is `single`, all inputs become `single` and the result is `single`. Otherwise the result is `double`.


### `version`

- **In plain words:** Gives the version of the library as text.
- **Call:** `ricemath.thinfilm.version()`
- **Inputs:** none.
- **Result:** a character string with the library version.
- **Errors:** none. This function has one output and no error form.
- **Example:**

  ```matlab
  disp(ricemath.thinfilm.version())
  ```

  ```text
  0.1.2
  ```
- **Method:** It reads the version string of the Rust core.


## Uncertainty

Plain calls do not change. You add uncertainty with one small change: give any argument of an in-scope function as a scalar struct with the fields `value` and `std_dev`. A plain number in the same call counts as exact (`std_dev` 0). The plain call and the uncertain call, side by side:

Plain call:

```matlab
angle = ricemath.thinfilm.brewster_angle(1.0, 1.5);
```

Uncertain call:

```matlab
incident = struct('value', 1.0, 'std_dev', 0.001);
result = ricemath.thinfilm.brewster_angle(incident, 1.5);
result.value      % the same bits as the plain call
result.std_dev    % 4.6154e-04
result.gradient   % outputs by inputs: [-0.4615 0.3077]
```

The result has `value`, `std_dev` and `gradient` (one row per output, one column per input, in the order of `result.inputs`). `unavailable` maps an output name to the reason when a jump leaves that output without a finite `std_dev`; that output is NaN and the other outputs are normal. A call with no output left gives an error. Near a limit the call gives the full result and calls `warning` with the identifier `ricemath:thinfilm:near_limit`. An array of structs is not supported and gives an error. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

**The inputs count as independent.** The output variance is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i,j)`, with `r` the identity. When your inputs are not independent, keep the gradient and build the variance with your own correlation matrix `r`:

```matlab
g = result.gradient(1, :);           % row of the output you need
u = [0.001 0.002];                   % std_dev of each input, in result.inputs order
r = [1 0.4; 0.4 1];                  % your correlation matrix
std_dev = sqrt((g .* u) * r * (g .* u)');
```

An `Uncertain` value of the RiceMath uncertain library is a handle held in a plain double in MATLAB. It cannot be recognized, so this library does not try to detect it: pass `value` and `std_dev` as a struct.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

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

- Use real numeric values of class `double` or `single`. A complex number is `struct('re', real_part, 'im', imaginary_part)`, not a native MATLAB complex value.
- A layer is `struct('index', complex_struct, 'thickness', d)`. A layer slice is one struct with equal-length vectors in `index.re`, `index.im` and `thickness`, with at most 64 layers. The first layer is on the ambient side. An empty stack has empty vectors.
- Polarization is the number `0` for S or `1` for P. Pair counts and layer indices are whole numbers, 0 or more. A layer index counts from 0.
- With all `double` inputs the library works in `f64`. If any input is `single`, the library converts all inputs to `single`, works in `f32` and returns `single`. There is no `_f32` suffix in MATLAB.
- A scalar input broadcasts over arrays of matching shape. Fixed vectors, for example XYZ, have the stated number of components. A fixed multi-component result is an array along the third dimension: use `out(:)` to read the components in the order given.
- Slice calls take matching real vectors, and the per-layer results are column vectors.

## Accuracy

The MATLAB code does no optics: it converts the inputs and calls the Rust core. For the same input bits and precision, MATLAB and Octave give the same bits as the Rust core, including the sign of zero. A test compares every one of the test rows, in both precisions, with a native Rust run: result bits, status and error details. The largest difference between the MATLAB result and the Rust result is zero.

The Rust core was checked against independent high-precision calculations. The largest measured error of `f64` is 46.499 and of `f32` is 28.494, in units of the machine epsilon times a scale of the case (limits 256 and 128). The worst case is `film_transmittance`.

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

- **Unreleased:** nothing yet.
- **0.1.1 (2026-12-09):** this page and the MATLAB and Octave functions are in the repository. They are in no package registry. Build them from a checkout. Every function works in `double` and `single`. The Octave package file is `ricemath-thinfilm-0.1.1.tar.gz`.
- **0.1.0 (2026-12-08):** first release of the Rust crate only. The MATLAB and Octave functions were not part of it.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).



## Technical notes

This part is for maintainers.

### Bits

The wrappers perform input conversion and shape handling, with no optical formulas. For the same input bits and precision, results have the Rust core's bits, including signed zero. The Rust core routes transcendental operations through `libm`. `matlab/tests/test_replay.m` compares every fixture-stream row in both
precisions against a native Rust run, checking result bits, status and error detail fields. This checks binding fidelity; independent accuracy is covered by the core's [validation routes](../README.md#check-accuracy-and-validation).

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

### Lint and tests

Run `tools/gate.sh`. Its MATLAB steps check generated files with `python3 -I tools/matlab/gen_mex.py --check`, then run miss_hit `mh_style`, `mh_lint` and `mh_metric --ci` when installed, C gateway lint, MEX compilation and fixture replay. Lint exceptions require a reason and use only `%| pragma Justify(mh_metric,
"<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

To run the Octave suite after the build above:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_THINFILM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks that the following script equals the example file, compares its captured output line by line and checks every function from the generator's `--list` is named in this document. Its negative test changes one output line in memory and checks
the line diagnostic. `test_pkg.m` builds, installs, loads and calls the package in a temporary prefix and package list, verifies the installed functions are used, then uninstalls and removes its temporary folders with `onCleanup`. The new documentation and package tests run in under one minute.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
