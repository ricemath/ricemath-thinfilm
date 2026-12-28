# ricemath-thinfilm for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

## Functions

<!-- functions:begin -->

| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `brewsterAngle` | `incident`: real refractive index of the first medium. No unit. A finite number above 0.; `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. | The angle in radians, above 0 and below pi/2. | Double, Float, Measured, Propagate |
| `criticalAngle` | `incident`: real refractive index of the first medium. No unit. A finite number above 0.; `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`. | The angle in radians, above 0 and below pi/2. | Double, Float, Measured, Propagate |
| `refractionAngle` | `incident`: real refractive index of the first medium. No unit. A finite number above 0.; `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | The angle of the bent ray in radians, from the normal. | Double, Float, Measured, Propagate |
| `tristimulus` | `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.; `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.; `y_weights`: the same for Y.; `z_weights`: the same for Z. | Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. | Double, Float |
| `chromaticity` | `xyz`: the three colour values `[X, Y, Z]`. Finite numbers. | Two numbers `[x, y]`. | Double, Float |
| `cielab` | `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.; `white`: the colour values of the white light. Finite numbers above 0. | Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. | Double, Float |
| `ellipsometricAngles` | `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.; `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0. | Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. | Double, Float, Measured, Propagate |
| `pseudoDielectric` | `r_p`: complex reflection coefficient for P light. Finite parts.; `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `angle`: angle of incidence in radians. Above 0 and less than pi/2. | A complex number: the pseudo dielectric function. | Double, Float, Measured, Propagate |
| `filmReflection` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A complex number: the amplitude reflection coefficient. | Double, Float, Measured, Propagate |
| `filmTransmission` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A complex number: the amplitude transmission coefficient. | Double, Float, Measured, Propagate |
| `filmReflectance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1: the share of the light power that is reflected. | Double, Float, Measured, Propagate |
| `filmTransmittance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1: the share of the light power that goes through. | Double, Float, Measured, Propagate |
| `stackReflection` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A complex number: the amplitude reflection coefficient. | Double, Float |
| `stackTransmission` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A complex number: the amplitude transmission coefficient. | Double, Float |
| `stackReflectance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1. | Double, Float |
| `stackTransmittance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1. | Double, Float |
| `stackAbsorptance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.; `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1: one minus the reflectance minus the transmittance. | Double, Float |
| `normalIndex` | `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | A complex number: the index of the wave along the normal. | Double, Float, Measured, Propagate |
| `fresnelReflection` | `polarization`: the way the light wave swings. `S` or `P`.; `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.; `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | A complex number: the Fresnel amplitude reflection coefficient. | Double, Float, Measured, Propagate |
| `fresnelTransmission` | `polarization`: the way the light wave swings. `S` or `P`.; `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.; `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | A complex number: the Fresnel amplitude transmission coefficient. | Double, Float, Measured, Propagate |
| `interfaceReflectance` | `polarization`: the way the light wave swings. `S` or `P`.; `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.; `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `interfaceTransmittance` | `polarization`: the way the light wave swings. `S` or `P`.; `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.; `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `internalTransmittance` | `layer`: a layer with a complex index and a thickness (limits as for a film).; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `cascadeReflectance` | `front_reflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.; `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.; `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.; `front_transmittance_back`: transmittance of the front surface from inside. A finite number from 0 to 1.; `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.; `internal`: internal transmittance of the layer. A finite number from 0 to 1. | A number: the total reflectance. | Double, Float, Measured, Propagate |
| `cascadeTransmittance` | `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.; `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.; `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.; `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.; `internal`: internal transmittance of the layer. A finite number from 0 to 1. | A number: the total transmittance. | Double, Float, Measured, Propagate |
| `slabReflectance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `slab`: the plate, with a complex index and a thickness (limits as for a film).; `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `slabTransmittance` | `polarization`: the way the light wave swings. `S` or `P`.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `slab`: the plate, with a complex index and a thickness (limits as for a film).; `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `quarterWaveThickness` | `index`: refractive index of the layer. No unit. A finite number above 0.; `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.; `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. | The thickness, in the same length unit as the wavelength. | Double, Float, Measured, Propagate |
| `braggReflectance` | `high`: index of the high-index layer, next to the ambient. A finite number above 0.; `low`: index of the low-index layer. A finite number above 0.; `pairs`: number of high and low layer pairs. A whole number, 0 or more.; `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.; `substrate`: real refractive index of the substrate. A finite number above 0. | A number from 0 to 1. | Double, Float, Measured, Propagate |
| `braggBandwidth` | `high`: index of the high-index layer. A finite number above 0.; `low`: index of the low-index layer. A finite number above 0. | The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). | Double, Float, Measured, Propagate |

### brewsterAngle

`fun brewsterAngle(incident: Double, transmitted: Double): Double`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

### criticalAngle

`fun criticalAngle(incident: Double, transmitted: Double): Double`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

### refractionAngle

`fun refractionAngle(incident: Double, transmitted: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

### tristimulus

`fun tristimulus(spectrum: DoubleArray, xWeights: DoubleArray, yWeights: DoubleArray, zWeights: DoubleArray): TristimulusResult`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

### chromaticity

`fun chromaticity(xyz: DoubleArray): ChromaticityResult`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

### cielab

`fun cielab(xyz: DoubleArray, white: DoubleArray): CielabResult`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

### ellipsometricAngles

`fun ellipsometricAngles(rP: Complex, rS: Complex): EllipsometricAnglesResult`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

### pseudoDielectric

`fun pseudoDielectric(rP: Complex, rS: Complex, ambient: Double, angle: Double = 0.0): Complex`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

### filmReflection

`fun filmReflection(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

### filmTransmission

`fun filmTransmission(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

### filmReflectance

`fun filmReflectance(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

### filmTransmittance

`fun filmTransmittance(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

### stackReflection

`fun stackReflection(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

### stackTransmission

`fun stackTransmission(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

### stackReflectance

`fun stackReflectance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

### stackTransmittance

`fun stackTransmittance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

### stackAbsorptance

`fun stackAbsorptance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

### normalIndex

`fun normalIndex(index: Complex, tangentialIndex: Double): Complex`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

### fresnelReflection

`fun fresnelReflection(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Complex`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

### fresnelTransmission

`fun fresnelTransmission(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Complex`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

### interfaceReflectance

`fun interfaceReflectance(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Double`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

### interfaceTransmittance

`fun interfaceTransmittance(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Double`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

### internalTransmittance

`fun internalTransmittance(layer: Layer, tangentialIndex: Double, wavelength: Double): Double`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

### cascadeReflectance

`fun cascadeReflectance(frontReflectance: Double, frontTransmittance: Double, frontReflectanceBack: Double, frontTransmittanceBack: Double, backReflectance: Double, internal: Double): Double`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### cascadeTransmittance

`fun cascadeTransmittance(frontTransmittance: Double, frontReflectanceBack: Double, backReflectance: Double, backTransmittance: Double, internal: Double): Double`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### slabReflectance

`fun slabReflectance(polarization: Int = S, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

### slabTransmittance

`fun slabTransmittance(polarization: Int = S, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double = 0.0): Double`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

### quarterWaveThickness

`fun quarterWaveThickness(index: Double, wavelength: Double, tangentialIndex: Double): Double`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

### braggReflectance

`fun braggReflectance(high: Double, low: Double, pairs: Long, ambient: Double, substrate: Double): Double`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

### braggBandwidth

`fun braggBandwidth(high: Double, low: Double): Double`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.


Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The C library has no export for this Rust function, so no Kotlin call exists. Use a Kotlin loop over the calls above.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### ellipsometricAngles

`double[] ellipsometricAngles(Complex rP, Complex rS)`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `rP`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `rS`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### chromaticity

`double[] chromaticity(double[] xyz)`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

**Method:** It divides X and Y by the sum X + Y + Z.

### cielab

`double[] cielab(double[] xyz, double[] white)`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

### stackReflection

`Complex stackReflection(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty array means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stackTransmission

`Complex stackTransmission(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty array means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stackReflectance

`double stackReflectance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty array means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the square of the size of the stack reflection coefficient.

### stackTransmittance

`double stackTransmittance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty array means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### stackAbsorptance

`double stackAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty array means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: one minus the reflectance minus the transmittance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

### tristimulus

`double[] tristimulus(double[] spectrum, double[] xWeights, double[] yWeights, double[] zWeights)`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `xWeights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `yWeights`: the same for Y.
- `zWeights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### idealArIndex

`double idealArIndex(double ambient, double substrate)`

**In plain words:** Tells you the best refractive index for a one-layer anti-reflection coating. You need it to pick a coating material.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double`: the ideal refractive index of a single film.

### quarterWaveArReflectance

`double quarterWaveArReflectance(double ambient, double film, double substrate)`

**In plain words:** Tells you how much light a one-layer quarter-wave coating still reflects at its design wavelength. You need it to check an anti-reflection coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: Refractive index of the film. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double` from 0 to 1: the reflectance at the design wavelength.

### vCoatThicknesses

`double[] vCoatThicknesses(double ambient, double outer, double inner, double substrate, double wavelength)`

**In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that reflects nothing at one wavelength. You need it to design that coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `outer`: Refractive index of the outer layer. Unit: none. Finite and above 0.
- `inner`: Refractive index of the inner layer. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** An array of two `double`: the thickness of the outer layer and of the inner layer, in the length unit of `wavelength`.

### rhoFromAngles

`Complex rhoFromAngles(double psi, double delta)`

**In plain words:** Tells you the complex ratio of the P and S reflection from the angles psi and delta. You need it to go from a measurement back to the reflection values.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** `Complex`: the ratio rho of the P and S reflection coefficients.

### ellipsometricNsc

`double[] ellipsometricNsc(double psi, double delta)`

**In plain words:** Tells you three numbers (N, S and C) that you can compute from psi and delta. You need them to look at an ellipsometer measurement in a form that has no phase jump.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** An array of three `double`: the values N, S and C.

### pseudoDielectricFromAngles

`Complex pseudoDielectricFromAngles(double psi, double delta, double ambient, double angle)`

**In plain words:** Tells you the pseudo dielectric function straight from the angles psi and delta. You need it for a quick check of a measurement.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the pseudo dielectric function.

### incoherentStackReflectance

`double incoherentStackReflectance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle)`

**In plain words:** Tells you what share of the light a stack of thick layers reflects, when you add power and not waves. You need it for glass plates and wafers in broad-band light.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that is reflected.

### incoherentStackTransmittance

`double incoherentStackTransmittance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle)`

**In plain words:** Tells you what share of the light goes through a stack of thick layers, when you add power and not waves. You need it for glass plates and wafers in broad-band light.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that goes through.

### incoherentStackAbsorptance

`double incoherentStackAbsorptance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle)`

**In plain words:** Tells you what share of the light a stack of thick layers absorbs. You need it to find how much light a plate takes in.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that the stack absorbs.

### stackLayerAbsorptance

`double stackLayerAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer)`

**In plain words:** Tells you what share of the light one chosen layer of a stack absorbs. You need it to see where the energy goes in a stack.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `layer`: Position of the layer in `layers`, counted from 0. Unit: none. Less than the number of layers.

**Result:** `double` from 0 to 1: the share of power that the chosen layer absorbs.

### stackFluxAt

`double stackFluxAt(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth)`

**In plain words:** Tells you how much light power flows at one depth inside one layer of a stack. You need it to draw where the light is absorbed inside a layer.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `layer`: Position of the layer in `layers`, counted from 0. Unit: none. Less than the number of layers.
- `depth`: Depth inside the layer, from its ambient side. Unit: length unit you choose. Finite, 0 or more, at most the layer thickness.

**Result:** `double`: the power flux at that depth, as a share of the incident power.

### stackAbsorptionDensity

`double stackAbsorptionDensity(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth)`

**In plain words:** Tells you how much light power flows at one depth inside one layer of a stack. It is another name for `stack_flux_at`.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `layer`: Position of the layer in `layers`, counted from 0. Unit: none. Less than the number of layers.
- `depth`: Depth inside the layer, from its ambient side. Unit: length unit you choose. Finite, 0 or more, at most the layer thickness.

**Result:** The absorbed share of incident power per unit depth, in inverse length units.

### stackLayerAbsorptances

`double[] stackLayerAbsorptances(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you what share of the light each layer of a stack absorbs. You need it to see the energy balance of the whole stack.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** A `double[]`: one absorptance for each layer, in the order of `layers`.

### stackEllipsometricAngles

`double[] stackEllipsometricAngles(double ambient, Layer[] layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you the ellipsometer angles psi and delta of a whole stack of layers. You need it to compare a stack model with a measurement.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** An array `(psi, delta)` of two `double`, in radians.

### tirPhaseShifts

`double[] tirPhaseShifts(double incident, double transmitted, double angle)`

**In plain words:** Tells you how much the phase of the light jumps when it is totally reflected inside a dense material. You need it to design prisms and polarization optics.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** A `PhaseShifts` with the phase shift of S light and of P light, in radians.

### tirPhaseDifference

`double tirPhaseDifference(double incident, double transmitted, double angle)`

**In plain words:** Tells you the difference between the phase jumps of the two polarizations in total internal reflection. You need it to design a Fresnel rhomb.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double`, radians: the P phase shift minus the S phase shift.

### penetrationDepth

`double penetrationDepth(double incident, double transmitted, double angle, double wavelength)`

**In plain words:** Tells you how deep the light reaches into the second material when it is totally reflected. You need it for sensors that use the light that leaks out of a prism.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of `wavelength`: the depth where the wave field falls to 1/e.

### xyzFromCielab

`double[] xyzFromCielab(double[] lab, double[] white)`

**In plain words:** Tells you the X, Y and Z colour values that belong to a CIELAB colour. You need it to go back from CIELAB to XYZ.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.
- `white`: The white point `[Xn, Yn, Zn]` that you supply. Unit: none. Three finite numbers above 0.

**Result:** `double[]`: the colour values.

### cielch

`double[] cielch(double[] lab)`

**In plain words:** Tells you a CIELAB colour as lightness, colour strength (chroma) and hue angle. You need it to talk about a colour in the way that people see it.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `LCh`: lightness, chroma and hue.

### deltaE76

`double deltaE76(double[] lab1, double[] lab2)`

**In plain words:** Tells you how far apart two colours are, with the simple 1976 formula. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### deltaE2000

`double deltaE2000(double[] lab1, double[] lab2)`

**In plain words:** Tells you how far apart two colours are, with the CIEDE2000 formula that follows the eye more closely. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### roughReflection

`Complex roughReflection(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

**In plain words:** Tells you the size and phase of the light that a rough boundary reflects. You need it when a surface is not perfectly smooth.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.

### debyeWallerReflection

`Complex debyeWallerReflection(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

**In plain words:** Tells you the size and phase of the light that a rough boundary reflects, with the simpler roughness model. You need it for a quick estimate.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.

### roughTransmission

`Complex roughTransmission(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

**In plain words:** Tells you the size and phase of the light that goes through a rough boundary. You need it when a surface is not perfectly smooth.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude transmission coefficient of the rough boundary.

### roughInterfaceReflectance

`double roughInterfaceReflectance(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

**In plain words:** Tells you what share of the light power a rough boundary reflects. You need it to see how roughness changes the reflection.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `double` from 0 to 1: the share of power that the rough boundary reflects.

### filmPhaseThickness

`Complex filmPhaseThickness(double ambient, Layer film, double wavelength, double angle)`

**In plain words:** Tells you how far the light wave turns while it crosses the film. You need it to know where the fringes of the film are.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: The film: a `Layer`. Unit: none; length unit. Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the phase change of the light across the film, in radians (the imaginary part comes from absorption).

### filmExtremumWavelength

`double filmExtremumWavelength(double ambient, double filmIndex, double thickness, double angle, double order)`

**In plain words:** Tells you at which wavelength a film has a peak or a dip of reflection. You need it to place a filter at the wavelength that you want.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `thickness`: Thickness of the film. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `order`: Order of the fringe (a whole or half number). Unit: none. Finite and above 0.

**Result:** `double`, in the length unit of `thickness`: the wavelength of the extremum of that order.

### filmThicknessFromFringes

`double filmThicknessFromFringes(double ambient, double filmIndex, double angle, double wavelength1, double wavelength2)`

**In plain words:** Tells you the thickness of a film from two neighbouring interference fringes in a measured spectrum. You need it to measure a film without touching it.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength1`: First wavelength. Unit: length unit you choose. Finite and above 0.
- `wavelength2`: Wavelength of the neighbouring fringe. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of the wavelengths: the film thickness.

### version

`String version()` returns the native library version. It takes no inputs.

### errorKind

`ThinfilmException.Kind errorKind(int code)` decodes a C error code into an enum.
Code 0 gives `OK`. An unknown kind gives `UNKNOWN_ERROR`.

### errorKindName

`String errorKindName(int code)` returns the C name of an encoded error code.
The input has no unit. The string is copied into Java memory.

Not in this language: batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch. These Rust batch helpers have no C export; use a Java loop over the scalar methods.

## Numbers with uncertainty

Plain calls do not change. Use this section only when your inputs have a standard deviation.
Each in-scope method has a second overload with the same name. It takes `Measured`,
`MeasuredComplex` and `MeasuredLayer` inputs and returns an `UncertainResult`
(an array of them when the plain call returns more than one number).

| Plain call | Call with uncertainty |
| --- | --- |
| `double angle = Thinfilm.brewsterAngle(1.0, 1.5);` | `UncertainResult angle = Thinfilm.brewsterAngle(new Measured(1.0, 0.01), new Measured(1.5, 0.02));` |

`angle.value()` has the bits of the plain call. `angle.stdDev()` is the standard deviation of the
result, `angle.gradient()` holds the derivative with respect to each input, and
`angle.warnings()` lists notes. `Measured.exact(x)` is a value with standard deviation 0.
Inputs are independent. A call near a corner or an input limit still gives the result, with a
`near_limit` warning that names the input; one `System.Logger` WARNING is also written.
An output that has no value at a jump is unavailable: `isAvailable()` is false, `reason()` says why,
and reading it throws `ThinfilmException` with kind `UNAVAILABLE`. A bad standard deviation throws
with kind `BAD_STD_DEV`. Other errors have the kind and the field of the plain call.
Plain calls with `double` or `float` arguments compile without a cast and give the same bits as before.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

### 0.1.2

Java 22 binding for every C function. Includes double and float overloads,
complex and layer records, detailed exceptions and concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
