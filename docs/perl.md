# Math::RiceMath::Thinfilm, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

The Perl module `Math::RiceMath::Thinfilm` calls the same compiled library as the other languages. It has every function in double precision and in single precision.

## Install

Install a prebuilt C library from the
[releases page](https://github.com/ricemath/ricemath-thinfilm/releases).
Set `RICEMATH_THINFILM_LIB` to its full path. You can also install the C library
on your system and make it available to the dynamic linker.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Thinfilm):

```sh
cpanm Math::RiceMath::Thinfilm
```

The module needs Perl 5.20 or later and FFI::Platypus 2.00 or later.
Linux and macOS work. Windows is not supported.

To build from source, use a checkout:

1. Install Perl 5.20 or later and FFI::Platypus 2.00 or later, for example `cpanm FFI::Platypus`.
2. Build the C library with Rust:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

3. Run a program with the module folder on the Perl path:

```sh
perl -Iperl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_thinfilm_capi.so` on Linux and
`target/release/libricemath_thinfilm_capi.dylib` on macOS. Set `RICEMATH_THINFILM_LIB` to the
absolute path of the library to use another file. If the file is missing, the first call
throws `LibraryNotFound`.

To install the module for all programs, run `perl Makefile.PL`, `make` and `make install` in `perl/`.
Then set `RICEMATH_THINFILM_LIB` to the library file.

Import line. Nothing is exported by default. Name the functions that you use:

```perl
use Math::RiceMath::Thinfilm qw(film_reflectance brewster_angle);
```

## Quick start

This program gets five results and then catches one error. The first block is the program.
The second block is its output.

<!-- program: perl/examples/example.pl -->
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

This second program shows only the error. A critical angle does not exist when light goes from
a thin medium into a dense one.

<!-- example: error-object -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(critical_angle);

my $ok = eval { critical_angle( 1, 1.5 ); 1 };
if ( !$ok ) {
    my $error = $@;
    print ref $error, "\n";
    printf "%s: %s\n", $error->kind_name, $error->reason;
}
```

Output:

```text
Math::RiceMath::Thinfilm::Error::NoValue
no_value: no total internal reflection
```

## Functions

The table is the index. Each of the 30 main functions has a link to its section. The other functions in the table follow the same rules: same argument order, and the name with `_f32` for single precision.

Nothing is exported by default. Import selected names with
`use Math::RiceMath::Thinfilm qw(film_reflectance);`, or call fully qualified names.
Arguments are positional in the table's order. An unsuffixed name selects f64;
`_f32` selects f32 arithmetic, with inputs rounded to that precision. Both return
Perl numbers for real components. See the [C guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) for the C layer below this module.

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

### Group: Angles


#### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `Math::RiceMath::Thinfilm::brewster_angle( $incident, $transmitted )`. Single precision: `brewster_angle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | complex | No unit | real refractive index of the first medium. | A finite number above 0. |
| `transmitted` | complex | No unit | real refractive index of the second medium. | A finite number above 0. |

- **Result:** A Perl number. The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: brewster_angle -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(brewster_angle);

printf "%.6f\n", brewster_angle( 1, 1.5 );
```

Output:

```text
0.982794
```

- **Method:** It takes the arctangent of the ratio of the two indices.

#### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `Math::RiceMath::Thinfilm::critical_angle( $incident, $transmitted )`. Single precision: `critical_angle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | complex | No unit | real refractive index of the first medium. | A finite number above 0. |
| `transmitted` | complex | No unit | real refractive index of the second medium. | A finite number above 0. It must be less than `incident`. |

- **Result:** A Perl number. The angle in radians, above 0 and below pi/2.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: critical_angle -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(critical_angle);

