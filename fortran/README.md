# ricemath-thinfilm for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour. This is a Fortran 2018
module over the C library of ricemath-thinfilm. All reals are `real(8)`.

## Install

The module is not in a package registry. Build it from a checkout. You need Rust,
`gfortran` and, if you like, `fpm`. First build the C library:

```sh
cargo build --offline --locked --release -p ricemath-thinfilm-capi
```

Then compile the two binding files and your program with `gfortran`. Save the example
below as `example.f90`:

```sh
mkdir -p target/fortran
gfortran -ffree-line-length-none -std=f2018 -J target/fortran -c fortran/src/ricemath_thinfilm_c.f90 -o target/fortran/ricemath_thinfilm_c.o
gfortran -ffree-line-length-none -std=f2018 -J target/fortran -c fortran/src/ricemath_thinfilm.f90 -o target/fortran/ricemath_thinfilm.o
gfortran -std=f2018 -I target/fortran example.f90 target/fortran/ricemath_thinfilm_c.o target/fortran/ricemath_thinfilm.o -Ltarget/release -Wl,-rpath,"$PWD/target/release" -lricemath_thinfilm_capi -o example
./example
```

With `fpm`, run `fpm build` in the `fortran` folder. The file `fortran/fpm.toml` links the C library.
Put `target/release` on your library path first.

## Example

```fortran
program user_page
  use ricemath_thinfilm
  implicit none
  real(8) :: reflected, angle
  integer :: status
  type(rm_error_detail) :: detail

  status = thinfilm_interface_reflectance(RM_POLARIZATION_S, (1.0d0, 0.0d0), &
      (1.5d0, 0.0d0), 0.0d0, reflected)
  if (status == RM_OK) print '(a,f8.6)', 'Reflectance: ', reflected

  status = thinfilm_brewster_angle(-1.0d0, 1.5d0, angle, detail)
  if (status /= RM_OK) then
    print '(a,i0)', 'Status: ', status
    print '(a,i0)', 'Kind: ', thinfilm_error_kind(status)
    print '(a,i0)', 'Argument: ', int(iand(ishft(detail%code, -8), 255)) - 1
    print '(a)', 'Reason: '//thinfilm_detail_text(detail)
  end if
end program user_page
```

Output:

```text
Reflectance: 0.040000
Status: 257
Kind: 1
Argument: 0
Reason: must be greater than 0
```

The first call gives the share of light that bare glass (index 1.5) reflects from air at normal incidence.
The second call has a bad input (an index below 0), so it fails and the module tells you why.

## Inputs and errors

Use `use ricemath_thinfilm`. Each function is a Fortran function that returns an integer status.
The result goes into the argument `out`, which comes after the inputs. The last argument is `detail`.
It is optional.

- Complex indices are `complex(8)`: n + i k. Indices have no unit. Passive media have n above 0 and k 0 or more.
- Angles are in radians from the normal.
- Thickness, wavelength, depth and roughness share one length unit of your choice.
- Polarization is `RM_POLARIZATION_S` or `RM_POLARIZATION_P`.
- A layer is `type(rm_layer)` with the fields `index` and `thickness`. A stack has at most `RM_MAX_LAYERS` (64) layers, ambient first.
- Arrays are assumed-shape arrays. Their lengths come from the array. Arrays that must match in length give a status of `RM_INVALID_INPUT` when they do not.

**How to read an error.** A status of `RM_OK` (0) means success. Any other value is an error code.
Use `thinfilm_error_kind(status)` to get the kind: `RM_INVALID_INPUT` (1), `RM_NO_VALUE` (2),
`RM_NULL_POINTER` (3), `RM_PANIC` (4) or `RM_UNKNOWN_ERROR` (5). Test the status with `/= RM_OK`.
Pass a `type(rm_error_detail)` as `detail` for more. `thinfilm_detail_text(detail)` gives the reason as text.
The number of the argument that failed is `iand(ishft(detail%code, -8), 255) - 1`; a value of -1 means none.
On an error the value in `out` is not set.

## Functions

Each function is shown as a call, with the inputs, the result and the cases in which it fails.
The name has the prefix `thinfilm_`. The section title is the name without it.

### normal_index

`status = thinfilm_normal_index(index, tangential_index, out, detail)`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The result is not finite.

### fresnel_reflection

`status = thinfilm_fresnel_reflection(polarization, incident, transmitted, tangential_index, out, detail)`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### fresnel_transmission

`status = thinfilm_fresnel_transmission(polarization, incident, transmitted, tangential_index, out, detail)`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### interface_reflectance

`status = thinfilm_interface_reflectance(polarization, incident, transmitted, tangential_index, out, detail)`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### interface_transmittance

`status = thinfilm_interface_transmittance(polarization, incident, transmitted, tangential_index, out, detail)`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

### brewster_angle

`status = thinfilm_brewster_angle(incident, transmitted, out, detail)`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### critical_angle

