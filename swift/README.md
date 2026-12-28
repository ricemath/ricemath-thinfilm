# ricemath-thinfilm for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. Find Brewster and critical angles,
calculate ellipsometry angles, coating thicknesses and colour values. This package calls the C
library of this project. Use Swift 6 on Linux. The package has no other dependency.

The parts for iPhone and Mac are not in this release.

## Install

Build the C library with Cargo. Then add the `swift/` folder as a path dependency. From the
source directory:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

In the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "../ricemath-thinfilm/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathThinfilm", package: "swift")]),
]
```

When you build your program, tell the linker where the C library is. Use the folder
`target/release` of the source directory:

```sh
swift build -Xlinker -L/path/to/ricemath-thinfilm/target/release \
            -Xlinker -rpath -Xlinker /path/to/ricemath-thinfilm/target/release
```

Run the tests of the package from the source directory with `bash swift/gate.sh`.

## Example

Run the example of the package from the source directory:

```sh
swift run --package-path swift RiceMathThinfilmExample \
    -Xlinker -Ltarget/release -Xlinker -rpath -Xlinker "$PWD/target/release"
```

The example program:

```swift
import Foundation
import RiceMathThinfilm

func short(_ x: Double) -> Double {
    (x * 1_000_000).rounded() / 1_000_000
}

let reflected = try interfaceReflectance(
    polarization: .s,
    incident: Complex(re: 1.0, im: 0.0),
    transmitted: Complex(re: 1.5, im: 0.0),
    tangentialIndex: 0.0)
print("Reflectance: \(short(reflected))")

let angle = try brewsterAngle(
    incident: Measured(value: 1.0, stdDev: 0.01),
    transmitted: Measured(value: 1.5, stdDev: 0.02))
print("Brewster angle: \(short(angle.value)) +- \(short(angle.stdDev)) rad")
print("Note: \(angle.note?.text ?? "none")")