printf "%.6f\n", critical_angle( 1.5, 1 );
```

Output:

```text
0.729728
```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

#### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `Math::RiceMath::Thinfilm::refraction_angle( $incident, $transmitted, $angle )`. Single precision: `refraction_angle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | complex | No unit | real refractive index of the first medium. | A finite number above 0. |
| `transmitted` | complex | No unit | real refractive index of the second medium. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. The angle of the bent ray in radians, from the normal.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The light cannot enter (total internal reflection). A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: refraction_angle -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(refraction_angle);

printf "%.6f\n", refraction_angle( 1, 1.5, 0.5 );
```

Output:

```text
0.325325
```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### Group: Colour

These functions turn a spectrum (how much light the film reflects at each wavelength) into colour values. The library holds no colour tables. You give the tables.

#### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `Math::RiceMath::Thinfilm::tristimulus( $spectrum, $x_weights, $y_weights, $z_weights )`. Single precision: `tristimulus_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spectrum` | array ref of numbers | No unit | reflectance or transmittance at each sample wavelength. | A list that is not empty, with finite numbers. |
| `x_weights` | array ref of numbers | none | weights for X at the same wavelengths (colour-matching function times light source times step). | A list of the same length, with finite numbers. |
| `y_weights` | array ref of numbers | none | the same for Y. | none |
| `z_weights` | array ref of numbers | none | the same for Z. | none |

- **Result:** An array reference. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: A list is empty, a list has a different length or has a number that is not finite. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The sum of the Y weights is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: tristimulus -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(tristimulus);

print join( q{ }, map { sprintf q{%.6f}, $_ } @{ tristimulus( [0.5, 0.6, 0.7], [1, 2, 3], [2, 3, 4], [3, 2, 1] ) } ), "\n";
```

Output:

```text
42.222222 62.222222 37.777778
```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

#### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `Math::RiceMath::Thinfilm::chromaticity( $xyz )`. Single precision: `chromaticity_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | array ref of 3 numbers | none | the three colour values `[X, Y, Z]`. | Finite numbers. |

- **Result:** An array reference. Two numbers `[x, y]`.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: A value is not finite. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: X + Y + Z is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: chromaticity -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(chromaticity);

print join( q{ }, map { sprintf q{%.6f}, $_ } @{ chromaticity( [20, 30, 50] ) } ), "\n";
```

Output:

```text
0.200000 0.300000
```

- **Method:** It divides X and Y by the sum X + Y + Z.

#### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `Math::RiceMath::Thinfilm::cielab( $xyz, $white )`. Single precision: `cielab_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | array ref of 3 numbers | none | the colour values `[X, Y, Z]` of the sample. | Finite numbers, 0 or more. |
| `white` | array ref of 3 numbers | none | the colour values of the white light. | Finite numbers above 0. |

- **Result:** An array reference. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: cielab -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(cielab);

print join( q{ }, map { sprintf q{%.6f}, $_ } @{ cielab( [20, 30, 50], [95, 100, 109] ) } ), "\n";
```

Output:

```text
61.654222 -37.272300 -20.358435
```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### Group: Ellipsometry

Ellipsometry measures a film by the change in polarization of the light that it reflects. These functions link the measured angles to the reflection values.

#### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `Math::RiceMath::Thinfilm::ellipsometric_angles( $r_p, $r_s )`. Single precision: `ellipsometric_angles_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_p` | complex | none | complex reflection coefficient for P light. | Finite parts. It is not 0. |
| `r_s` | complex | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |

- **Result:** An array reference. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: ellipsometric_angles -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(ellipsometric_angles);

print join( q{ }, map { sprintf q{%.6f}, $_ } @{ ellipsometric_angles( [0.3, 0.1], [0.5, -0.2] ) } ), "\n";
```

Output:

```text
0.530970 0.702257
```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

#### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `Math::RiceMath::Thinfilm::pseudo_dielectric( $r_p, $r_s, $ambient, $angle )`. Single precision: `pseudo_dielectric_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_p` | complex | none | complex reflection coefficient for P light. | Finite parts. |
| `r_s` | complex | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `angle` | number | angle of incidence in radians |  | Above 0 and less than pi/2. |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the pseudo dielectric function.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: pseudo_dielectric -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(pseudo_dielectric);

