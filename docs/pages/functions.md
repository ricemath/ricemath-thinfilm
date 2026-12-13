# ricemath-thinfilm

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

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

Each function takes real numbers of type `f32` or `f64`. The result is `Ok(value)`, or an error when an input is out of range or the result has no value.

## Angles

These functions find the angles of a light ray at one boundary between two clear materials.

### brewster_angle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the arctangent of the ratio of the two indices.

### critical_angle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### refraction_angle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

**Method:** It uses Snell's law, which links the two angles and the two indices.

## Colour

These functions turn a spectrum (how much light the film reflects at each wavelength) into colour values. The library holds no colour tables. You give the tables.

### tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `y_weights`: the same for Y.
- `z_weights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

**Method:** It divides X and Y by the sum X + Y + Z.

### cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

## Ellipsometry

Ellipsometry measures a film by the change in polarization of the light that it reflects. These functions link the measured angles to the reflection values.

### ellipsometric_angles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### pseudo_dielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

## Single film

These functions work on one layer on a substrate. They use the Airy formula, which adds all the light that bounces inside the layer.

### film_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the reflections inside the film with the Airy formula.

### film_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the transmitted waves inside the film with the Airy formula.

### film_reflectance

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that is reflected.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the square of the size of the Airy reflection coefficient.

### film_transmittance

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that goes through.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

## Multilayer stack

These functions work on any number of layers between the ambient and a substrate.

### stack_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stack_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stack_reflectance

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the square of the size of the stack reflection coefficient.

### stack_transmittance

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### stack_absorptance

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: one minus the reflectance minus the transmittance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

## Boundaries (Fresnel)

These functions work on one flat boundary between two materials. The materials can absorb light.

### normal_index

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### fresnel_reflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### fresnel_transmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### interface_reflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

### interface_transmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

## Thick layers (incoherent)

A thick layer, for example a glass plate or a wafer, gives no interference fringes in broad-band light. These functions add the light power, not the wave.

### internal_transmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the exponential of minus the absorption along the path in the layer.

### cascade_reflectance

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_reflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `front_transmittance_back`: transmittance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total reflectance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

**Method:** It adds the power of all bounces between the two surfaces.

### cascade_transmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

**Method:** It adds the power of all bounces between the two surfaces.

### slab_reflectance

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the power of all bounces between the two faces of the plate.

### slab_transmittance

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the power of all bounces between the two faces of the plate.

## Quarter-wave design

A quarter-wave layer is a layer that is one quarter of a wavelength thick. Stacks of such layers make good mirrors.

### quarter_wave_thickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

**Method:** It divides the wavelength by four times the normal index.

### bragg_reflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### bragg_bandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

## More optical and colour functions

### tir_phase_shifts

**In plain words:** Tells you how total internal reflection changes the phase of S and P light. You need it to design a prism that changes polarization.

**Inputs:**
- `incident`: Real refractive index of the incident medium. Unit: none. Limits: Finite; > 0.
- `transmitted`: Real refractive index of the transmitted medium. Unit: none. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** Two numbers `[s, p]` in radians, the S and P reflection phases.

**It fails when:** An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.

**Method:** It takes the arguments of the S and P Fresnel reflection coefficients.

### tir_phase_difference

**In plain words:** Tells you the phase difference between P and S light after total internal reflection. You need it to design a phase retarder.

**Inputs:**
- `incident`: Real refractive index of the incident medium. Unit: none. Limits: Finite; > 0.
- `transmitted`: Real refractive index of the transmitted medium. Unit: none. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** A number in radians: P phase minus S phase.

**It fails when:** An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.

**Method:** It subtracts the S reflection phase from the P reflection phase.

### penetration_depth

**In plain words:** Tells you how far the light field reaches past a surface during total internal reflection. You need it to set the sensing depth of a surface sensor.

**Inputs:**
- `incident`: Real refractive index of the incident medium. Unit: none. Limits: Finite; > 0.
- `transmitted`: Real refractive index of the transmitted medium. Unit: none. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.

**Result:** A length: the distance where the field amplitude falls to 1/e of its surface value.

**It fails when:** An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.

**Method:** It divides the wavelength by 2 pi times the imaginary normal index.

### xyz_from_cielab

**In plain words:** Tells you the XYZ colour values of a CIELAB colour. You need it to return a measured colour to XYZ.

**Inputs:**
- `lab`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.
- `white`: [X, Y, Z]. Unit: colour coordinates. Limits: Three finite numbers; each > 0.

**Result:** Three numbers `[X, Y, Z]`, on the scale of the supplied white.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It applies the inverse CIE cube-root and linear formulas.

### cielch

**In plain words:** Tells you the lightness, chroma and hue of a CIELAB colour. You need it to describe a colour by its strength and hue.

**Inputs:**
- `lab`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.

**Result:** Three numbers `[L*, C*, h]`: lightness, chroma and hue; h is in radians from 0 to 2 pi.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the length and angle of the a* and b* coordinates.

### delta_e76

**In plain words:** Tells you the distance between two colours in CIELAB. You need it for a simple measure of colour difference.

**Inputs:**
- `lab1`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.
- `lab2`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.

**Result:** A number with no unit: the CIE 1976 colour difference.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It takes the Euclidean distance between the two CIELAB triples.

### delta_e2000

**In plain words:** Tells you the difference between two colours with the CIEDE2000 correction for the eye. You need it to compare small colour differences.

**Inputs:**
- `lab1`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.
- `lab2`: [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers.

**Result:** A number with no unit: the CIEDE2000 colour difference.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses CIEDE2000 with all three parametric factors set to 1.

### stack_ellipsometric_angles

**In plain words:** Tells you the ellipsometer angles of a stack of layers. You need it to compare a coating design with a measurement.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `substrate`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** Two numbers `[psi, delta]` in radians; psi is from 0 to pi/2 and delta is from -pi to pi.

**It fails when:** An input is outside the limits above. A result is not finite. Either reflection coefficient is zero.

**Method:** It converts the P and S stack reflection coefficients to ellipsometric angles.

### rho_from_angles

**In plain words:** Tells you the complex ratio of P reflection to S reflection from ellipsometer angles. You need it to use measured angles in other formulas.

**Inputs:**
- `psi`: Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2.
- `delta`: Ellipsometer phase difference. Unit: rad. Limits: Finite.

**Result:** A complex number: the ratio rP/rS, with no unit.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It evaluates tan(psi) times exp(i delta).

### ellipsometric_nsc

**In plain words:** Tells you three normalized values from ellipsometer angles. You need them to compare polarization measurements.

**Inputs:**
- `psi`: Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2.
- `delta`: Ellipsometer phase difference. Unit: rad. Limits: Finite.

**Result:** Three numbers `[N, C, S]` with no unit; their squared values sum to 1.

**It fails when:** An input is outside the limits above.

**Method:** It evaluates N = cos(2 psi), C = sin(2 psi) cos(delta) and S = sin(2 psi) sin(delta).

### pseudo_dielectric_from_angles

**In plain words:** Tells you the apparent dielectric function from ellipsometer angles. You need it for a quick material check without a layer model.

**Inputs:**
- `psi`: Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2.
- `delta`: Ellipsometer phase difference. Unit: rad. Limits: Finite.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 < angle < pi/2.

**Result:** A complex number: the apparent dielectric function, with no unit.

**It fails when:** An input is outside the limits above. A result is not finite. The incidence angle is zero, or rho is -1.

**Method:** It converts the angles to rho and inverts the two-phase ellipsometry formula.

### film_phase_thickness

**In plain words:** Tells you how much phase a light wave gains in one pass through a film. You need it to find an interference order.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `film`: Layer index and thickness. Unit: length for thickness; none for index. Limits: index.re > 0, index.im >= 0, thickness >= 0; all finite.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** A complex number in radians: its real part is phase and its imaginary part gives attenuation.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It evaluates beta = 2 pi times thickness times normal index divided by wavelength.

### film_extremum_wavelength

**In plain words:** Tells you the wavelength of a film interference maximum or minimum. You need it to place a fringe at a chosen wavelength.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `film_index`: Real refractive index of the film. Unit: none. Limits: Finite; > 0.
- `thickness`: Film thickness. Unit: length. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `order`: Interference order. Unit: none. Limits: Finite whole number; >= 1.

**Result:** A wavelength in the thickness unit; odd and even orders give the two kinds of extrema.

**It fails when:** An input is outside the limits above. A result is not finite. The film index is not greater than the ambient index times sin(angle).

**Method:** It evaluates wavelength = 4 times thickness times normal index divided by order.

### film_thickness_from_fringes

**In plain words:** Tells you a film thickness from two adjacent fringes of the same kind. You need it to measure a clear film from its spectrum.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `film_index`: Real refractive index of the film. Unit: none. Limits: Finite; > 0.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `wavelength_1`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `wavelength_2`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.

**Result:** A thickness in the wavelength unit, for constant index and orders that differ by 2.

**It fails when:** An input is outside the limits above. A result is not finite. The wavelengths are equal. The film index is not greater than the ambient index times sin(angle).

**Method:** It divides the product of the wavelengths by twice the normal index times their absolute difference.

### incoherent_stack_reflectance

**In plain words:** Tells you how much light a stack of thick layers reflects, with no fringes. You need it to calculate broad-band light through plates.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `exit`: Real refractive index of the exit medium. Unit: none. Limits: Finite; > 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** A power share with no unit.

**It fails when:** An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### incoherent_stack_transmittance

**In plain words:** Tells you how much light a stack of thick layers transmits, with no fringes. You need it to calculate broad-band light through plates.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `exit`: Real refractive index of the exit medium. Unit: none. Limits: Finite; > 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** A power share with no unit.

**It fails when:** An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### incoherent_stack_absorptance

**In plain words:** Tells you how much light a stack of thick layers absorbs, with no fringes. You need it to calculate broad-band light through plates.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `exit`: Real refractive index of the exit medium. Unit: none. Limits: Finite; > 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** A power share with no unit.

**It fails when:** An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### ideal_ar_index

**In plain words:** Tells you the ideal index of a single layer that removes reflection. You need it to choose a material for a quarter-wave coating.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `substrate`: Real refractive index of the substrate. Unit: none. Limits: Finite; > 0.

**Result:** A positive refractive index with no unit, for normal incidence.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It takes the geometric mean of the ambient and substrate indices.

### quarter_wave_ar_reflectance

**In plain words:** Tells you how much a quarter-wave antireflection film reflects. You need it to check a material at the design wavelength.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `film`: Real refractive index of film. Unit: none. Limits: Finite; > 0.
- `substrate`: Real refractive index of the substrate. Unit: none. Limits: Finite; > 0.

**Result:** A power share with no unit, for normal incidence.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the quarter-wave single-film reflection formula.

### v_coat_thicknesses

**In plain words:** Tells you the thicknesses of two layers that remove reflection at one wavelength. You need it to design a two-layer antireflection coating.

**Inputs:**
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `outer`: Real refractive index of the outer coating layer. Unit: none. Limits: Finite; > 0.
- `inner`: Real refractive index of the inner coating layer. Unit: none. Limits: Finite; > 0.
- `substrate`: Real refractive index of the substrate. Unit: none. Limits: Finite; > 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.

**Result:** Two lengths `[outer, inner]` in the wavelength unit, for normal incidence.

**It fails when:** An input is outside the limits above. A result is not finite. No zero-reflection solution has both phases in (0, pi/2].

**Method:** It solves the two-layer zero-reflection equations for phases in (0, pi/2].

### stack_layer_absorptance

**In plain words:** Tells you how much light one layer in a stack absorbs. You need it to find which layer heats up.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `substrate`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `layer`: Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length.

**Result:** A power share with no unit for the selected layer.

**It fails when:** An input is outside the limits above. A result is not finite. The incident power is not positive.

**Method:** It subtracts the flux at the bottom of the layer from the flux at its top.

### stack_layer_absorptances

**In plain words:** Tells you how much light each layer in a stack absorbs. You need it to compare heat and loss across a coating.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `substrate`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.

**Result:** An array of power shares with no unit, one per layer in input order.

**It fails when:** An input is outside the limits above. A result is not finite. The incident power is not positive.

**Method:** It takes the difference of the top and bottom flux for each layer.

### stack_flux_at

**In plain words:** Tells you the net light power at a depth inside a layer. You need it to follow energy through a coating.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `substrate`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `layer`: Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length.
- `depth`: Distance from the top of the selected layer. Unit: length. Limits: Finite; >= 0; <= layer thickness.

**Result:** A number with no unit: net power toward the substrate divided by incident power.

**It fails when:** An input is outside the limits above. A result is not finite. The incident power is not positive.

**Method:** It evaluates the normal Poynting flux from forward and backward waves.

### stack_absorption_density

**In plain words:** Tells you how much light a small part of a layer absorbs per unit depth. You need it to locate heat inside a coating.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `ambient`: Real refractive index of the ambient medium. Unit: none. Limits: Finite; > 0.
- `layers`: Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed.
- `substrate`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `angle`: Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2.
- `layer`: Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length.
- `depth`: Distance from the top of the selected layer. Unit: length. Limits: Finite; >= 0; <= layer thickness.

**Result:** A number in inverse length units: absorbed power per depth divided by incident power.

**It fails when:** An input is outside the limits above. A result is not finite. The incident power is not positive.

**Method:** It takes the negative depth derivative of the normalized normal flux.

### rough_reflection

**In plain words:** Tells you how surface roughness changes the reflected wave at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `incident`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `transmitted`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `tangential_index`: Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `roughness`: Root mean square surface height. Unit: length. Limits: Finite; >= 0.

**Result:** A complex amplitude coefficient with no unit.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the Nevot-Croce reflection factor.

### debye_waller_reflection

**In plain words:** Tells you how surface roughness changes the reflected wave at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `incident`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `transmitted`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `tangential_index`: Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `roughness`: Root mean square surface height. Unit: length. Limits: Finite; >= 0.

**Result:** A complex amplitude coefficient with no unit.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the Debye-Waller reflection factor.

### rough_transmission

**In plain words:** Tells you how surface roughness changes the transmitted wave at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `incident`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `transmitted`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `tangential_index`: Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `roughness`: Root mean square surface height. Unit: length. Limits: Finite; >= 0.

**Result:** A complex amplitude coefficient with no unit.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the Nevot-Croce transmission factor.

### rough_interface_reflectance

**In plain words:** Tells you how surface roughness changes the reflected power at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Inputs:**
- `polarization`: Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p.
- `incident`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `transmitted`: Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0.
- `tangential_index`: Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0.
- `wavelength`: Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness.
- `roughness`: Root mean square surface height. Unit: length. Limits: Finite; >= 0.

**Result:** A power share with no unit.

**It fails when:** An input is outside the limits above. A result is not finite.

**Method:** It uses the squared size of the Nevot-Croce reflection amplitude.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
