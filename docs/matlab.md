# MATLAB and Octave

## Status

The `ricemath.thinfilm` functions are not published. They call the Rust core through
one MEX gateway linked to the C static library. The Octave tarball contains that
prebuilt gateway and is specific to its host architecture and Octave MEX ABI.
Build it on each target platform; no File Exchange upload is part of this project.

## Build with Octave

Octave 8 or later, `mkoctfile`, Cargo, a C compiler and Python 3 for the generated
function list are required to build the package. From the repository root, the
Linux build commands used by the gate are:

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

`build_pkg(out_dir, mex_file)` returns the absolute path to
`ricemath-thinfilm-0.1.0.tar.gz`. It stages the source helpers, generated package
namespace, supplied MEX binary, DESCRIPTION, INDEX from the generator's `--list`,
and both licences beneath `out_dir`. It removes the staging directory on exit.
The output must be outside the checkout, including through symlinks. Installation
uses Octave's local package prefix; a later session needs only `pkg load
ricemath-thinfilm`. Remove it with `pkg uninstall -local ricemath-thinfilm`.
Python and Cargo are build requirements, not runtime package dependencies.

## Build with MATLAB

Build the C static library with Cargo as above. On Linux, run this in MATLAB
from the repository root (adapt the native library and system link flags for
other platforms):

```matlab-build
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_thinfilm_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_thinfilm_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

The gate does not run MATLAB: no MATLAB licence is available to it. MATLAB
compilation and `checkcode` are owner validation steps (decision D54).
The Octave package builder uses Octave packaging functions; MATLAB users add the
helper, generated and MEX directories directly.

## API

All calls use `ricemath.thinfilm.<name>(...)`. C exports in the table use the
`rm_thinfilm_` prefix; every numeric export also has an `_f32` twin. Double
components select f64. Any single component selects f32 and all components are
converted to single before dispatch. Results retain the selected class. There
is no MATLAB `_f32` suffix. `version()` returns a character string.

Use full, real numeric components. A complex value is
`struct('re', real_part, 'im', imaginary_part)`, rather than a native MATLAB
complex number. A layer is `struct('index', complex_struct, 'thickness', d)`.
Layer slices use one struct with vector `index.re`, `index.im` and `thickness`
fields of equal length, with at most 64 layers starting at the ambient side.
An empty stack has empty vectors. Polarization is numeric `0` for S or `1` for P;
pair counts and layer indices are nonnegative integer values in numeric inputs.
Layer indices passed to the C library are zero based.

Scalar inputs broadcast over compatible array shapes for nonslice calls. Fixed
vectors (for example XYZ) have the stated component count. Slice calls accept
matching real vectors and otherwise scalar inputs; returned per-layer buffers
are column vectors. Scalar results have the broadcast shape. Complex results
have `re` and `im` fields of that shape. Fixed multi-component results are
numeric arrays concatenated along the third dimension: for scalar arguments,
use `out(:)` to read components in the order listed below. There are no named
fields for fixed vectors.

Lengths and vacuum wavelength share one caller unit; angles are radians.
Indices and power fractions are dimensionless. Passive indices are `n + i*k`
with `n > 0`, `k >= 0`, using time convention `exp(-i*omega*t)`. Colour weights
and material indices are caller inputs. See the [C guide](c-api.md) and
[specifications](../spec/) for domains and the meaning of each result.