my $z = pseudo_dielectric( [0.2, 0.1], [0.4, -0.1], 1, 0.9 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
0.613601 -0.216533i
```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### Group: Single film

These functions work on one layer on a substrate. They use the Airy formula, which adds all the light that bounces inside the layer.

#### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `Math::RiceMath::Thinfilm::film_reflection( $polarization, $ambient, $film, $substrate, $wavelength, $angle )`. Single precision: `film_reflection_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `film` | layer hash | The thickness is finite and 0 or more, in the same length unit as the wavelength | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: film_reflection -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(film_reflection);

my $film = { index => 1.38, thickness => 100 };
my $z = film_reflection( 's', 1, $film, 1.52, 550, 0.3 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
-0.121234 -0.003069i
```

- **Method:** It adds the reflections inside the film with the Airy formula.

#### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `Math::RiceMath::Thinfilm::film_transmission( $polarization, $ambient, $film, $substrate, $wavelength, $angle )`. Single precision: `film_transmission_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `film` | layer hash | The thickness is finite and 0 or more, in the same length unit as the wavelength | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: film_transmission -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(film_transmission);

my $film = { index => 1.38, thickness => 100 };
my $z = film_transmission( 's', 1, $film, 1.52, 550, 0.3 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
0.024940 +0.794161i
```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

#### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `Math::RiceMath::Thinfilm::film_reflectance( $polarization, $ambient, $film, $substrate, $wavelength, $angle )`. Single precision: `film_reflectance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `film` | layer hash | The thickness is finite and 0 or more, in the same length unit as the wavelength | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: film_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(film_reflectance);

my $film = { index => 1.38, thickness => 100 };
printf "%.6f\n", film_reflectance( 's', 1, $film, 1.52, 550, 0.3 );
```

Output:

```text
0.014707
```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

#### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `Math::RiceMath::Thinfilm::film_transmittance( $polarization, $ambient, $film, $substrate, $wavelength, $angle )`. Single precision: `film_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `film` | layer hash | The thickness is finite and 0 or more, in the same length unit as the wavelength | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1: the share of the light power that goes through.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The light power in the ambient is 0 or less. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: film_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(film_transmittance);

my $film = { index => 1.38, thickness => 100 };
printf "%.6f\n", film_transmittance( 's', 1, $film, 1.52, 550, 0.3 );
```

Output:

```text
0.985293
```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### Group: Multilayer stack

These functions work on any number of layers between the ambient and a substrate.

#### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `Math::RiceMath::Thinfilm::stack_reflection( $polarization, $ambient, $layers, $substrate, $wavelength, $angle )`. Single precision: `stack_reflection_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `layers` | array ref of layers | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength) | the list of layers, from the ambient side to the substrate side. An empty list means a bare surface. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the amplitude reflection coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: stack_reflection -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(stack_reflection);

my $layers = [ { index => 2.3, thickness => 60 }, { index => 1.38, thickness => 100 } ];
my $z = stack_reflection( 's', 1, $layers, 1.52, 550, 0.3 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
-0.634186 +0.004801i
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

#### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `Math::RiceMath::Thinfilm::stack_transmission( $polarization, $ambient, $layers, $substrate, $wavelength, $angle )`. Single precision: `stack_transmission_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `layers` | array ref of layers | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength) | the list of layers, from the ambient side to the substrate side. An empty list means a bare surface. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the amplitude transmission coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: stack_transmission -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(stack_transmission);

my $layers = [ { index => 2.3, thickness => 60 }, { index => 1.38, thickness => 100 } ];
my $z = stack_transmission( 's', 1, $layers, 1.52, 550, 0.3 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
-0.618515 +0.021515i
```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

#### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `Math::RiceMath::Thinfilm::stack_reflectance( $polarization, $ambient, $layers, $substrate, $wavelength, $angle )`. Single precision: `stack_reflectance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `layers` | array ref of layers | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength) | the list of layers, from the ambient side to the substrate side. An empty list means a bare surface. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: stack_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(stack_reflectance);

my $layers = [ { index => 2.3, thickness => 60 }, { index => 1.38, thickness => 100 } ];
printf "%.6f\n", stack_reflectance( 's', 1, $layers, 1.52, 550, 0.3 );
```

Output:

```text
0.402215
```

- **Method:** It takes the square of the size of the stack reflection coefficient.

#### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `Math::RiceMath::Thinfilm::stack_transmittance( $polarization, $ambient, $layers, $substrate, $wavelength, $angle )`. Single precision: `stack_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `layers` | array ref of layers | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength) | the list of layers, from the ambient side to the substrate side. An empty list means a bare surface. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The light power in the ambient is 0 or less. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: stack_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(stack_transmittance);

my $layers = [ { index => 2.3, thickness => 60 }, { index => 1.38, thickness => 100 } ];
printf "%.6f\n", stack_transmittance( 's', 1, $layers, 1.52, 550, 0.3 );
```

Output:

```text
0.597785
```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

#### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `Math::RiceMath::Thinfilm::stack_absorptance( $polarization, $ambient, $layers, $substrate, $wavelength, $angle )`. Single precision: `stack_absorptance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `layers` | array ref of layers | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength) | the list of layers, from the ambient side to the substrate side. An empty list means a bare surface. | none |
| `substrate` | complex | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | none |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1: one minus the reflectance minus the transmittance.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: stack_absorptance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(stack_absorptance);

my $layers = [ { index => 2.3, thickness => 60 }, { index => 1.38, thickness => 100 } ];
printf "%.6f\n", stack_absorptance( 's', 1, $layers, 1.52, 550, 0.3 );
```

Output:

```text
0.000000
```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### Group: Boundaries (Fresnel)

These functions work on one flat boundary between two materials. The materials can absorb light.

#### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `Math::RiceMath::Thinfilm::normal_index( $index, $tangential_index )`. Single precision: `normal_index_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | complex | none | complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more. | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the index of the wave along the normal.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The result is not finite. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: normal_index -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(normal_index);

my $z = normal_index( [1.5, 0.1], 0.3 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
1.469835 +0.102052i
```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

#### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `Math::RiceMath::Thinfilm::fresnel_reflection( $polarization, $incident, $transmitted, $tangential_index )`. Single precision: `fresnel_reflection_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `incident` | complex | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | none |
| `transmitted` | complex | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the Fresnel amplitude reflection coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: fresnel_reflection -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(fresnel_reflection);

my $z = fresnel_reflection( 'p', 1, 1.5, 0.4 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
0.175742 +0.000000i
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

#### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `Math::RiceMath::Thinfilm::fresnel_transmission( $polarization, $incident, $transmitted, $tangential_index )`. Single precision: `fresnel_transmission_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `incident` | complex | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | none |
| `transmitted` | complex | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** A hash reference with the fields `re` (real part) and `im` (imaginary part). A complex number: the Fresnel amplitude transmission coefficient.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: fresnel_transmission -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(fresnel_transmission);

my $z = fresnel_transmission( 'p', 1, 1.5, 0.4 );
printf "%.6f %+.6fi\n", $z->{re}, $z->{im};
```

Output:

```text
0.783828 +0.000000i
```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

#### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `Math::RiceMath::Thinfilm::interface_reflectance( $polarization, $incident, $transmitted, $tangential_index )`. Single precision: `interface_reflectance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `incident` | complex | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | none |
| `transmitted` | complex | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The Fresnel denominator is 0. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: interface_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(interface_reflectance);

printf "%.6f\n", interface_reflectance( 'p', 1, 1.5, 0.4 );
```

Output:

```text
0.030885
```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

#### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `Math::RiceMath::Thinfilm::interface_transmittance( $polarization, $incident, $transmitted, $tangential_index )`. Single precision: `interface_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `incident` | complex | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | none |
| `transmitted` | complex | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: interface_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(interface_transmittance);

printf "%.6f\n", interface_transmittance( 'p', 1, 1.5, 0.4 );
```

Output:

```text
0.969115
```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### Group: Thick layers (incoherent)

A thick layer, for example a glass plate or a wafer, gives no interference fringes in broad-band light. These functions add the light power, not the wave.

#### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `Math::RiceMath::Thinfilm::internal_transmittance( $layer, $tangential_index, $wavelength )`. Single precision: `internal_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layer` | layer hash | none | a layer with a complex index and a thickness (limits as for a film). | none |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: internal_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(internal_transmittance);

my $layer = { index => [ 1.5, 0.0001 ], thickness => 10000 };
printf "%.6f\n", internal_transmittance( $layer, 0, 550 );
```

Output:

```text
0.977411
```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

#### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `Math::RiceMath::Thinfilm::cascade_reflectance( $front_reflectance, $front_transmittance, $front_reflectance_back, $front_transmittance_back, $back_reflectance, $internal )`. Single precision: `cascade_reflectance_f32` with the same arguments.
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
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is not finite or is outside 0 to 1. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The result is not finite. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: cascade_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(cascade_reflectance);

printf "%.6f\n", cascade_reflectance( 0.04, 0.96, 0.04, 0.96, 0.04, 0.9 );
```

Output:

```text
0.069899
```

- **Method:** It adds the power of all bounces between the two surfaces.

#### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `Math::RiceMath::Thinfilm::cascade_transmittance( $front_transmittance, $front_reflectance_back, $back_reflectance, $back_transmittance, $internal )`. Single precision: `cascade_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `front_transmittance` | number | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
| `front_reflectance_back` | number | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
| `back_reflectance` | number | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
| `back_transmittance` | number | none | transmittance of the back surface from inside. | A finite number from 0 to 1. |
| `internal` | number | none | internal transmittance of the layer. | A finite number from 0 to 1. |

- **Result:** A Perl number. A number: the total transmittance.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is not finite or is outside 0 to 1. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: The result is not finite. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: cascade_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(cascade_transmittance);

printf "%.6f\n", cascade_transmittance( 0.96, 0.04, 0.04, 0.96, 0.9 );
```

Output:

```text
0.830516
```

- **Method:** It adds the power of all bounces between the two surfaces.

#### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `Math::RiceMath::Thinfilm::slab_reflectance( $polarization, $ambient, $slab, $exit, $wavelength, $angle )`. Single precision: `slab_reflectance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `slab` | layer hash | none | the plate, with a complex index and a thickness (limits as for a film). | none |
| `exit` | number | No unit | refractive index of the medium behind the plate. | A finite number above 0. |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: slab_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(slab_reflectance);

my $slab = { index => 1.5, thickness => 1000000 };
printf "%.6f\n", slab_reflectance( 's', 1, $slab, 1, 550, 0.3 );
```

Output:

```text
0.086331
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

#### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `Math::RiceMath::Thinfilm::slab_transmittance( $polarization, $ambient, $slab, $exit, $wavelength, $angle )`. Single precision: `slab_transmittance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | string or integer | none | the way the light wave swings. `S` or `P`. | none |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `slab` | layer hash | none | the plate, with a complex index and a thickness (limits as for a film). | none |
| `exit` | number | No unit | refractive index of the medium behind the plate. | A finite number above 0. |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `angle` | number | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: slab_transmittance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(slab_transmittance);

my $slab = { index => 1.5, thickness => 1000000 };
printf "%.6f\n", slab_transmittance( 's', 1, $slab, 1, 550, 0.3 );
```

Output:

```text
0.913669
```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### Group: Quarter-wave design

A quarter-wave layer is a layer that is one quarter of a wavelength thick. Stacks of such layers make good mirrors.

#### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `Math::RiceMath::Thinfilm::quarter_wave_thickness( $index, $wavelength, $tangential_index )`. Single precision: `quarter_wave_thickness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | complex | No unit | refractive index of the layer. | A finite number above 0. |
| `wavelength` | number | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
| `tangential_index` | number | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. |

- **Result:** A Perl number. The thickness, in the same length unit as the wavelength.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: `tangential_index` is equal to or more than `index`. A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: quarter_wave_thickness -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(quarter_wave_thickness);

printf "%.6f\n", quarter_wave_thickness( 1.5, 550, 0 );
```

Output:

```text
91.666667
```

- **Method:** It divides the wavelength by four times the normal index.

#### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `Math::RiceMath::Thinfilm::bragg_reflectance( $high, $low, $pairs, $ambient, $substrate )`. Single precision: `bragg_reflectance_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | number | none | index of the high-index layer, next to the ambient. | A finite number above 0. |
| `low` | number | none | index of the low-index layer. | A finite number above 0. |
| `pairs` | integer | none | number of high and low layer pairs. | A whole number, 0 or more. |
| `ambient` | number | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
| `substrate` | number | none | real refractive index of the substrate. | A finite number above 0. |

- **Result:** A Perl number. A number from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: bragg_reflectance -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(bragg_reflectance);

printf "%.6f\n", bragg_reflectance( 2.3, 1.38, 4, 1, 1.52 );
```

Output:

```text
0.956760
```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

#### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `Math::RiceMath::Thinfilm::bragg_bandwidth( $high, $low )`. Single precision: `bragg_bandwidth_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | number | none | index of the high-index layer. | A finite number above 0. |
| `low` | number | none | index of the low-index layer. | A finite number above 0. |

- **Result:** A Perl number. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).
- **Errors:**
  - `Math::RiceMath::Thinfilm::Error::InvalidInput`. Cause: An input is outside the limits above. Correct the argument that the error names in `field`.
  - `Math::RiceMath::Thinfilm::Error::NoValue`. Cause: A result that is not a finite number. Change the inputs so that the answer exists.
  - `Math::RiceMath::Thinfilm::Error::LibraryNotFound`. Cause: the C library file is missing. Build it, or set `RICEMATH_THINFILM_LIB`.
- **Example:**

<!-- example: bragg_bandwidth -->
```perl
use strict;
use warnings;
use Math::RiceMath::Thinfilm qw(bragg_bandwidth);

printf "%.6f\n", bragg_bandwidth( 2.3, 1.38 );
```

Output:

```text
0.321722
```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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
for encoding and bit definitions.
`LibraryNotFound` has a message, reason and empty field; C detail fields do not apply.

The core checks arguments in signature order. Invalid domains give `InvalidInput`;
valid inputs with no finite defined answer give `NoValue`. Wrong argument counts
and unequal spectrum lengths croak with text before the C call; malformed Perl
structures or FFI conversions can also throw ordinary Perl errors. Supply the
shapes above. The binding does not expose raw pointers or the C detail argument.

## Number types

- A Perl number is a double. An unsuffixed name, for example `film_reflectance`, calculates in
  double precision (`f64`).
- A name with the suffix `_f32`, for example `film_reflectance_f32`, rounds the inputs to single
  precision, calculates in single precision and gives the result as a Perl number.
- Single precision has about 7 decimal digits. Double precision has about 15.
- A complex input is a real number, `[re, im]` or `{ re => ..., im => ... }`. A complex result is a
  hash reference with `re` and `im`.
- A whole-number argument, such as `pairs`, must be a non-negative integer.

## Accuracy

The test suite compares the results of the library with the mpmath library at 60 digits and with
numpy. Each error is counted in units of machine epsilon times a scale of the case. Each function has a
bound, from 16 units for simple functions up to 256 units for the film and stack functions. The largest
error that was measured over all functions and both precisions is 46.499 units. It is the error of
`film_transmittance` in `f64` precision, where the bound is 256 units.
The Perl module adds no error: its results have the same bits as the C library, and the C
library has the bits of the Rust core. See the
[validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-09)

- Install the Perl module with `cpanm Math::RiceMath::Thinfilm`. It is on CPAN (version 0.1.2).
- To build it from a checkout instead, use the `perl/` folder of this repository.
- Every function has a double-precision name and a single-precision name with the suffix `_f32`.
- Errors are exception objects with the kind, field and reason of the failure.

### 0.1.0 (2026-12-08)

- First release of the Rust library. The Perl module did not exist yet.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Technical notes

For people who maintain the module.

### Why this route

FFI::Platypus 2.00 or later is the only runtime dependency. It calls the C library
that wraps the Rust core, adding no optical formulas or Perl extension. Both
precisions retain the core result bits after conversion to Perl numbers.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -c` for every Perl source and `podchecker` for modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3, when installed.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each source, when installed.
4. If FFI::Platypus and Test2::V0 are installed, build the release C library,
   generate Rust reference results into `target/perl/fixture_results.tsv`, and run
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


## Uncertainty

Plain calls do not change. A call with plain numbers has the same signature, the same return type, the same bits and the same error messages as before. This section is for the case where your inputs come from measurements and you want to know how far the result can be off.

To add an uncertainty, give an input as the hash reference `{ value => ..., std_dev => ... }`. You can mix records and plain numbers in one call. A plain number counts as an exact input (`std_dev` 0). `std_dev` has the unit of its input: for a temperature, it is a difference. A complex input is `{ re => $record, im => $record }`; a layer is `{ index => ..., thickness => $record }`.

```perl
use Math::RiceMath::Thinfilm qw(brewster_angle);

# plain call: a number
my $angle = brewster_angle( 1.0, 1.5 );    # 0.982793723247329

# uncertain call: the same function, with records
my $r = brewster_angle( { value => 1.0, std_dev => 0.001 }, { value => 1.5, std_dev => 0.001 } );
# $r->{value}    0.982793723247329 (the same bits as the plain call)
# $r->{std_dev}  0.0005547001962252292
# $r->{gradient} [ -0.46153846153846156, 0.3076923076923077 ]
```

The result has `value`, `std_dev`, `gradient`, `warnings`, `unavailable` and `inputs`. The `gradient` holds the derivative of each output with respect to each input, in the order of `inputs`. A complex output gives `value`, `std_dev` and `gradient` as `{ re, im }`; a function with several outputs gives array references.

The inputs count as independent. If two inputs are not independent, the `std_dev` of the result is not right. Use the gradient to correct it: for a covariance matrix `C` of the inputs (the squares of the `std_dev` values on its diagonal), the variance of output `k` is the sum over `i` and `j` of `g[i] * g[j] * C[i][j]`, with `g` the gradient row of that output.

```perl
# two inputs with a correlation of 0.4
my ( $g, $u, $rho ) = ( $r->{gradient}, [ 0.001, 0.001 ], 0.4 );
my $variance = $g->[0]**2 * $u->[0]**2 + $g->[1]**2 * $u->[1]**2
    + 2 * $g->[0] * $g->[1] * $u->[0] * $u->[1] * $rho;
my $std_dev = sqrt $variance;
```

- `warnings` is an array reference. When an input is within two standard deviations of the end of its range, or of a place where the formula changes, the result is complete and has a `near_limit` warning that names the input. Each warning also goes to `carp`.
- When a jump makes one output meaningless, that output is `undef` and `unavailable` maps its name to the reason. The other outputs are normal. When no output is left, the call dies.
- A `std_dev` that is negative, infinite or NaN dies with an error that names `std_dev`. A nominal value outside its range is an error, as in the plain call.
- An `Uncertain` object of the RiceMath uncertain library dies with an error, because its correlations would be lost. Pass `{ value => ..., std_dev => ... }` records.

The calculation is the one of the core, through the `_propagate` exports of the C library. No formula is written in Perl.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

