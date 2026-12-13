# Math::RiceMath::Thinfilm, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This page is for the Perl module `Math::RiceMath::Thinfilm`. It has every function in double precision (`f64`) and in single precision (`f32`, names end in `_f32`).

## Install

- Supported: Perl 5.20 or later, on Linux and macOS. Version of the module: 0.1.1.
- The module is in this repository. It is not on CPAN. You build the C library from a checkout.
- The only Perl dependency is FFI::Platypus 2.00 or later. The tests need Test2::V0.

Install FFI::Platypus in your Perl environment, then from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-thinfilm-capi
perl -Iperl/lib perl/examples/example.pl
```

The default library is `target/release/libricemath_thinfilm_capi.so` on Linux or
`target/release/libricemath_thinfilm_capi.dylib` on macOS, relative to the source
distribution. Set `RICEMATH_THINFILM_LIB` to an absolute path to override it.
A missing file throws `LibraryNotFound` on the first numerical call; loading the
module alone does not load the library.

For local installation, run `perl Makefile.PL`, `make`, then `make install` from
`perl/`. After installation, set `RICEMATH_THINFILM_LIB` to the separately built
library. Tests need Test2::V0. These commands and the gate upload nothing to CPAN.

The import line (nothing is exported by default):

```perl
use Math::RiceMath::Thinfilm qw(film_reflectance);
```

## Quick start

Run [perl/examples/example.pl](https://github.com/ricemath/ricemath-thinfilm/blob/main/perl/examples/example.pl) using the setup above.
The five successful calls cover films, interfaces, angles, colour and quarter-wave
design; the final call catches an undefined critical angle. The fixed decimal
format is for display; it does not change the values returned by the binding.

The program below gets five results and then shows an error. It catches the error with `eval`.

```perl
package main;

use strict;
use warnings;

use Carp    qw(croak);
use English qw( -no_match_vars );

# Load at run time, so that `perl -c` needs no FFI library.
require Math::RiceMath::Thinfilm;
Math::RiceMath::Thinfilm->import(
    qw(film_reflectance normal_index brewster_angle chromaticity quarter_wave_thickness
        critical_angle)
);

# Lengths are nanometres; angles are radians. Indices and power fractions have no unit.
my $film = { index => 1.38, thickness => 100 };
printf "film S: %.6f\n", film_reflectance( 's', 1, $film, 1.52, 550, 0 );
my $normal = normal_index( [ 1.5, 0 ], 0 );
printf "normal index: %.6f %+.6fi\n", $normal->{re}, $normal->{im};
printf "Brewster: %.6f rad\n", brewster_angle( 1, 1.5 );
my $xy = chromaticity( [ 20, 30, 50 ] );
printf "chromaticity: %.6f %.6f\n", @{$xy};
printf "quarter wave: %.6f nm\n",   quarter_wave_thickness( 1.5, 550, 0 );