| C export (f64; append `_f32` for f32) | MATLAB call | Arguments in order | Result fields or components |
|---|---|---|---|
| `rm_thinfilm_bragg_bandwidth` | `ricemath.thinfilm.bragg_bandwidth(...)` | `high, low` | real numeric array |
| `rm_thinfilm_bragg_reflectance` | `ricemath.thinfilm.bragg_reflectance(...)` | `high, low, pairs, ambient, substrate` | real numeric array |
| `rm_thinfilm_brewster_angle` | `ricemath.thinfilm.brewster_angle(...)` | `incident, transmitted` | real numeric array |
| `rm_thinfilm_cascade_reflectance` | `ricemath.thinfilm.cascade_reflectance(...)` | `front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal` | real numeric array |
| `rm_thinfilm_cascade_transmittance` | `ricemath.thinfilm.cascade_transmittance(...)` | `front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal` | real numeric array |
| `rm_thinfilm_chromaticity` | `ricemath.thinfilm.chromaticity(...)` | `xyz` | [x, y] |
| `rm_thinfilm_cielab` | `ricemath.thinfilm.cielab(...)` | `xyz, white` | [L*, a*, b*] |
| `rm_thinfilm_cielch` | `ricemath.thinfilm.cielch(...)` | `lab` | [L*, C*, h] (h in rad) |
| `rm_thinfilm_critical_angle` | `ricemath.thinfilm.critical_angle(...)` | `incident, transmitted` | real numeric array |
| `rm_thinfilm_debye_waller_reflection` | `ricemath.thinfilm.debye_waller_reflection(...)` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | `re`, `im` |
| `rm_thinfilm_delta_e2000` | `ricemath.thinfilm.delta_e2000(...)` | `lab1, lab2` | real numeric array |
| `rm_thinfilm_delta_e76` | `ricemath.thinfilm.delta_e76(...)` | `lab1, lab2` | real numeric array |
| `rm_thinfilm_ellipsometric_angles` | `ricemath.thinfilm.ellipsometric_angles(...)` | `r_p, r_s` | [psi, delta] (rad) |
| `rm_thinfilm_ellipsometric_nsc` | `ricemath.thinfilm.ellipsometric_nsc(...)` | `psi, delta` | [N, S, C] |
| `rm_thinfilm_film_extremum_wavelength` | `ricemath.thinfilm.film_extremum_wavelength(...)` | `ambient, film_index, thickness, angle, order` | real numeric array |
| `rm_thinfilm_film_phase_thickness` | `ricemath.thinfilm.film_phase_thickness(...)` | `ambient, film, wavelength, angle` | `re`, `im` |
| `rm_thinfilm_film_reflectance` | `ricemath.thinfilm.film_reflectance(...)` | `polarization, ambient, film, substrate, wavelength, angle` | real numeric array |
| `rm_thinfilm_film_reflection` | `ricemath.thinfilm.film_reflection(...)` | `polarization, ambient, film, substrate, wavelength, angle` | `re`, `im` |
| `rm_thinfilm_film_thickness_from_fringes` | `ricemath.thinfilm.film_thickness_from_fringes(...)` | `ambient, film_index, angle, wavelength_1, wavelength_2` | real numeric array |
| `rm_thinfilm_film_transmission` | `ricemath.thinfilm.film_transmission(...)` | `polarization, ambient, film, substrate, wavelength, angle` | `re`, `im` |
| `rm_thinfilm_film_transmittance` | `ricemath.thinfilm.film_transmittance(...)` | `polarization, ambient, film, substrate, wavelength, angle` | real numeric array |
| `rm_thinfilm_fresnel_reflection` | `ricemath.thinfilm.fresnel_reflection(...)` | `polarization, incident, transmitted, tangential_index` | `re`, `im` |
| `rm_thinfilm_fresnel_transmission` | `ricemath.thinfilm.fresnel_transmission(...)` | `polarization, incident, transmitted, tangential_index` | `re`, `im` |
| `rm_thinfilm_ideal_ar_index` | `ricemath.thinfilm.ideal_ar_index(...)` | `ambient, substrate` | real numeric array |
| `rm_thinfilm_incoherent_stack_absorptance` | `ricemath.thinfilm.incoherent_stack_absorptance(...)` | `polarization, ambient, layers, exit, wavelength, angle` | real numeric array |
| `rm_thinfilm_incoherent_stack_reflectance` | `ricemath.thinfilm.incoherent_stack_reflectance(...)` | `polarization, ambient, layers, exit, wavelength, angle` | real numeric array |
| `rm_thinfilm_incoherent_stack_transmittance` | `ricemath.thinfilm.incoherent_stack_transmittance(...)` | `polarization, ambient, layers, exit, wavelength, angle` | real numeric array |
| `rm_thinfilm_interface_reflectance` | `ricemath.thinfilm.interface_reflectance(...)` | `polarization, incident, transmitted, tangential_index` | real numeric array |
| `rm_thinfilm_interface_transmittance` | `ricemath.thinfilm.interface_transmittance(...)` | `polarization, incident, transmitted, tangential_index` | real numeric array |
| `rm_thinfilm_internal_transmittance` | `ricemath.thinfilm.internal_transmittance(...)` | `layer, tangential_index, wavelength` | real numeric array |
| `rm_thinfilm_normal_index` | `ricemath.thinfilm.normal_index(...)` | `index, tangential_index` | `re`, `im` |
| `rm_thinfilm_penetration_depth` | `ricemath.thinfilm.penetration_depth(...)` | `incident, transmitted, angle, wavelength` | real numeric array |
| `rm_thinfilm_pseudo_dielectric` | `ricemath.thinfilm.pseudo_dielectric(...)` | `r_p, r_s, ambient, angle` | `re`, `im` |
| `rm_thinfilm_pseudo_dielectric_from_angles` | `ricemath.thinfilm.pseudo_dielectric_from_angles(...)` | `psi, delta, ambient, angle` | `re`, `im` |
| `rm_thinfilm_quarter_wave_ar_reflectance` | `ricemath.thinfilm.quarter_wave_ar_reflectance(...)` | `ambient, film, substrate` | real numeric array |
| `rm_thinfilm_quarter_wave_thickness` | `ricemath.thinfilm.quarter_wave_thickness(...)` | `index, wavelength, tangential_index` | real numeric array |
| `rm_thinfilm_refraction_angle` | `ricemath.thinfilm.refraction_angle(...)` | `incident, transmitted, angle` | real numeric array |
| `rm_thinfilm_rho_from_angles` | `ricemath.thinfilm.rho_from_angles(...)` | `psi, delta` | `re`, `im` |
| `rm_thinfilm_rough_interface_reflectance` | `ricemath.thinfilm.rough_interface_reflectance(...)` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | real numeric array |
| `rm_thinfilm_rough_reflection` | `ricemath.thinfilm.rough_reflection(...)` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | `re`, `im` |
| `rm_thinfilm_rough_transmission` | `ricemath.thinfilm.rough_transmission(...)` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | `re`, `im` |
| `rm_thinfilm_slab_reflectance` | `ricemath.thinfilm.slab_reflectance(...)` | `polarization, ambient, slab, exit, wavelength, angle` | real numeric array |
| `rm_thinfilm_slab_transmittance` | `ricemath.thinfilm.slab_transmittance(...)` | `polarization, ambient, slab, exit, wavelength, angle` | real numeric array |
| `rm_thinfilm_stack_absorptance` | `ricemath.thinfilm.stack_absorptance(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | real numeric array |
| `rm_thinfilm_stack_absorption_density` | `ricemath.thinfilm.stack_absorption_density(...)` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | real numeric array |
| `rm_thinfilm_stack_ellipsometric_angles` | `ricemath.thinfilm.stack_ellipsometric_angles(...)` | `ambient, layers, substrate, wavelength, angle` | [psi, delta] (rad) |
| `rm_thinfilm_stack_flux_at` | `ricemath.thinfilm.stack_flux_at(...)` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | real numeric array |
| `rm_thinfilm_stack_layer_absorptance` | `ricemath.thinfilm.stack_layer_absorptance(...)` | `polarization, ambient, layers, substrate, wavelength, angle, layer` | real numeric array |
| `rm_thinfilm_stack_layer_absorptances` | `ricemath.thinfilm.stack_layer_absorptances(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | column: one absorptance per layer |
| `rm_thinfilm_stack_reflectance` | `ricemath.thinfilm.stack_reflectance(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | real numeric array |
| `rm_thinfilm_stack_reflection` | `ricemath.thinfilm.stack_reflection(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | `re`, `im` |
| `rm_thinfilm_stack_transmission` | `ricemath.thinfilm.stack_transmission(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | `re`, `im` |
| `rm_thinfilm_stack_transmittance` | `ricemath.thinfilm.stack_transmittance(...)` | `polarization, ambient, layers, substrate, wavelength, angle` | real numeric array |
| `rm_thinfilm_tir_phase_difference` | `ricemath.thinfilm.tir_phase_difference(...)` | `incident, transmitted, angle` | real numeric array |
| `rm_thinfilm_tir_phase_shifts` | `ricemath.thinfilm.tir_phase_shifts(...)` | `incident, transmitted, angle` | [s, p] (rad) |
| `rm_thinfilm_tristimulus` | `ricemath.thinfilm.tristimulus(...)` | `spectrum, x_weights, y_weights, z_weights` | [X, Y, Z] |
| `rm_thinfilm_v_coat_thicknesses` | `ricemath.thinfilm.v_coat_thicknesses(...)` | `ambient, outer, inner, substrate, wavelength` | [outer, inner] thickness |
| `rm_thinfilm_version` | `ricemath.thinfilm.version()` | none | character string |
| `rm_thinfilm_xyz_from_cielab` | `ricemath.thinfilm.xyz_from_cielab(...)` | `lab, white` | [X, Y, Z] |

### Errors and output forms

`out = ricemath.thinfilm.function(...)` returns the numerical result or throws
with identifier `ricemath:thinfilm:<kind_name>`, such as
`ricemath:thinfilm:invalid_input` or `ricemath:thinfilm:no_value`.
`[out, err] = ricemath.thinfilm.function(...)` returns `err = []` on success.
On a C status failure it returns `out = []` and this call-owned error struct:

| Field | Meaning |
|---|---|
| `status` | Full encoded C status: kind + 256 * (position + 1) |
| `kind_name` | C kind name: `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown` |
| `field`, `reason` | Core argument name and native explanation |
| `message` | Same text as the one-output exception |
| `position` | Optional zero-based C argument position; inserted slice lengths count |
| `expected`, `found`, `index` | Optional `uint64` details, present only when set by C |
| `expected_value`, `found_value` | Optional double details, present only when set by C |

Shape, type, integer-conversion and argument failures before the core call can
still throw in either form. Wrapper argument errors use
`ricemath:thinfilm:arguments`; integer and polarization checks use
`ricemath:thinfilm:invalid_input`. For an array failure no partial numerical
result is returned. Error details belong to each call; the C library stores no
error state. `version()` has just one output and no error form.
The C-only `rm_thinfilm_error_kind` and `rm_thinfilm_error_kind_name` helpers have
no separate MATLAB function; the gateway places their decoded kind in `err`.

## Bits

The wrappers perform input conversion and shape handling, with no optical
formulas. For the same input bits and precision, results have the Rust core's
bits, including signed zero. The Rust core routes transcendental operations
through `libm`. `matlab/tests/test_replay.m` compares every fixture-stream row in
both precisions against a native Rust run, checking result bits, status and
error detail fields. This checks binding fidelity; independent oracle accuracy
is covered by the core's [validation routes](../README.md#check-accuracy-and-validation).

## Lint and tests

Run `tools/gate.sh`. Its MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, then run miss_hit `mh_style`,
`mh_lint` and `mh_metric --ci` when installed, C gateway lint, MEX compilation
and fixture replay. Lint exceptions require a reason and use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.

To run the Octave suite after the build above:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_THINFILM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks
that the following script equals the example file, compares its captured output
line by line and checks every function from the generator's `--list` is named
in this document. Its negative test changes one output line in memory and checks
the line diagnostic. `test_pkg.m` builds, installs, loads and calls the package
in a temporary prefix and package list, verifies the installed functions are
used, then uninstalls and removes its temporary folders with `onCleanup`.
The new documentation and package tests run in under one minute.

## Example

[matlab/examples/example.m](../matlab/examples/example.m) makes calls across
angles, coating design, film optics and colour, then handles an undefined
critical angle using the two-output form. All printed numbers use `%.12g`.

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
