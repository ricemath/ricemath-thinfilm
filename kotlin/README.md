# ricemath-thinfilm for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour from your own
spectral weights. The package is a thin Kotlin layer over the Java package of this
library. It has named and default arguments, and results with field names. It does
no calculation of its own. Use it on a desktop or server JVM with Java 22 or later.
It does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`. You need Java 22
or later, the Kotlin compiler and a built native library. Run the commands in the
root folder of the source:

```sh
cargo build --release -p ricemath-thinfilm-capi
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/thinfilm/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java kotlin/src/main/kotlin -d target/kotlin/main
```

The native library is `target/release/libricemath_thinfilm_capi.so` on Linux. Its name
is different on other systems. The package is not on a package index: use the build
above. The Kotlin code is in `kotlin/src/main/kotlin/com/ricemath/thinfilm/kotlin/`.

## Run an example

Save the example below as `Example.kt`. Compile and run it on Linux. Replace
`KOTLIN_HOME` with the folder of your Kotlin compiler:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/main Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" \
  -cp target/kotlin/java:target/kotlin/main:target/kotlin/example:KOTLIN_HOME/lib/kotlin-stdlib.jar ExampleKt
```

On Windows, use `;` between class-path entries. Change the native file name to match
your operating system. The Java loader looks for the native file in the system property
`ricemath.thinfilm.lib`, then in the environment variable `RICEMATH_THINFILM_LIB`.

## Example

```kotlin
import com.ricemath.thinfilm.kotlin.*
import java.util.Locale

fun main() {
    val reflected = interfaceReflectance(
        incident = Complex(1.0, 0.0), transmitted = Complex(1.5, 0.0), tangentialIndex = 0.0,
    )
    println("Reflectance: " + "%.6f".format(Locale.ROOT, reflected))
    try {
        brewsterAngle(-1.0, 1.5)
    } catch (error: ThinfilmException) {
        println("${error.kind()}: ${error.field()}")
    }
    val angle = brewsterAngle(Measured(1.0, 0.001), Measured(1.5, 0.001))
    println("Brewster angle: " + "%.6f +/- %.6f".format(Locale.ROOT, angle.value(), angle.stdDev()))
    println("Notes: " + angle.warnings().size)
}
```

Output:

```text
Reflectance: 0.040000
INVALID_INPUT: incident
Brewster angle: 0.982794 +/- 0.000555
Notes: 0
```

## Inputs and errors

Import `com.ricemath.thinfilm.kotlin.*`. The functions are top-level functions. Angles are
radians from the normal. Thickness, depth, roughness and wavelength share one length
unit of your choice. Indices have no unit. The argument `polarization` is `S` or `P`
and has the default `S`. The argument `angle` has the default 0 (normal incidence) where
a call makes sense with it. Name an argument when you want to be clear:
`filmReflectance(polarization = P, ambient = 1.0, ...)`.

Each calculation has a `Double` form and a `Float` form. The `Float` form takes `ComplexF32`,
`LayerF32` and `FloatArray`. A result with named fields is a data class, for example
`EllipsometricAnglesResult(psi, delta)`. Other results are numbers, `Complex` or arrays.

A failed call throws `ThinfilmException`. Read `kind()` (for example `INVALID_INPUT`),
`field()` (the argument that failed) and `reason()` (the cause). The example above shows
how to catch one. A call never returns a status code.

## Results with a standard deviation

Give a `Measured(value, stdDev)` for each input to get a result with a standard deviation.
`MeasuredComplex` and `MeasuredLayer` do the same for a complex index and a layer. A
standard deviation is finite and not negative. The result is an `UncertainResult`: read
`value()`, `stdDev()` and `gradient()` (the derivative of the result by each input). Read
`warnings()` for the notes: a note names an input whose range of two standard deviations
leaves its limits or reaches a seam of the function. `isAvailable()` is false when the
output has no value, and `reason()` of the result says why; a read of `value()` then throws.
A call that gives two or more outputs, like `normalIndex`, returns an array with one
result for each output. A name that ends in `Propagate` takes arrays of values, deviations
and an optional correlation matrix (`null` means independent inputs).