do {
    _ = try brewsterAngle(incident: -1.0, transmitted: 1.5)
} catch let error as ThinfilmError {
    print("\(error.kind): \(error.field)")
}
```

Output:

```text
Reflectance: 0.04
Brewster angle: 0.982794 +- 0.007692 rad
Note: none
invalidInput: incident
```

## Inputs and errors

Write `import RiceMathThinfilm`. Each function is a top-level function. Each argument has a label.
Use `.s` or `.p` for the polarization. Use `Complex(re:im:)` for a complex index and
`Layer(index:thickness:)` for one layer. Indices have no unit. Passive media have a positive real
part and a nonnegative imaginary part. The ambient is lossless. All angles are radians from the
normal. Thickness, depth, roughness and wavelength share one length unit of your choice.

Each function has a `Double` form and a `Float` form. The `Float` form takes `ComplexF32`,
`LayerF32` and `[Float]`. Results are `Double`, `Float`, `Complex`, `ComplexF32` or arrays.
All result types are `Sendable`. Calls keep no state, so you can call them from many threads.
A stack has at most 64 layers, ambient side first. The three weight arrays and the spectrum
of `tristimulus` must have the same length. A colour vector has exactly three values.

A function that fails throws `ThinfilmError`. The example shows how to catch one.
`kind` is `.invalidInput`, `.noValue`, `.nullPointer`, `.panic`, `.unknownError`, `.badStdDev`,
`.badCorrelation` or `.unavailable`. `field` names the argument and `reason` says why.
`position` is the zero-based argument position, or `nil`. `code` is the code of the C library.
`set`, `expected`, `found`, `index`, `expectedValue` and `foundValue` hold the numbers of the
C detail. A function never returns a status code.

## Numbers with an uncertainty

A function that has a standard deviation form takes `Measured(value:stdDev:)` for each real input,
`MeasuredComplex` for a complex input and `MeasuredLayer` for a layer. Use `Measured.exact(x)` for a
value with standard deviation 0. The `Float` forms use `MeasuredF32`. Inputs are independent.

| Plain call | Call with uncertainty |
| --- | --- |
| `let a = try brewsterAngle(incident: 1.0, transmitted: 1.5)` | `let a = try brewsterAngle(incident: Measured(value: 1.0, stdDev: 0.01), transmitted: Measured(value: 1.5, stdDev: 0.02))` |

The result is `UncertainResult`, or `UncertainComplex` for a complex result, or an array of
`UncertainResult`. `value` is the same number as the plain call gives. `stdDev` is the standard
deviation of the result. `note` is `nil` or a `Note`. A note has a `kind` (`.nearLimit` or
`.unavailable`), the `inputPosition` that causes it and a `text`. A call near a corner or a limit
of an input still gives the result, with a `.nearLimit` note. An output that has no value at a jump
has the kind `.unavailable`, and its value and `stdDev` are not numbers (NaN). A bad standard
deviation throws `ThinfilmError` with the kind `.badStdDev`. This package has no gradient and no
correlation: use the Measured calls with independent inputs.

For a worked example, notes, unavailable outputs and correlated inputs, read the
[guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Each line of the table is one function. The `Double`, `Float` and `Measured` forms share the line.
Units: "no unit" means a plain number, "length unit" is the unit you use for wavelength and
thickness, and angles are radians. Ellipsometry returns `[psi, delta]`; phase shifts return
`[s, p]`. Layer indices start at 0. Every function of the C library that has no
standard deviation form has the `Double` and `Float` forms. The C library has no bulk or batch
call.

<!-- functions:begin (written by tools/gen_swift.py) -->

| Call | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `normalIndex(index:tangentialIndex:)` | index (no unit), tangentialIndex (no unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `fresnelReflection(polarization:incident:transmitted:tangentialIndex:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `fresnelTransmission(polarization:incident:transmitted:tangentialIndex:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `interfaceReflectance(polarization:incident:transmitted:tangentialIndex:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `interfaceTransmittance(polarization:incident:transmitted:tangentialIndex:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `brewsterAngle(incident:transmitted:)` | incident (no unit), transmitted (no unit) | Double (radians) | Double, Float, Measured, MeasuredF32 |
| `criticalAngle(incident:transmitted:)` | incident (no unit), transmitted (no unit) | Double (radians) | Double, Float, Measured, MeasuredF32 |
| `refractionAngle(incident:transmitted:angle:)` | incident (no unit), transmitted (no unit), angle (radians) | Double (radians) | Double, Float, Measured, MeasuredF32 |
| `filmReflection(polarization:ambient:film:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `filmTransmission(polarization:ambient:film:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `filmReflectance(polarization:ambient:film:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `filmTransmittance(polarization:ambient:film:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `internalTransmittance(layer:tangentialIndex:wavelength:)` | layer (no unit), tangentialIndex (no unit), wavelength (length unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `cascadeReflectance(frontReflectance:frontTransmittance:frontReflectanceBack:frontTransmittanceBack:backReflectance:internalValue:)` | frontReflectance (no unit), frontTransmittance (no unit), frontReflectanceBack (no unit), frontTransmittanceBack (no unit), backReflectance (no unit), internalValue (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `cascadeTransmittance(frontTransmittance:frontReflectanceBack:backReflectance:backTransmittance:internalValue:)` | frontTransmittance (no unit), frontReflectanceBack (no unit), backReflectance (no unit), backTransmittance (no unit), internalValue (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `slabReflectance(polarization:ambient:slab:exit:wavelength:angle:)` | polarization (S or P), ambient (no unit), slab (no unit), exit (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `slabTransmittance(polarization:ambient:slab:exit:wavelength:angle:)` | polarization (S or P), ambient (no unit), slab (no unit), exit (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `pseudoDielectric(rP:rS:ambient:angle:)` | rP (no unit), rS (no unit), ambient (no unit), angle (radians) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `quarterWaveThickness(index:wavelength:tangentialIndex:)` | index (no unit), wavelength (length unit), tangentialIndex (no unit) | Double (length unit) | Double, Float, Measured, MeasuredF32 |
| `braggReflectance(high:low:pairs:ambient:substrate:)` | high (no unit), low (no unit), pairs (no unit), ambient (no unit), substrate (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `braggBandwidth(high:low:)` | high (no unit), low (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `ellipsometricAngles(rP:rS:)` | rP (no unit), rS (no unit) | [Double] of 2 (radians) | Double, Float, Measured, MeasuredF32 |
| `chromaticity(xyz:)` | xyz (no unit) | [Double] of 2 (no unit) | Double, Float |
| `cielab(xyz:white:)` | xyz (no unit), white (no unit) | [Double] of 3 (no unit) | Double, Float |
| `stackReflection(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Complex (no unit) | Double, Float |
| `stackTransmission(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Complex (no unit) | Double, Float |
| `stackReflectance(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `stackTransmittance(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `stackAbsorptance(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `tristimulus(spectrum:xWeights:yWeights:zWeights:)` | spectrum (no unit), xWeights (no unit), yWeights (no unit), zWeights (no unit) | [Double] of 3 (no unit) | Double, Float |
| `idealArIndex(ambient:substrate:)` | ambient (no unit), substrate (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `quarterWaveArReflectance(ambient:film:substrate:)` | ambient (no unit), film (no unit), substrate (no unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `vCoatThicknesses(ambient:outer:inner:substrate:wavelength:)` | ambient (no unit), outer (no unit), inner (no unit), substrate (no unit), wavelength (length unit) | [Double] of 2 (length unit) | Double, Float, Measured, MeasuredF32 |
| `rhoFromAngles(psi:delta:)` | psi (radians), delta (radians) | Complex (radians) | Double, Float, Measured, MeasuredF32 |
| `ellipsometricNsc(psi:delta:)` | psi (radians), delta (radians) | [Double] of 3 (no unit) | Double, Float, Measured, MeasuredF32 |
| `pseudoDielectricFromAngles(psi:delta:ambient:angle:)` | psi (radians), delta (radians), ambient (no unit), angle (radians) | Complex (radians) | Double, Float, Measured, MeasuredF32 |
| `incoherentStackReflectance(polarization:ambient:layers:exit:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `incoherentStackTransmittance(polarization:ambient:layers:exit:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `incoherentStackAbsorptance(polarization:ambient:layers:exit:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `stackLayerAbsorptance(polarization:ambient:layers:substrate:wavelength:angle:layer:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit) | Double (no unit) | Double, Float |
| `stackFluxAt(polarization:ambient:layers:substrate:wavelength:angle:layer:depth:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit), depth (length unit) | Double (no unit) | Double, Float |
| `stackAbsorptionDensity(polarization:ambient:layers:substrate:wavelength:angle:layer:depth:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit), depth (length unit) | Double (no unit) | Double, Float |
| `stackLayerAbsorptances(polarization:ambient:layers:substrate:wavelength:angle:)` | polarization (S or P), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (no unit) | Double, Float |
| `stackEllipsometricAngles(ambient:layers:substrate:wavelength:angle:)` | ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | Double (radians) | Double, Float |
| `tirPhaseShifts(incident:transmitted:angle:)` | incident (no unit), transmitted (no unit), angle (radians) | [Double] of 2 (radians) | Double, Float, Measured, MeasuredF32 |
| `tirPhaseDifference(incident:transmitted:angle:)` | incident (no unit), transmitted (no unit), angle (radians) | Double (radians) | Double, Float, Measured, MeasuredF32 |
| `penetrationDepth(incident:transmitted:angle:wavelength:)` | incident (no unit), transmitted (no unit), angle (radians), wavelength (length unit) | Double (length unit) | Double, Float, Measured, MeasuredF32 |
| `xyzFromCielab(lab:white:)` | lab (no unit), white (no unit) | [Double] of 3 (no unit) | Double, Float |
| `cielch(lab:)` | lab (no unit) | [Double] of 3 (no unit) | Double, Float |
| `deltaE76(lab1:lab2:)` | lab1 (no unit), lab2 (no unit) | Double (radians) | Double, Float |
| `deltaE2000(lab1:lab2:)` | lab1 (no unit), lab2 (no unit) | Double (radians) | Double, Float |
| `roughReflection(polarization:incident:transmitted:tangentialIndex:wavelength:roughness:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `debyeWallerReflection(polarization:incident:transmitted:tangentialIndex:wavelength:roughness:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `roughTransmission(polarization:incident:transmitted:tangentialIndex:wavelength:roughness:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | Complex (no unit) | Double, Float, Measured, MeasuredF32 |
| `roughInterfaceReflectance(polarization:incident:transmitted:tangentialIndex:wavelength:roughness:)` | polarization (S or P), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | Double (no unit) | Double, Float, Measured, MeasuredF32 |
| `filmPhaseThickness(ambient:film:wavelength:angle:)` | ambient (no unit), film (no unit), wavelength (length unit), angle (radians) | Complex (radians) | Double, Float, Measured, MeasuredF32 |
| `filmExtremumWavelength(ambient:filmIndex:thickness:angle:order:)` | ambient (no unit), filmIndex (no unit), thickness (length unit), angle (radians), order (no unit) | Double (length unit) | Double, Float, Measured, MeasuredF32 |
| `filmThicknessFromFringes(ambient:filmIndex:angle:wavelength1:wavelength2:)` | ambient (no unit), filmIndex (no unit), angle (radians), wavelength1 (length unit), wavelength2 (length unit) | Double (length unit) | Double, Float, Measured, MeasuredF32 |

### normalIndex

`normalIndex(index:tangentialIndex:)`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

### fresnelReflection

`fresnelReflection(polarization:incident:transmitted:tangentialIndex:)`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

### fresnelTransmission

`fresnelTransmission(polarization:incident:transmitted:tangentialIndex:)`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

### interfaceReflectance

`interfaceReflectance(polarization:incident:transmitted:tangentialIndex:)`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

### interfaceTransmittance

`interfaceTransmittance(polarization:incident:transmitted:tangentialIndex:)`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

### brewsterAngle

`brewsterAngle(incident:transmitted:)`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

### criticalAngle

`criticalAngle(incident:transmitted:)`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

### refractionAngle

`refractionAngle(incident:transmitted:angle:)`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

### filmReflection

`filmReflection(polarization:ambient:film:substrate:wavelength:angle:)`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

### filmTransmission

`filmTransmission(polarization:ambient:film:substrate:wavelength:angle:)`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

### filmReflectance

`filmReflectance(polarization:ambient:film:substrate:wavelength:angle:)`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

### filmTransmittance

`filmTransmittance(polarization:ambient:film:substrate:wavelength:angle:)`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

### internalTransmittance

`internalTransmittance(layer:tangentialIndex:wavelength:)`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

### cascadeReflectance

`cascadeReflectance(frontReflectance:frontTransmittance:frontReflectanceBack:frontTransmittanceBack:backReflectance:internalValue:)`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### cascadeTransmittance

`cascadeTransmittance(frontTransmittance:frontReflectanceBack:backReflectance:backTransmittance:internalValue:)`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### slabReflectance

`slabReflectance(polarization:ambient:slab:exit:wavelength:angle:)`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

### slabTransmittance

`slabTransmittance(polarization:ambient:slab:exit:wavelength:angle:)`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

### pseudoDielectric

`pseudoDielectric(rP:rS:ambient:angle:)`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

### quarterWaveThickness

`quarterWaveThickness(index:wavelength:tangentialIndex:)`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

### braggReflectance

`braggReflectance(high:low:pairs:ambient:substrate:)`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

### braggBandwidth

`braggBandwidth(high:low:)`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

### ellipsometricAngles

`ellipsometricAngles(rP:rS:)`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

### chromaticity

`chromaticity(xyz:)`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

### cielab

`cielab(xyz:white:)`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

### stackReflection

`stackReflection(polarization:ambient:layers:substrate:wavelength:angle:)`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

### stackTransmission

`stackTransmission(polarization:ambient:layers:substrate:wavelength:angle:)`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

### stackReflectance

`stackReflectance(polarization:ambient:layers:substrate:wavelength:angle:)`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

### stackTransmittance

`stackTransmittance(polarization:ambient:layers:substrate:wavelength:angle:)`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

### stackAbsorptance

`stackAbsorptance(polarization:ambient:layers:substrate:wavelength:angle:)`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

### tristimulus

`tristimulus(spectrum:xWeights:yWeights:zWeights:)`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

<!-- functions:end -->

Not in this language: batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch. These Rust batch helpers have no C export; use a Swift loop over the scalar functions.

## Release notes

### 0.1.2

Swift 6 package for Linux over the C library. It has `Double` and `Float` forms, `Complex` and
`Layer` structs, a `ThinfilmError` with the kind, the argument and the reason, and calls with a
standard deviation. The parts for iPhone and Mac are not in this release.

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