my $ok = eval { critical_angle( 1, 1.5 ); 1 };
if ( !$ok ) {
    my $error = $EVAL_ERROR;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Thinfilm::Error::NoValue');
    printf "critical: %s: %s\n", $error->kind_name, $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
film S: 0.012602
normal index: 1.500000 +0.000000i
Brewster: 0.982794 rad
chromaticity: 0.200000 0.300000
quarter wave: 91.666667 nm
critical: no_value: no total internal reflection
```

## Functions

Arguments are positional, in the order of the table. A name without a suffix uses `f64`. The suffix `_f32` uses `f32`: the inputs are rounded to single precision.

- A complex input is a real number, `[re, im]`, or `{ re => ..., im => ... }`.
  A complex result is a hash reference with `re` and `im` keys.
- A layer is `{ index => complex, thickness => number }`. Layer lists are array
  references ordered from ambient to substrate, with at most 64 layers.
- Polarization accepts `'s'`, `'S'`, 0 or `'p'`, `'P'`, 1.
- Triples and spectra are array references. The four `tristimulus` arrays must
  have equal lengths. The caller supplies colour weights; no CIE table is bundled.
- Indices and power fractions are dimensionless. Indices use `n + i k`, with
  `n > 0`, `k >= 0`; ambient and exit indices are real and lossless. Lengths and
  vacuum wavelength use one caller unit. Angles are radians from the normal;
  `tangential_index = ambient * sin(angle)`. Depth uses the layer's length unit.
- Layer indices are zero based; `pairs` is a nonnegative integer. Array results
  are array references even in list context. Empty coherent stacks reduce to an
  interface; `stack_layer_absorptances` returns one value per layer.

Each name in the table with a link has its own section below. The other rows list the arguments and the result only.
`number`, `complex` and bracketed results mean a Perl number, a complex hash reference and an array reference. Read more in [Number types](#number-types).

| Function | Arguments | Result |
|---|---|---|
| [`brewster_angle`](#brewster_angle), `brewster_angle_f32` | `incident, transmitted` | number: angle |
| [`critical_angle`](#critical_angle), `critical_angle_f32` | `incident, transmitted` | number: angle |
| [`refraction_angle`](#refraction_angle), `refraction_angle_f32` | `incident, transmitted, angle` | number: refracted angle |
| `tir_phase_shifts`, `tir_phase_shifts_f32` | `incident, transmitted, angle` | [s phase, p phase] |
| `tir_phase_difference`, `tir_phase_difference_f32` | `incident, transmitted, angle` | number: p minus s phase |
| `penetration_depth`, `penetration_depth_f32` | `incident, transmitted, angle, wavelength` | number: evanescent amplitude depth |
| [`tristimulus`](#tristimulus), `tristimulus_f32` | `spectrum, x_weights, y_weights, z_weights` | [X, Y, Z], perfect reflector Y = 100 |
| [`chromaticity`](#chromaticity), `chromaticity_f32` | `xyz` | [x, y] |
| [`cielab`](#cielab), `cielab_f32` | `xyz, white` | [L*, a*, b*] |
| `xyz_from_cielab`, `xyz_from_cielab_f32` | `lab, white` | [X, Y, Z] |
| `cielch`, `cielch_f32` | `lab` | [L*, C*, h], hue in radians |
| `delta_e76`, `delta_e76_f32` | `lab1, lab2` | number: colour difference |
| `delta_e2000`, `delta_e2000_f32` | `lab1, lab2` | number: colour difference |
| [`normal_index`](#normal_index), `normal_index_f32` | `index, tangential_index` | complex: forward normal index |
| [`fresnel_reflection`](#fresnel_reflection), `fresnel_reflection_f32` | `polarization, incident, transmitted, tangential_index` | complex: reflection amplitude |
| [`fresnel_transmission`](#fresnel_transmission), `fresnel_transmission_f32` | `polarization, incident, transmitted, tangential_index` | complex: transmission amplitude |
| [`interface_reflectance`](#interface_reflectance), `interface_reflectance_f32` | `polarization, incident, transmitted, tangential_index` | number: power reflectance |
| [`interface_transmittance`](#interface_transmittance), `interface_transmittance_f32` | `polarization, incident, transmitted, tangential_index` | number: power transmittance |
| `rough_reflection`, `rough_reflection_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `debye_waller_reflection`, `debye_waller_reflection_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `rough_transmission`, `rough_transmission_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough transmission amplitude |
| `rough_interface_reflectance`, `rough_interface_reflectance_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | number: rough power reflectance |
| [`film_reflection`](#film_reflection), `film_reflection_f32` | `polarization, ambient, film, substrate, wavelength, angle` | complex: reflection amplitude |
| [`film_transmission`](#film_transmission), `film_transmission_f32` | `polarization, ambient, film, substrate, wavelength, angle` | complex: transmission amplitude |
| [`film_reflectance`](#film_reflectance), `film_reflectance_f32` | `polarization, ambient, film, substrate, wavelength, angle` | number: power reflectance |
| [`film_transmittance`](#film_transmittance), `film_transmittance_f32` | `polarization, ambient, film, substrate, wavelength, angle` | number: power transmittance |
| `film_phase_thickness`, `film_phase_thickness_f32` | `ambient, film, wavelength, angle` | complex: phase thickness |
| `film_extremum_wavelength`, `film_extremum_wavelength_f32` | `ambient, film_index, thickness, angle, order` | number: wavelength |
| `film_thickness_from_fringes`, `film_thickness_from_fringes_f32` | `ambient, film_index, angle, wavelength_1, wavelength_2` | number: thickness |
| [`internal_transmittance`](#internal_transmittance), `internal_transmittance_f32` | `layer, tangential_index, wavelength` | number: single-pass intensity attenuation |
| [`cascade_reflectance`](#cascade_reflectance), `cascade_reflectance_f32` | `front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal` | number: incoherent power reflectance |
| [`cascade_transmittance`](#cascade_transmittance), `cascade_transmittance_f32` | `front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal` | number: incoherent power transmittance |
| [`slab_reflectance`](#slab_reflectance), `slab_reflectance_f32` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power reflectance |
| [`slab_transmittance`](#slab_transmittance), `slab_transmittance_f32` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power transmittance |
| `incoherent_stack_reflectance`, `incoherent_stack_reflectance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power reflectance |
| `incoherent_stack_transmittance`, `incoherent_stack_transmittance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power transmittance |
| `incoherent_stack_absorptance`, `incoherent_stack_absorptance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent total absorptance |
| [`quarter_wave_thickness`](#quarter_wave_thickness), `quarter_wave_thickness_f32` | `index, wavelength, tangential_index` | number: thickness |
| [`bragg_reflectance`](#bragg_reflectance), `bragg_reflectance_f32` | `high, low, pairs, ambient, substrate` | number: design-wavelength power reflectance, high index first |
| `ideal_ar_index`, `ideal_ar_index_f32` | `ambient, substrate` | number: ideal antireflection index |
| `quarter_wave_ar_reflectance`, `quarter_wave_ar_reflectance_f32` | `ambient, film, substrate` | number: quarter-wave power reflectance |
| `v_coat_thicknesses`, `v_coat_thicknesses_f32` | `ambient, outer, inner, substrate, wavelength` | [outer thickness, inner thickness] |
| [`bragg_bandwidth`](#bragg_bandwidth), `bragg_bandwidth_f32` | `high, low` | number: fractional bandwidth in design wavelength / wavelength |
| [`stack_reflection`](#stack_reflection), `stack_reflection_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: reflection amplitude |
| [`stack_transmission`](#stack_transmission), `stack_transmission_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: transmission amplitude |
| [`stack_reflectance`](#stack_reflectance), `stack_reflectance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power reflectance |
| [`stack_transmittance`](#stack_transmittance), `stack_transmittance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power transmittance |
| [`stack_absorptance`](#stack_absorptance), `stack_absorptance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: total absorptance |
| `stack_layer_absorptance`, `stack_layer_absorptance_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer` | number: selected layer absorptance |
| `stack_layer_absorptances`, `stack_layer_absorptances_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | [absorptance per layer] |
| `stack_flux_at`, `stack_flux_at_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: net flux normalized to incident power |
| `stack_absorption_density`, `stack_absorption_density_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: absorptance per unit length |
| [`ellipsometric_angles`](#ellipsometric_angles), `ellipsometric_angles_f32` | `r_p, r_s` | [psi, delta] |
| [`pseudo_dielectric`](#pseudo_dielectric), `pseudo_dielectric_f32` | `r_p, r_s, ambient, angle` | complex: pseudo dielectric function |
| `stack_ellipsometric_angles`, `stack_ellipsometric_angles_f32` | `ambient, layers, substrate, wavelength, angle` | [psi, delta] |
| `rho_from_angles`, `rho_from_angles_f32` | `psi, delta` | complex: ratio r_p / r_s |
| `ellipsometric_nsc`, `ellipsometric_nsc_f32` | `psi, delta` | [N, S, C] |
| `pseudo_dielectric_from_angles`, `pseudo_dielectric_from_angles_f32` | `psi, delta, ambient, angle` | complex: pseudo dielectric function |

### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `brewster_angle(1, 1.5)`. Single precision: `brewster_angle_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | number | none | real refractive index of the first medium. | No unit. A finite number above 0. |
  | `transmitted` | number | none | real refractive index of the second medium. | No unit. A finite number above 0. |
- **Result:** A Perl number. The angle in radians, above 0 and below pi/2.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(brewster_angle);
my $r = brewster_angle(1, 1.5);
printf "%.6f\n", $r;
```

```text
0.982794
```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `critical_angle(1.5, 1)`. Single precision: `critical_angle_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | number | none | real refractive index of the first medium. | No unit. A finite number above 0. |
  | `transmitted` | number | none | real refractive index of the second medium. | No unit. A finite number above 0. It must be less than `incident`. |
- **Result:** A Perl number. The angle in radians, above 0 and below pi/2.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `transmitted` is equal to or more than `incident` (there is no such angle). Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(critical_angle);
my $r = critical_angle(1.5, 1);
printf "%.6f\n", $r;
```

```text
0.729728
```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `refraction_angle(1, 1.5, 0.5)`. Single precision: `refraction_angle_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | number | none | real refractive index of the first medium. | No unit. A finite number above 0. |
  | `transmitted` | number | none | real refractive index of the second medium. | No unit. A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. The angle of the bent ray in radians, from the normal.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The light cannot enter (total internal reflection). Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(refraction_angle);
my $r = refraction_angle(1, 1.5, 0.5);
printf "%.6f\n", $r;
```

```text
0.325325
```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `tristimulus([0.5, 0.5, 0.5], [0.3, 0.4, 0.3], [0.2, 0.6, 0.2], [0.5, 0.3, 0.2])`. Single precision: `tristimulus_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `spectrum` | array reference of numbers | none | reflectance or transmittance at each sample wavelength. | No unit. A list that is not empty, with finite numbers. |
  | `x_weights` | array reference of numbers | none | weights for X at the same wavelengths (colour-matching function times light source times step). | A list of the same length, with finite numbers. |
  | `y_weights` | array reference of numbers | none | the same for Y. | See the meaning. |
  | `z_weights` | array reference of numbers | none | the same for Z. | See the meaning. |
- **Result:** An array reference of Perl numbers. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A list is empty, a list has a different length or has a number that is not finite. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The sum of the Y weights is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(tristimulus);
my $r = tristimulus([0.5, 0.5, 0.5], [0.3, 0.4, 0.3], [0.2, 0.6, 0.2], [0.5, 0.3, 0.2]);
print join( q{ }, map { sprintf '%.6f', $_ } @{$r} ), "\n";
```

```text
50.000000 50.000000 50.000000
```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `chromaticity([20, 30, 50])`. Single precision: `chromaticity_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | array reference [X, Y, Z] | none | the three colour values `[X, Y, Z]`. | Finite numbers. |
- **Result:** An array reference of Perl numbers. Two numbers `[x, y]`.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A value is not finite. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: X + Y + Z is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(chromaticity);
my $r = chromaticity([20, 30, 50]);
print join( q{ }, map { sprintf '%.6f', $_ } @{$r} ), "\n";
```

```text
0.200000 0.300000
```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `cielab([20, 30, 50], [95, 100, 109])`. Single precision: `cielab_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | array reference [X, Y, Z] | none | the colour values `[X, Y, Z]` of the sample. | Finite numbers, 0 or more. |
  | `white` | array reference [X, Y, Z] | none | the colour values of the white light. | Finite numbers above 0. |
- **Result:** An array reference of Perl numbers. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `xyz` has a value below 0 or not finite. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `white` has a value that is 0 or less. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(cielab);
my $r = cielab([20, 30, 50], [95, 100, 109]);
print join( q{ }, map { sprintf '%.6f', $_ } @{$r} ), "\n";
```

```text
61.654222 -37.272300 -20.358435
```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `ellipsometric_angles([0.6, 0.1], [-0.3, 0.2])`. Single precision: `ellipsometric_angles_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex reflection coefficient for P light. | Finite parts. It is not 0. |
  | `r_s` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |
- **Result:** An array reference of Perl numbers. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A part is not finite. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `r_p` or `r_s` is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(ellipsometric_angles);
my $r = ellipsometric_angles([0.6, 0.1], [-0.3, 0.2]);
print join( q{ }, map { sprintf '%.6f', $_ } @{$r} ), "\n";
```

```text
1.035726 -2.388441
```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `pseudo_dielectric([0.6, 0.1], [-0.3, 0.2], 1, 1)`. Single precision: `pseudo_dielectric_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r_p` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex reflection coefficient for P light. | Finite parts. |
  | `r_s` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `angle` | number | radians | angle of incidence in radians. | Above 0 and less than pi/2. |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the pseudo dielectric function.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A part is not finite. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `r_s` is 0 or `r_p / r_s` is -1. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(pseudo_dielectric);
my $r = pseudo_dielectric([0.6, 0.1], [-0.3, 0.2], 1, 1);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
-1.009372 -7.633091i
```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `film_reflection('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5)`. Single precision: `film_reflection_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `film` | layer (hash reference) | length unit of the thicknesses | one layer, with a complex refractive index (n + i k) and a thickness. | n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the amplitude reflection coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(film_reflection);
my $r = film_reflection('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
-0.139929 -0.009804i
```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `film_transmission('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5)`. Single precision: `film_transmission_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `film` | layer (hash reference) | length unit of the thicknesses | one layer, with a complex refractive index (n + i k) and a thickness. | n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the amplitude transmission coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(film_transmission);
my $r = film_transmission('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
0.072808 +0.768857i
```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `film_reflectance('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5)`. Single precision: `film_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `film` | layer (hash reference) | length unit of the thicknesses | one layer, with a complex refractive index (n + i k) and a thickness. | n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(film_reflectance);
my $r = film_reflectance('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.019676
```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `film_transmittance('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5)`. Single precision: `film_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `film` | layer (hash reference) | length unit of the thicknesses | one layer, with a complex refractive index (n + i k) and a thickness. | n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1: the share of the light power that goes through.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The light power in the ambient is 0 or less. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(film_transmittance);
my $r = film_transmittance('s', 1, {index=>1.38, thickness=>100}, 1.52, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.980324
```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `stack_reflection('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5)`. Single precision: `stack_reflection_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `layers` | array reference of layers | length unit of the thicknesses | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the amplitude reflection coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(stack_reflection);
my $r = stack_reflection('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
-0.639778 +0.006199i
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `stack_transmission('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5)`. Single precision: `stack_transmission_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `layers` | array reference of layers | length unit of the thicknesses | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the amplitude transmission coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(stack_transmission);
my $r = stack_transmission('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
-0.587290 +0.082323i
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `stack_reflectance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5)`. Single precision: `stack_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `layers` | array reference of layers | length unit of the thicknesses | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(stack_reflectance);
my $r = stack_reflectance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.409354
```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `stack_transmittance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5)`. Single precision: `stack_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `layers` | array reference of layers | length unit of the thicknesses | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The light power in the ambient is 0 or less. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(stack_transmittance);
my $r = stack_transmittance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.578038
```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `stack_absorptance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5)`. Single precision: `stack_absorptance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `layers` | array reference of layers | length unit of the thicknesses | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the material under the layers. | No unit. n is finite and above 0. k is finite and 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1: one minus the reflectance minus the transmittance.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(stack_absorptance);
my $r = stack_absorptance('s', 1, [{index=>2.35, thickness=>60}, {index=>[1.46, 0.01], thickness=>90}], 1.52, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.012608
```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `normal_index([1.5, 0.1], 0.5)`. Single precision: `normal_index_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k). | n is finite and above 0. k is finite and 0 or more. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the index of the wave along the normal.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The result is not finite. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(normal_index);
my $r = normal_index([1.5, 0.1], 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
1.414653 +0.106033i
```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `fresnel_reflection('p', 1, 1.5, 0.5)`. Single precision: `fresnel_reflection_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
  | `transmitted` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the Fresnel amplitude reflection coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The Fresnel denominator is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(fresnel_reflection);
my $r = fresnel_reflection('p', 1, 1.5, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
0.158900 +0.000000i
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `fresnel_transmission('p', 1, 1.5, 0.5)`. Single precision: `fresnel_transmission_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
  | `transmitted` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
- **Result:** A hash reference with the keys `re` and `im`, both Perl numbers. A complex number: the Fresnel amplitude transmission coefficient.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The Fresnel denominator is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(fresnel_transmission);
my $r = fresnel_transmission('p', 1, 1.5, 0.5);
printf "%.6f %+.6fi\n", $r->{re}, $r->{im};
```

```text
0.772600 +0.000000i
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `interface_reflectance('p', 1, 1.5, 0.5)`. Single precision: `interface_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
  | `transmitted` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The Fresnel denominator is 0. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(interface_reflectance);
my $r = interface_reflectance('p', 1, 1.5, 0.5);
printf "%.6f\n", $r;
```

```text
0.025249
```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `interface_transmittance('p', 1, 1.5, 0.5)`. Single precision: `interface_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
  | `transmitted` | complex (number, [re, im] or { re => ..., im => ... }) | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The Fresnel denominator is 0, or the light power in the first medium is 0 or less. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(interface_transmittance);
my $r = interface_transmittance('p', 1, 1.5, 0.5);
printf "%.6f\n", $r;
```

```text
0.974751
```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `internal_transmittance({index=>[1.5, 0.001], thickness=>1000}, 0.5, 550)`. Single precision: `internal_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layer` | layer (hash reference) | none | a layer with a complex index and a thickness (limits as for a film). | See the meaning. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(internal_transmittance);
my $r = internal_transmittance({index=>[1.5, 0.001], thickness=>1000}, 0.5, 550);
printf "%.6f\n", $r;
```

```text
0.976057
```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)`. Single precision: `cascade_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_reflectance` | number | none | reflectance of the front surface from outside. | A finite number from 0 to 1. |
  | `front_transmittance` | number | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
  | `front_reflectance_back` | number | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
  | `front_transmittance_back` | number | none | transmittance of the front surface from inside. | A finite number from 0 to 1. |
  | `back_reflectance` | number | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
  | `internal` | number | none | internal transmittance of the layer. | A finite number from 0 to 1. |
- **Result:** A Perl number. A number: the total reflectance.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is not finite or is outside 0 to 1. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The result is not finite. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(cascade_reflectance);
my $r = cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9);
printf "%.6f\n", $r;
```

```text
0.069899
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9)`. Single precision: `cascade_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `front_transmittance` | number | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
  | `front_reflectance_back` | number | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
  | `back_reflectance` | number | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
  | `back_transmittance` | number | none | transmittance of the back surface from inside. | A finite number from 0 to 1. |
  | `internal` | number | none | internal transmittance of the layer. | A finite number from 0 to 1. |
- **Result:** A Perl number. A number: the total transmittance.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is not finite or is outside 0 to 1. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: The result is not finite. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(cascade_transmittance);
my $r = cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9);
printf "%.6f\n", $r;
```

```text
0.830516
```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `slab_reflectance('s', 1, {index=>1.5, thickness=>1000}, 1, 550, 0.5)`. Single precision: `slab_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `slab` | layer (hash reference) | none | the plate, with a complex index and a thickness (limits as for a film). | See the meaning. |
  | `exit` | number | none | refractive index of the medium behind the plate. | No unit. A finite number above 0. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(slab_reflectance);
my $r = slab_reflectance('s', 1, {index=>1.5, thickness=>1000}, 1, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.105956
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `slab_transmittance('s', 1, {index=>1.5, thickness=>1000}, 1, 550, 0.5)`. Single precision: `slab_transmittance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | string or integer | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `slab` | layer (hash reference) | none | the plate, with a complex index and a thickness (limits as for a film). | See the meaning. |
  | `exit` | number | none | refractive index of the medium behind the plate. | No unit. A finite number above 0. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `angle` | number | radians | angle of the light from the normal (the line at a right angle to the surface). | Radians. At least 0 and less than pi/2 (90 degrees). |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(slab_transmittance);
my $r = slab_transmittance('s', 1, {index=>1.5, thickness=>1000}, 1, 550, 0.5);
printf "%.6f\n", $r;
```

```text
0.894044
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `quarter_wave_thickness(1.5, 550, 0)`. Single precision: `quarter_wave_thickness_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | number | none | refractive index of the layer. | No unit. A finite number above 0. |
  | `wavelength` | number | length unit of the thicknesses | wavelength of the light in vacuum. | Same length unit as the thicknesses (for example nanometres). A finite number above 0. |
  | `tangential_index` | number | none | the ambient index times the sine of the angle of incidence. | No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. |
- **Result:** A Perl number. The thickness, in the same length unit as the wavelength.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: `tangential_index` is equal to or more than `index`. Change the inputs, because no finite result exists for them.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(quarter_wave_thickness);
my $r = quarter_wave_thickness(1.5, 550, 0);
printf "%.6f\n", $r;
```

```text
91.666667
```

- **Method:** It divides the wavelength by four times the normal index.

### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `bragg_reflectance(2.35, 1.46, 4, 1, 1.52)`. Single precision: `bragg_reflectance_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | number | none | index of the high-index layer, next to the ambient. | A finite number above 0. |
  | `low` | number | none | index of the low-index layer. | A finite number above 0. |
  | `pairs` | integer | none | number of high and low layer pairs. | A whole number, 0 or more. |
  | `ambient` | number | none | refractive index of the medium that the light comes from. | No unit. A finite number above 0. |
  | `substrate` | number | none | real refractive index of the substrate. | A finite number above 0. |
- **Result:** A Perl number. A number from 0 to 1.
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(bragg_reflectance);
my $r = bragg_reflectance(2.35, 1.46, 4, 1, 1.52);
printf "%.6f\n", $r;
```

```text
0.943258
```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `bragg_bandwidth(2.35, 1.46)`. Single precision: `bragg_bandwidth_f32` takes the same arguments, rounds them to single precision (`f32`) and does the arithmetic in `f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | number | none | index of the high-index layer. | A finite number above 0. |
  | `low` | number | none | index of the low-index layer. | A finite number above 0. |
- **Result:** A Perl number. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).
- **Errors:** an exception object (see [Errors](#errors)).
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`: An input is outside the limits above. Correct the input so that it is inside the limits in the table.
  - `Math::RiceMath::Thinfilm::Error::NoValue`: A result that is not a finite number. Change the inputs, because no finite result exists for them.
- **Example:**

```perl
use Math::RiceMath::Thinfilm qw(bragg_bandwidth);
my $r = bragg_bandwidth(2.35, 1.46);
printf "%.6f\n", $r;
```

```text
0.300197
```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

## Errors

Numerical failures throw `Math::RiceMath::Thinfilm::Error` subclasses:
`Math::RiceMath::Thinfilm::Error::InvalidInput`, `::NoValue`, `::NullPointer`,
`::Panic`, and `::UnknownError` (each suffix has the same full prefix).
`Math::RiceMath::Thinfilm::Error::LibraryNotFound` reports a missing library.
Catch with `eval`, save `$@` immediately, and use `->isa` as in the example.
The object stringifies to its message; `message` is also an accessor.

For a C failure, accessors preserve the C detail: `status` is the encoded code,
`kind` its low byte, `kind_name` its text, `field` the core argument name,
`reason` the explanation, and `position` the zero-based C argument position
(or undef when absent). `set` holds the numeric-field bitmask. `expected`,
`found`, `index`, `expected_value` and `found_value` return undef unless their
bit is set. See [C error details](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md#outputs-pointers-panics-and-threads)
and the preceding error section for encoding and bit definitions.
`LibraryNotFound` has a message, reason and empty field; C detail fields do not apply.

The core checks arguments in signature order. Invalid domains give `InvalidInput`;
valid inputs with no finite defined answer give `NoValue`. Wrong argument counts
and unequal spectrum lengths croak with text before the C call; malformed Perl
structures or FFI conversions can also throw ordinary Perl errors. Supply the
shapes above. The binding does not expose raw pointers or the C detail argument.

## Number types

- A real number is a Perl number. A result of `f32` is a Perl number too.
- A complex input is a real number, `[re, im]`, or `{ re => ..., im => ... }`. A complex result is a hash reference with the keys `re` and `im`.
- A layer is `{ index => complex, thickness => number }`. A list of layers is an array reference, from the ambient side to the substrate side, with at most 64 layers.
- Polarization is `'s'`, `'S'` or 0 for S light, and `'p'`, `'P'` or 1 for P light.
- `pairs` is a whole number, 0 or more.
- Array results are array references, also in list context.

## Accuracy

The tests compare each function with a reference that uses the mpmath library at 60 digits. They also check properties, for example that reflectance plus transmittance is 1 for a layer that does not absorb. The error is counted in units of `eps * scale`, where `eps` is the machine epsilon (2^-52 for `f64`, 2^-23 for `f32`). The largest error is for `film_transmittance`: 46.5 units for `f64` (limit 256) and 28.5 units for `f32` (limit 128). Every other function has a smaller error. The Perl module gives the same bits as the C library. See the [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).

## Release notes

- 0.1.1 (2026-12-09): the Perl module `Math::RiceMath::Thinfilm` is in this repository, with every function in `f64` and `f32`. It is in no package registry. Build it from a checkout, as the Install section shows.
- 0.1.0 (2026-12-08): no Perl module. This release is the Rust crate only.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

## Technical notes

`Math::RiceMath::Thinfilm` version 0.1.1 is in `perl/` and is not on CPAN.
The distribution does not bundle the C shared library. Perl 5.20 or later is required.

FFI::Platypus 2.00 or later is the only runtime dependency. It calls the C library
that wraps the Rust core, adding no optical formulas or Perl extension. Both
precisions retain the core result bits after conversion to Perl numbers.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -c` for every Perl source and `podchecker` for modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3, when installed.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each source, when installed.
4. If FFI::Platypus and Test2::V0 are installed, build the release C library,
   generate Rust fixture results into `target/perl/fixture_results.tsv`, and run
   `prove -I perl/lib -r perl/t` with `RICEMATH_THINFILM_LIB` and
   `RICEMATH_THINFILM_RESULTS` pointing at those outputs.

Lint exceptions use only `## no critic (Policy::Name) -- reason`, scoped as
narrowly as possible. No unrestricted suppression is permitted.
`20-docs.t` compares the script with this document and reports each differing
output line by number; it also checks every export has an API table row.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout and
runs `perl Makefile.PL`, `make distcheck`, and `make dist`. It checks the tarball
and verifies the source file list is unchanged. Only this distribution test
skips when `make` is missing; no distribution artifact is left in the checkout.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
