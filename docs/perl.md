# Perl

## Status

`Math::RiceMath::Thinfilm` version 0.1.0 is in `perl/` and is not on CPAN.
The distribution does not bundle the C shared library. Perl 5.20 or later is required.

## Why this route

FFI::Platypus calls the existing C library, which wraps the Rust core. The Perl
binding adds no optical formulas and needs no Perl extension of its own. Its only
runtime dependency is FFI::Platypus 2.00 or later. Both precisions use the same
core implementation and retain its result bits after conversion to Perl numbers.

## Setup

Install FFI::Platypus in your Perl environment, then from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-thinfilm-capi
perl -Iperl/lib perl/examples/example.pl
```

The binding looks for `target/release/libricemath_thinfilm_capi.so` on Linux or
`target/release/libricemath_thinfilm_capi.dylib` on macOS, relative to the source
distribution. To use another build, set `RICEMATH_THINFILM_LIB` to its absolute
path. An explicit path takes precedence; a missing file throws `LibraryNotFound`
on the first numerical call. Loading the module alone does not load the library.

For a local installation of the Perl distribution:

```sh
cd perl
perl Makefile.PL
make
make install
```

After installation, set `RICEMATH_THINFILM_LIB` to the separately built library.
Tests use Test2::V0; install it to run the test suite. Neither the distribution
commands nor the gate upload anything to CPAN.

## API

Nothing is exported by default. Import selected names with
`use Math::RiceMath::Thinfilm qw(film_reflectance);`, or call fully qualified names.
Arguments are positional in the table's order. An unsuffixed name selects f64;
`_f32` selects f32 arithmetic, with inputs rounded to that precision. Both return
Perl numbers for real components. See the [C guide](c-api.md) and
[specifications](../spec/) for mathematical domains and conventions.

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

Each precision has a row below. `number`, `complex`, and bracketed results mean
respectively a Perl number, a complex hash reference, and an array reference.

| Function | Arguments | Result |
|---|---|---|
| `brewster_angle` | `incident, transmitted` | number: angle |
| `brewster_angle_f32` | `incident, transmitted` | number: angle |
| `critical_angle` | `incident, transmitted` | number: angle |
| `critical_angle_f32` | `incident, transmitted` | number: angle |
| `refraction_angle` | `incident, transmitted, angle` | number: refracted angle |
| `refraction_angle_f32` | `incident, transmitted, angle` | number: refracted angle |
| `tir_phase_shifts` | `incident, transmitted, angle` | [s phase, p phase] |
| `tir_phase_shifts_f32` | `incident, transmitted, angle` | [s phase, p phase] |
| `tir_phase_difference` | `incident, transmitted, angle` | number: p minus s phase |
| `tir_phase_difference_f32` | `incident, transmitted, angle` | number: p minus s phase |
| `penetration_depth` | `incident, transmitted, angle, wavelength` | number: evanescent amplitude depth |
| `penetration_depth_f32` | `incident, transmitted, angle, wavelength` | number: evanescent amplitude depth |
| `tristimulus` | `spectrum, x_weights, y_weights, z_weights` | [X, Y, Z], perfect reflector Y = 100 |
| `tristimulus_f32` | `spectrum, x_weights, y_weights, z_weights` | [X, Y, Z], perfect reflector Y = 100 |
| `chromaticity` | `xyz` | [x, y] |
| `chromaticity_f32` | `xyz` | [x, y] |
| `cielab` | `xyz, white` | [L*, a*, b*] |
| `cielab_f32` | `xyz, white` | [L*, a*, b*] |
| `xyz_from_cielab` | `lab, white` | [X, Y, Z] |
| `xyz_from_cielab_f32` | `lab, white` | [X, Y, Z] |
| `cielch` | `lab` | [L*, C*, h], hue in radians |
| `cielch_f32` | `lab` | [L*, C*, h], hue in radians |
| `delta_e76` | `lab1, lab2` | number: colour difference |
| `delta_e76_f32` | `lab1, lab2` | number: colour difference |
| `delta_e2000` | `lab1, lab2` | number: colour difference |
| `delta_e2000_f32` | `lab1, lab2` | number: colour difference |
| `normal_index` | `index, tangential_index` | complex: forward normal index |
| `normal_index_f32` | `index, tangential_index` | complex: forward normal index |
| `fresnel_reflection` | `polarization, incident, transmitted, tangential_index` | complex: reflection amplitude |
| `fresnel_reflection_f32` | `polarization, incident, transmitted, tangential_index` | complex: reflection amplitude |
| `fresnel_transmission` | `polarization, incident, transmitted, tangential_index` | complex: transmission amplitude |
| `fresnel_transmission_f32` | `polarization, incident, transmitted, tangential_index` | complex: transmission amplitude |
| `interface_reflectance` | `polarization, incident, transmitted, tangential_index` | number: power reflectance |
| `interface_reflectance_f32` | `polarization, incident, transmitted, tangential_index` | number: power reflectance |
| `interface_transmittance` | `polarization, incident, transmitted, tangential_index` | number: power transmittance |
| `interface_transmittance_f32` | `polarization, incident, transmitted, tangential_index` | number: power transmittance |
| `rough_reflection` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `rough_reflection_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `debye_waller_reflection` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `debye_waller_reflection_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough reflection amplitude |
| `rough_transmission` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough transmission amplitude |
| `rough_transmission_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | complex: rough transmission amplitude |
| `rough_interface_reflectance` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | number: rough power reflectance |
| `rough_interface_reflectance_f32` | `polarization, incident, transmitted, tangential_index, wavelength, roughness` | number: rough power reflectance |
| `film_reflection` | `polarization, ambient, film, substrate, wavelength, angle` | complex: reflection amplitude |
| `film_reflection_f32` | `polarization, ambient, film, substrate, wavelength, angle` | complex: reflection amplitude |
| `film_transmission` | `polarization, ambient, film, substrate, wavelength, angle` | complex: transmission amplitude |
| `film_transmission_f32` | `polarization, ambient, film, substrate, wavelength, angle` | complex: transmission amplitude |
| `film_reflectance` | `polarization, ambient, film, substrate, wavelength, angle` | number: power reflectance |
| `film_reflectance_f32` | `polarization, ambient, film, substrate, wavelength, angle` | number: power reflectance |
| `film_transmittance` | `polarization, ambient, film, substrate, wavelength, angle` | number: power transmittance |
| `film_transmittance_f32` | `polarization, ambient, film, substrate, wavelength, angle` | number: power transmittance |
| `film_phase_thickness` | `ambient, film, wavelength, angle` | complex: phase thickness |
| `film_phase_thickness_f32` | `ambient, film, wavelength, angle` | complex: phase thickness |
| `film_extremum_wavelength` | `ambient, film_index, thickness, angle, order` | number: wavelength |
| `film_extremum_wavelength_f32` | `ambient, film_index, thickness, angle, order` | number: wavelength |
| `film_thickness_from_fringes` | `ambient, film_index, angle, wavelength_1, wavelength_2` | number: thickness |
| `film_thickness_from_fringes_f32` | `ambient, film_index, angle, wavelength_1, wavelength_2` | number: thickness |
| `internal_transmittance` | `layer, tangential_index, wavelength` | number: single-pass intensity attenuation |
| `internal_transmittance_f32` | `layer, tangential_index, wavelength` | number: single-pass intensity attenuation |
| `cascade_reflectance` | `front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal` | number: incoherent power reflectance |
| `cascade_reflectance_f32` | `front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal` | number: incoherent power reflectance |
| `cascade_transmittance` | `front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal` | number: incoherent power transmittance |
| `cascade_transmittance_f32` | `front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal` | number: incoherent power transmittance |
| `slab_reflectance` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power reflectance |
| `slab_reflectance_f32` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power reflectance |
| `slab_transmittance` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power transmittance |
| `slab_transmittance_f32` | `polarization, ambient, slab, exit, wavelength, angle` | number: incoherent power transmittance |
| `incoherent_stack_reflectance` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power reflectance |
| `incoherent_stack_reflectance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power reflectance |
| `incoherent_stack_transmittance` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power transmittance |
| `incoherent_stack_transmittance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent power transmittance |
| `incoherent_stack_absorptance` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent total absorptance |
| `incoherent_stack_absorptance_f32` | `polarization, ambient, layers, exit, wavelength, angle` | number: incoherent total absorptance |
| `quarter_wave_thickness` | `index, wavelength, tangential_index` | number: thickness |
| `quarter_wave_thickness_f32` | `index, wavelength, tangential_index` | number: thickness |
| `bragg_reflectance` | `high, low, pairs, ambient, substrate` | number: design-wavelength power reflectance, high index first |
| `bragg_reflectance_f32` | `high, low, pairs, ambient, substrate` | number: design-wavelength power reflectance, high index first |
| `ideal_ar_index` | `ambient, substrate` | number: ideal antireflection index |
| `ideal_ar_index_f32` | `ambient, substrate` | number: ideal antireflection index |
| `quarter_wave_ar_reflectance` | `ambient, film, substrate` | number: quarter-wave power reflectance |
| `quarter_wave_ar_reflectance_f32` | `ambient, film, substrate` | number: quarter-wave power reflectance |
| `v_coat_thicknesses` | `ambient, outer, inner, substrate, wavelength` | [outer thickness, inner thickness] |
| `v_coat_thicknesses_f32` | `ambient, outer, inner, substrate, wavelength` | [outer thickness, inner thickness] |
| `bragg_bandwidth` | `high, low` | number: fractional bandwidth in design wavelength / wavelength |
| `bragg_bandwidth_f32` | `high, low` | number: fractional bandwidth in design wavelength / wavelength |
| `stack_reflection` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: reflection amplitude |
| `stack_reflection_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: reflection amplitude |
| `stack_transmission` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: transmission amplitude |
| `stack_transmission_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | complex: transmission amplitude |
| `stack_reflectance` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power reflectance |
| `stack_reflectance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power reflectance |
| `stack_transmittance` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power transmittance |
| `stack_transmittance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: power transmittance |
| `stack_absorptance` | `polarization, ambient, layers, substrate, wavelength, angle` | number: total absorptance |
| `stack_absorptance_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | number: total absorptance |
| `stack_layer_absorptance` | `polarization, ambient, layers, substrate, wavelength, angle, layer` | number: selected layer absorptance |
| `stack_layer_absorptance_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer` | number: selected layer absorptance |
| `stack_layer_absorptances` | `polarization, ambient, layers, substrate, wavelength, angle` | [absorptance per layer] |
| `stack_layer_absorptances_f32` | `polarization, ambient, layers, substrate, wavelength, angle` | [absorptance per layer] |
| `stack_flux_at` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: net flux normalized to incident power |
| `stack_flux_at_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: net flux normalized to incident power |
| `stack_absorption_density` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: absorptance per unit length |
| `stack_absorption_density_f32` | `polarization, ambient, layers, substrate, wavelength, angle, layer, depth` | number: absorptance per unit length |
| `ellipsometric_angles` | `r_p, r_s` | [psi, delta] |
| `ellipsometric_angles_f32` | `r_p, r_s` | [psi, delta] |
| `pseudo_dielectric` | `r_p, r_s, ambient, angle` | complex: pseudo dielectric function |
| `pseudo_dielectric_f32` | `r_p, r_s, ambient, angle` | complex: pseudo dielectric function |
| `stack_ellipsometric_angles` | `ambient, layers, substrate, wavelength, angle` | [psi, delta] |
| `stack_ellipsometric_angles_f32` | `ambient, layers, substrate, wavelength, angle` | [psi, delta] |
| `rho_from_angles` | `psi, delta` | complex: ratio r_p / r_s |
| `rho_from_angles_f32` | `psi, delta` | complex: ratio r_p / r_s |
| `ellipsometric_nsc` | `psi, delta` | [N, S, C] |
| `ellipsometric_nsc_f32` | `psi, delta` | [N, S, C] |
| `pseudo_dielectric_from_angles` | `psi, delta, ambient, angle` | complex: pseudo dielectric function |
| `pseudo_dielectric_from_angles_f32` | `psi, delta, ambient, angle` | complex: pseudo dielectric function |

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
bit is set. See [C error details](c-api.md#outputs-pointers-panics-and-threads)
and the preceding error section for encoding and bit definitions.
`LibraryNotFound` has a message, reason and empty field; C detail fields do not apply.

The core checks arguments in signature order. Invalid domains give `InvalidInput`;
valid inputs with no finite defined answer give `NoValue`. Wrong argument counts
and unequal spectrum lengths croak with text before the C call; malformed Perl
structures or FFI conversions can also throw ordinary Perl errors. Supply the
shapes above. The binding does not expose raw pointers or the C detail argument.

## Lint and tests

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

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) using the setup above.
The five successful calls cover films, interfaces, angles, colour and quarter-wave
design; the final call catches an undefined critical angle. The fixed decimal
format is for display; it does not change the values returned by the binding.

```perl
package main;

use strict;
use warnings;

use Carp                     qw(croak);
use English                  qw( -no_match_vars );
use Math::RiceMath::Thinfilm qw(
    film_reflectance normal_index brewster_angle chromaticity quarter_wave_thickness
    critical_angle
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