`status = thinfilm_critical_angle(incident, transmitted, out, detail)`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

### refraction_angle

`status = thinfilm_refraction_angle(incident, transmitted, angle, out, detail)`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

### film_reflection

`status = thinfilm_film_reflection(polarization, ambient, film, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### film_transmission

`status = thinfilm_film_transmission(polarization, ambient, film, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### film_reflectance

`status = thinfilm_film_reflectance(polarization, ambient, film, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that is reflected. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### film_transmittance

`status = thinfilm_film_transmittance(polarization, ambient, film, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that goes through. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

### internal_transmittance

`status = thinfilm_internal_transmittance(layer, tangential_index, wavelength, out, detail)`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### cascade_reflectance

`status = thinfilm_cascade_reflectance(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal, out, detail)`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_reflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `front_transmittance_back`: transmittance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total reflectance. It goes into `out`; the function returns the status.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### cascade_transmittance

`status = thinfilm_cascade_transmittance(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal, out, detail)`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance. It goes into `out`; the function returns the status.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### slab_reflectance

`status = thinfilm_slab_reflectance(polarization, ambient, slab, exit, wavelength, angle, out, detail)`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### slab_transmittance

`status = thinfilm_slab_transmittance(polarization, ambient, slab, exit, wavelength, angle, out, detail)`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### pseudo_dielectric

`status = thinfilm_pseudo_dielectric(r_p, r_s, ambient, angle, out, detail)`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function. It goes into `out`; the function returns the status.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

### quarter_wave_thickness

`status = thinfilm_quarter_wave_thickness(index, wavelength, tangential_index, out, detail)`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

### bragg_reflectance

`status = thinfilm_bragg_reflectance(high, low, pairs, ambient, substrate, out, detail)`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### bragg_bandwidth

`status = thinfilm_bragg_bandwidth(high, low, out, detail)`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### ellipsometric_angles

`status = thinfilm_ellipsometric_angles(r_p, r_s, out, detail)`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. It goes into `out`; the function returns the status.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

### chromaticity

`status = thinfilm_chromaticity(xyz, out, detail)`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`. It goes into `out`; the function returns the status.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

### cielab

`status = thinfilm_cielab(xyz, white, out, detail)`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. It goes into `out`; the function returns the status.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

### stack_reflection

`status = thinfilm_stack_reflection(polarization, ambient, layers, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### stack_transmission

`status = thinfilm_stack_transmission(polarization, ambient, layers, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### stack_reflectance

`status = thinfilm_stack_reflectance(polarization, ambient, layers, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### stack_transmittance

`status = thinfilm_stack_transmittance(polarization, ambient, layers, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

### stack_absorptance

`status = thinfilm_stack_absorptance(polarization, ambient, layers, substrate, wavelength, angle, out, detail)`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: one minus the reflectance minus the transmittance. It goes into `out`; the function returns the status.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### tristimulus

`status = thinfilm_tristimulus(spectrum, x_weights, y_weights, z_weights, out, detail)`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `y_weights`: the same for Y.
- `z_weights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. It goes into `out`; the function returns the status.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.


## More functions

These functions are in the module too. Their inputs, units and errors follow the same rules as above.
The page of the C library describes each one under the name with the prefix `rm_`.
Read it in [docs/c-api.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md).

- `thinfilm_ideal_ar_index`
- `thinfilm_quarter_wave_ar_reflectance`
- `thinfilm_v_coat_thicknesses`
- `thinfilm_rho_from_angles`
- `thinfilm_ellipsometric_nsc`
- `thinfilm_pseudo_dielectric_from_angles`
- `thinfilm_incoherent_stack_reflectance`
- `thinfilm_incoherent_stack_transmittance`
- `thinfilm_incoherent_stack_absorptance`
- `thinfilm_stack_layer_absorptance`
- `thinfilm_stack_flux_at`
- `thinfilm_stack_absorption_density`
- `thinfilm_stack_layer_absorptances`
- `thinfilm_stack_ellipsometric_angles`
- `thinfilm_tir_phase_shifts`
- `thinfilm_tir_phase_difference`
- `thinfilm_penetration_depth`
- `thinfilm_xyz_from_cielab`
- `thinfilm_cielch`
- `thinfilm_delta_e76`
- `thinfilm_delta_e2000`
- `thinfilm_rough_reflection`
- `thinfilm_debye_waller_reflection`
- `thinfilm_rough_transmission`
- `thinfilm_rough_interface_reflectance`
- `thinfilm_film_phase_thickness`
- `thinfilm_film_extremum_wavelength`
- `thinfilm_film_thickness_from_fringes`

## Not in this language

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

### Unreleased

Fortran module `ricemath_thinfilm` for every C function except the batch functions. The module
`ricemath_thinfilm_uncertain` gives each in-scope function a generic name that also takes
`measured` inputs. Plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