## Functions

Each function has a `Double` form and a `Float` form. A function with the form `Measured`
takes `Measured` values and gives an `UncertainResult`. A function with the form `Propagate`
takes arrays and gives one `UncertainResult` for each output. Units: angles in radians,
lengths in one unit that you choose, indices and ratios without unit.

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
| `version` | none | version string | none |
| `errorKind` | code | error kind | none |
| `errorKindName` | code | C error kind name | none |
| `idealArIndex` | ambient, substrate | calculated value | Double, Float, Measured, Propagate |
| `quarterWaveArReflectance` | ambient, film, substrate | calculated value | Double, Float, Measured, Propagate |
| `vCoatThicknesses` | ambient, outer, inner, substrate, wavelength | calculated components in documented order | Double, Float, Measured, Propagate |
| `rhoFromAngles` | psi, delta | calculated complex value | Double, Float, Measured, Propagate |
| `ellipsometricNsc` | psi, delta | calculated components in documented order | Double, Float, Measured, Propagate |
| `pseudoDielectricFromAngles` | psi, delta, ambient, angle | calculated complex value | Double, Float, Measured, Propagate |
| `incoherentStackReflectance` | polarization, ambient, layers, exit, wavelength, angle | calculated value | Double, Float |
| `incoherentStackTransmittance` | polarization, ambient, layers, exit, wavelength, angle | calculated value | Double, Float |
| `incoherentStackAbsorptance` | polarization, ambient, layers, exit, wavelength, angle | calculated value | Double, Float |
| `stackLayerAbsorptance` | polarization, ambient, layers, substrate, wavelength, angle, layer | calculated value | Double, Float |
| `stackFluxAt` | polarization, ambient, layers, substrate, wavelength, angle, layer, depth | calculated value | Double, Float |
| `stackAbsorptionDensity` | polarization, ambient, layers, substrate, wavelength, angle, layer, depth | calculated value | Double, Float |
| `stackLayerAbsorptances` | polarization, ambient, layers, substrate, wavelength, angle | calculated components in documented order | Double, Float |
| `stackEllipsometricAngles` | ambient, layers, substrate, wavelength, angle | calculated components in documented order | Double, Float |
| `tirPhaseShifts` | incident, transmitted, angle | calculated components in documented order | Double, Float, Measured, Propagate |
| `tirPhaseDifference` | incident, transmitted, angle | calculated value | Double, Float, Measured, Propagate |
| `penetrationDepth` | incident, transmitted, angle, wavelength | calculated value | Double, Float, Measured, Propagate |
| `xyzFromCielab` | lab, white | calculated components in documented order | Double, Float |
| `cielch` | lab | calculated components in documented order | Double, Float |
| `deltaE76` | lab1, lab2 | calculated value | Double, Float |
| `deltaE2000` | lab1, lab2 | calculated value | Double, Float |
| `roughReflection` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | calculated complex value | Double, Float, Measured, Propagate |
| `debyeWallerReflection` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | calculated complex value | Double, Float, Measured, Propagate |
| `roughTransmission` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | calculated complex value | Double, Float, Measured, Propagate |
| `roughInterfaceReflectance` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | calculated value | Double, Float, Measured, Propagate |
| `filmPhaseThickness` | ambient, film, wavelength, angle | calculated complex value | Double, Float, Measured, Propagate |
| `filmExtremumWavelength` | ambient, filmIndex, thickness, angle, order | calculated value | Double, Float, Measured, Propagate |
| `filmThicknessFromFringes` | ambient, filmIndex, angle, wavelength1, wavelength2 | calculated value | Double, Float, Measured, Propagate |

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


Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The C library has no export for these Rust functions, so no Kotlin call exists. Use a Kotlin loop over the calls above.

<!-- functions:end -->

## Release notes

### 0.1.2

Kotlin layer over the Java package, with named and default arguments, results with field
names, and a call for every Java method. The C functions that the Java package lacks are
in `kotlin/not-in-this-package.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
