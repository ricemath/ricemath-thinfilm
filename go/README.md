# thinfilm, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

## Install

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-thinfilm-rust/go`; the package name is `thinfilm`. Go is not released as of 2026-12-13. `go get` does not work yet. Use a local checkout. In your application's `go.mod`, require the module and replace it with the clone's `go/` directory (change the path):

```go.mod
require github.com/ricemath/ricemath-thinfilm-rust/go v0.0.0

replace github.com/ricemath/ricemath-thinfilm-rust/go => /path/to/ricemath-thinfilm-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-thinfilm-rust/go"
```


The pure Go package needs no Rust toolchain or C compiler. It uses the Go standard library only.
It builds for Linux/arm64, macOS/arm64, Windows/amd64, JavaScript/WebAssembly and Linux/s390x.
These are compile checks; they are not runtime tests on each platform.

In an existing application, set the local module path with these commands.
Replace `/path/to/ricemath-thinfilm-rust/go` with your checkout path.

```sh
go mod edit -require=github.com/ricemath/ricemath-thinfilm-rust/go@v0.0.0
go mod edit -replace=github.com/ricemath/ricemath-thinfilm-rust/go=/path/to/ricemath-thinfilm-rust/go
go build ./...
```

## Quick start

This complete program finds the Brewster angle for air and glass.

```go
package main

import (
	"fmt"

	thinfilm "github.com/ricemath/ricemath-thinfilm-rust/go"
)

func main() {
	angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Brewster angle: %.10g rad\n", angle)
}
```

```text
Brewster angle: 0.9827937232 rad
```

This complete program shows how to inspect an error.

```go
package main

import (
	"errors"
	"fmt"

	thinfilm "github.com/ricemath/ricemath-thinfilm-rust/go"
)

func main() {
	_, err := thinfilm.NormalIndex(thinfilm.ComplexReal(0.0), 0.5)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, thinfilm.ErrInvalidInput))
	var detail *thinfilm.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
}
```

```text
Invalid input: true
Argument: index; reason: must be greater than 0
Error: invalid input index: must be greater than 0
```

## Functions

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

The examples below are function bodies. Use them in `main` with the `fmt` and `thinfilm` imports shown above.
All lengths in these examples are in nanometres. The colour weights are illustrative caller inputs.
Every generic call supports `float32` and `float64`. Use `[float32]` after the function name and use `float32` input fields, slices and arrays for single precision.

- [BrewsterAngle](#brewsterangle)
- [CriticalAngle](#criticalangle)
- [RefractionAngle](#refractionangle)
- [TirPhaseShifts](#tirphaseshifts)
- [TirPhaseDifference](#tirphasedifference)
- [PenetrationDepth](#penetrationdepth)
- [Tristimulus](#tristimulus)
- [Chromaticity](#chromaticity)
- [Cielab](#cielab)
- [XyzFromCielab](#xyzfromcielab)
- [Cielch](#cielch)
- [DeltaE76](#deltae76)
- [DeltaE2000](#deltae2000)
- [EllipsometricAngles](#ellipsometricangles)
- [PseudoDielectric](#pseudodielectric)
- [StackEllipsometricAngles](#stackellipsometricangles)
- [RhoFromAngles](#rhofromangles)
- [EllipsometricNsc](#ellipsometricnsc)
- [PseudoDielectricFromAngles](#pseudodielectricfromangles)
- [FilmReflection](#filmreflection)
- [FilmTransmission](#filmtransmission)
- [FilmReflectance](#filmreflectance)
- [FilmTransmittance](#filmtransmittance)
- [FilmPhaseThickness](#filmphasethickness)
- [FilmExtremumWavelength](#filmextremumwavelength)
- [FilmThicknessFromFringes](#filmthicknessfromfringes)
- [InternalTransmittance](#internaltransmittance)
- [CascadeReflectance](#cascadereflectance)
- [CascadeTransmittance](#cascadetransmittance)
- [SlabReflectance](#slabreflectance)
- [SlabTransmittance](#slabtransmittance)
- [IncoherentStackReflectance](#incoherentstackreflectance)
- [IncoherentStackTransmittance](#incoherentstacktransmittance)
- [IncoherentStackAbsorptance](#incoherentstackabsorptance)
- [NormalIndex](#normalindex)
- [FresnelReflection](#fresnelreflection)
- [FresnelTransmission](#fresneltransmission)
- [InterfaceReflectance](#interfacereflectance)
- [InterfaceTransmittance](#interfacetransmittance)
- [RoughReflection](#roughreflection)
- [DebyeWallerReflection](#debyewallerreflection)
- [RoughTransmission](#roughtransmission)
- [RoughInterfaceReflectance](#roughinterfacereflectance)
- [QuarterWaveThickness](#quarterwavethickness)
- [BraggReflectance](#braggreflectance)
- [IdealArIndex](#idealarindex)
- [QuarterWaveArReflectance](#quarterwavearreflectance)
- [VCoatThicknesses](#vcoatthicknesses)
- [BraggBandwidth](#braggbandwidth)
- [StackReflection](#stackreflection)
- [StackTransmission](#stacktransmission)
- [StackReflectance](#stackreflectance)
- [StackTransmittance](#stacktransmittance)
- [StackAbsorptance](#stackabsorptance)
- [StackLayerAbsorptance](#stacklayerabsorptance)
- [StackLayerAbsorptances](#stacklayerabsorptances)
- [StackFluxAt](#stackfluxat)
- [StackAbsorptionDensity](#stackabsorptiondensity)

### BrewsterAngle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Call:** `func BrewsterAngle[T Float](incident, transmitted T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | real refractive index of the first medium. No unit. | A finite number above 0. |
| `transmitted` | `T` | none | real refractive index of the second medium. No unit. | A finite number above 0. |

**Result:** `T` plus `error`. The angle in radians, above 0 and below pi/2.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.BrewsterAngle(1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9827937232
```

**Method:** It takes the arctangent of the ratio of the two indices.

### CriticalAngle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Call:** `func CriticalAngle[T Float](incident, transmitted T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | real refractive index of the first medium. No unit. | A finite number above 0. |
| `transmitted` | `T` | none | real refractive index of the second medium. No unit. | Finite and > 0. See Errors when transmitted >= incident. |

**Result:** `T` plus `error`. The angle in radians, above 0 and below pi/2.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means transmitted >= incident. Use a lower transmitted index if you need total internal reflection. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.CriticalAngle(1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.7297276562
```

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### RefractionAngle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Call:** `func RefractionAngle[T Float](incident, transmitted, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | real refractive index of the first medium. No unit. | A finite number above 0. |
| `transmitted` | `T` | none | real refractive index of the second medium. No unit. | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. The angle of the bent ray in radians, from the normal.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means total internal reflection. Reduce the angle or change the indices to get a transmitted ray. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.RefractionAngle(1.0, 1.5, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.1983107505
```

**Method:** It uses Snell's law, which links the two angles and the two indices.

### TirPhaseShifts

**In plain words:** Tells you the phase change of S and P light during total internal reflection. You need it to design prisms that change polarization.

**Call:** `func TirPhaseShifts[T Float](incident, transmitted, angle T) ([2]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | Incident refractive index. | Finite and > 0. |
| `transmitted` | `T` | none | Transmitted refractive index. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `[2]T` plus `error`. [s, p] reflection phases in radians.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means transmitted >= incident or the angle is not above the critical angle. Use incident > transmitted and an angle strictly above the critical angle. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.TirPhaseShifts(1.5, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[-1.519838582 -2.266658956]
```

**Method:** It uses the total-internal-reflection Fresnel phase formulas.

### TirPhaseDifference

**In plain words:** Tells you the difference between the P and S reflection phases. You need it to set the phase delay of a prism.

**Call:** `func TirPhaseDifference[T Float](incident, transmitted, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | Incident refractive index. | Finite and > 0. |
| `transmitted` | `T` | none | Transmitted refractive index. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `T` plus `error`. P phase minus S phase in radians.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means transmitted >= incident or the angle is not above the critical angle. Use incident > transmitted and an angle strictly above the critical angle. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.TirPhaseDifference(1.5, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
-0.7468203743
```

**Method:** It subtracts the S Fresnel phase from the P Fresnel phase.

### PenetrationDepth

**In plain words:** Tells you how far the light field reaches past a surface during total internal reflection. You need it to set the sensing depth of a surface sensor.

**Call:** `func PenetrationDepth[T Float](incident, transmitted, angle, wavelength T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `incident` | `T` | none | Incident refractive index. | Finite and > 0. |
| `transmitted` | `T` | none | Transmitted refractive index. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |

**Result:** `T` plus `error`. Field decay depth, in the wavelength length unit; the field falls to 1/e at this depth.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means transmitted >= incident or the angle is not above the critical angle. Use incident > transmitted and an angle strictly above the critical angle. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.PenetrationDepth(1.5, 1.0, 1.0, 550.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
113.656687
```

**Method:** It divides the wavelength by 2*pi times the imaginary normal index.

### Tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Call:** `func Tristimulus[T Float](spectrum, xWeights, yWeights, zWeights []T) ([3]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spectrum` | `[]T` | none | reflectance or transmittance at each sample wavelength. No unit. | A list that is not empty, with finite numbers. |
| `xWeights` | `[]T` | none | weights for X at the same wavelengths (colour-matching function times light source times step). | A list of the same length, with finite numbers. |
| `yWeights` | `[]T` | none | yWeights input. | the same for Y. |
| `zWeights` | `[]T` | none | zWeights input. | the same for Z. |

**Result:** `[3]T` plus `error`. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the sum of yWeights is zero. Supply weights with a nonzero sum. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.Tristimulus([]float64{0.2, 0.4, 0.3}, []float64{0.2, 0.5, 0.3}, []float64{0.1, 0.7, 0.2}, []float64{0.6, 0.3, 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[33 36 27]
```

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### Chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Call:** `func Chromaticity[T Float](xyz [3]T) ([2]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | `[3]T` | relative XYZ | the three colour values `[X, Y, Z]`. | Finite numbers. |

**Result:** `[2]T` plus `error`. Two numbers `[x, y]`.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means X + Y + Z is zero. Supply colour values with a nonzero sum. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.Chromaticity([3]float64{20, 25, 30})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[0.2666666667 0.3333333333]
```

**Method:** It divides X and Y by the sum X + Y + Z.

### Cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Call:** `func Cielab[T Float](xyz, white [3]T) ([3]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xyz` | `[3]T` | relative XYZ | the colour values `[X, Y, Z]` of the sample. | Finite numbers, 0 or more. |
| `white` | `[3]T` | relative XYZ | the colour values of the white light. | Finite numbers above 0. |

**Result:** `[3]T` plus `error`. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.Cielab([3]float64{20, 25, 30}, [3]float64{95.047, 100, 108.883})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[57.07542089 -17.58512387 -4.149768514]
```

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

### XyzFromCielab

**In plain words:** Tells you the XYZ colour values from a CIELAB colour. You need it to convert a measured colour back to the white-light scale.

**Call:** `func XyzFromCielab[T Float](lab, white [3]T) ([3]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |
| `white` | `[3]T` | relative XYZ | White-light [X, Y, Z], on the same scale as sample XYZ. | All entries finite and > 0. |

**Result:** `[3]T` plus `error`. [X, Y, Z], in the scale of white.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.XyzFromCielab([3]float64{50, 20, -10}, [3]float64{95.047, 100, 108.883})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[21.46428952 18.41865185 25.82019057]
```

**Method:** It inverts the piecewise CIE cube-root formula.

### Cielch

**In plain words:** Tells you a colour as lightness, colour strength and hue. You need it to describe a colour with a colour angle.

**Call:** `func Cielch[T Float](lab [3]T) ([3]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |

**Result:** `[3]T` plus `error`. [L*, C*, h]: lightness and chroma have no unit; hue is in [0, 2*pi) radians.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.Cielch([3]float64{50, 20, -10})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[50 22.36067977 5.819537698]
```

**Method:** It uses hypot(a, b) and atan2(b, a) to convert CIELAB to cylindrical coordinates.

### DeltaE76

**In plain words:** Tells you the distance between two CIELAB colours. You need it to compare the colour of two coatings.

**Call:** `func DeltaE76[T Float](lab1, lab2 [3]T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab1` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |
| `lab2` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |

**Result:** `T` plus `error`. Colour difference with no unit; 0 means the same colour.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.DeltaE76([3]float64{50, 20, -10}, [3]float64{52, 18, -8})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
3.464101615
```

**Method:** It uses the Euclidean distance in CIELAB coordinates.

### DeltaE2000

**In plain words:** Tells you a weighted difference between two colours that better follows human vision. You need it to check small colour differences.

**Call:** `func DeltaE2000[T Float](lab1, lab2 [3]T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lab1` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |
| `lab2` | `[3]T` | none | CIELAB [L*, a*, b*]: lightness, green-red and blue-yellow coordinates. | All entries finite. |

**Result:** `T` plus `error`. CIEDE2000 colour difference with no unit; all three weighting factors are 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.DeltaE2000([3]float64{50, 20, -10}, [3]float64{52, 18, -8})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
2.531974922
```

**Method:** It uses the CIEDE2000 formula with lightness, chroma and hue corrections.

### EllipsometricAngles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Call:** `func EllipsometricAngles[T Float](rp, rs Complex[T]) ([2]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rp` | `Complex[T]` | none | complex reflection coefficient for P light. | Finite Re and Im. See Errors for zero coefficients. |
| `rs` | `Complex[T]` | none | complex reflection coefficient for S light. | Finite Re and Im. See Errors for zero coefficients. |

**Result:** `[2]T` plus `error`. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means rp or rs is zero. Use nonzero reflection coefficients. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.EllipsometricAngles(thinfilm.NewComplex(0.2, 0.1), thinfilm.NewComplex(-0.3, 0.05))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[0.6339711192 -2.512796367]
```

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### PseudoDielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Call:** `func PseudoDielectric[T Float](rp, rs Complex[T], ambient, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rp` | `Complex[T]` | none | complex reflection coefficient for P light. | Finite parts. |
| `rs` | `Complex[T]` | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `angle` | `T` | radians | angle of incidence in radians. | Above 0 and less than pi/2. |

**Result:** `Complex[T]` plus `error`. A complex number: the pseudo dielectric function. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means rs is zero or rp/rs is -1. Use a nonzero S reflection and a ratio other than -1. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.PseudoDielectric(thinfilm.NewComplex(0.2, 0.1), thinfilm.NewComplex(-0.3, 0.05), 1.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
0.05098786567 +0.05379949338i
```

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### StackEllipsometricAngles

**In plain words:** Tells you the ellipsometer angles of a stack of films. You need it to compare a coating design with a measurement.

**Call:** `func StackEllipsometricAngles[T Float](ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) ([2]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `substrate` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `[2]T` plus `error`. [psi, delta] in radians; psi is in [0, pi/2] and delta is in [-pi, pi].

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means P or S reflection is zero. Change the stack or the angle to get two nonzero reflections. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackEllipsometricAngles(1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[0.7184413641 -3.140234586]
```

**Method:** It computes P and S stack reflection by Airy recursion, then takes their size ratio and phase difference.

### RhoFromAngles

**In plain words:** Tells you the complex P-to-S reflection ratio from the ellipsometer angles. You need it to use measured angles in a reflection calculation.

**Call:** `func RhoFromAngles[T Float](psi, delta T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | radians | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| `delta` | `T` | radians | Ellipsometer phase difference. | Finite. |

**Result:** `Complex[T]` plus `error`. Complex P-to-S reflection ratio, with no unit. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.RhoFromAngles(0.6, 1.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
0.2479022776 +0.6376422455i
```

**Method:** It uses rho = tan(psi)*exp(i*delta).

### EllipsometricNsc

**In plain words:** Tells you three polarization values from the ellipsometer angles. You need it to compare instruments that report N, S and C.

**Call:** `func EllipsometricNsc[T Float](psi, delta T) ([3]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | radians | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| `delta` | `T` | radians | Ellipsometer phase difference. | Finite. |

**Result:** `[3]T` plus `error`. [N, S, C] = [cos(2*psi), sin(2*psi)*cos(delta), sin(2*psi)*sin(delta)], with no unit. Some instruments reverse the sign of S.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`.

**Example:**

```go
value, err := thinfilm.EllipsometricNsc(0.6, 1.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[0.3623577545 0.3377315903 0.8686968578]
```

**Method:** It applies the double-angle trigonometric formulas.

### PseudoDielectricFromAngles

**In plain words:** Tells you the apparent dielectric property from measured ellipsometer angles. You need it for a quick check of a bare material.

**Call:** `func PseudoDielectricFromAngles[T Float](psi, delta, ambient, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | radians | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| `delta` | `T` | radians | Ellipsometer phase difference. | Finite. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `Complex[T]` plus `error`. Complex pseudo dielectric function, with no unit. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means rho is -1. Use angles whose reflection ratio is not -1. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.PseudoDielectricFromAngles(0.6, 1.2, 1.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
0.08442136271 -0.002939908645i
```

**Method:** It converts the angles to rho, then inverts the two-phase ellipsometry formula.

### FilmReflection

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Call:** `func FilmReflection[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `film` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `Complex[T]` plus `error`. A complex number: the amplitude reflection coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmReflection(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.1789341919 -0.004333228274i
```

**Method:** It adds the reflections inside the film with the Airy formula.

### FilmTransmission

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Call:** `func FilmTransmission[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `film` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `Complex[T]` plus `error`. A complex number: the amplitude transmission coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmTransmission(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.04810360215 +0.7769300262i
```

**Method:** It adds the transmitted waves inside the film with the Airy formula.

### FilmReflectance

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Call:** `func FilmReflectance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `film` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1: the share of the light power that is reflected.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmReflectance(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.0320362219
```

**Method:** It takes the square of the size of the Airy reflection coefficient.

### FilmTransmittance

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Call:** `func FilmTransmittance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `film` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1: the share of the light power that goes through.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmTransmittance(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9456827567
```

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### FilmPhaseThickness

**In plain words:** Tells you the phase that light gains in one pass through a film. You need it to check where interference occurs.

**Call:** `func FilmPhaseThickness[T Float](ambient T, film Layer[T], wavelength, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `film` | `Layer[T]` | index: none; thickness: length | Index is n + i k; Thickness is the layer thickness. | Finite Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `Complex[T]` plus `error`. Complex phase thickness in radians; Re is the phase and Im is the attenuation exponent. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmPhaseThickness(1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
1.633377344 +0.01166542823i
```

**Method:** It uses beta = 2*pi*q*thickness/wavelength.

### FilmExtremumWavelength

**In plain words:** Tells you a wavelength where a clear film has a reflection peak or dip. You need it to place interference fringes.

**Call:** `func FilmExtremumWavelength[T Float](ambient, filmIndex, thickness, angle, order T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `filmIndex` | `T` | none | Clear film index. | Finite and > 0. |
| `thickness` | `T` | length | Film thickness. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `order` | `T` | none | Interference order. | Finite whole number >= 1. |

**Result:** `T` plus `error`. Extremum wavelength, in the thickness length unit; the type of extremum depends on the boundary indices.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means filmIndex <= ambient*sin(angle). Increase filmIndex or reduce the angle to get a propagating wave. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmExtremumWavelength(1.0, 1.46, 100.0, 0.3, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
571.9115746
```

**Method:** It uses wavelength = 4*thickness*q/order.

### FilmThicknessFromFringes

**In plain words:** Tells you the thickness of a clear film from two adjacent fringes of the same kind. You need it to estimate film thickness from a spectrum.

**Call:** `func FilmThicknessFromFringes[T Float](ambient, filmIndex, angle, wavelength1, wavelength2 T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `filmIndex` | `T` | none | Clear film index. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `wavelength1` | `T` | length | Vacuum wavelength. | Finite and > 0; wavelength2 must differ from wavelength1. |
| `wavelength2` | `T` | length | Vacuum wavelength. | Finite and > 0; wavelength2 must differ from wavelength1. |

**Result:** `T` plus `error`. Film thickness in the wavelength length unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. Equal wavelengths are invalid; set wavelength2 to a different adjacent fringe. `*NoValueError` (`ErrNoValue`) means filmIndex <= ambient*sin(angle). Increase filmIndex or reduce the angle to get a propagating wave. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FilmThicknessFromFringes(1.0, 1.46, 0.3, 500.0, 600.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
1049.113231
```

**Method:** It uses wavelength1*wavelength2/(2*q*abs(wavelength1-wavelength2)).

### InternalTransmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Call:** `func InternalTransmittance[T Float](layer Layer[T], tangentialIndex, wavelength T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layer` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.InternalTransmittance(thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), 0.0, 550.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9774110912
```

**Method:** It takes the exponential of minus the absorption along the path in the layer.

### CascadeReflectance

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `func CascadeReflectance[T Float](frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frontReflectance` | `T` | none | reflectance of the front surface from outside. | A finite number from 0 to 1. |
| `frontTransmittance` | `T` | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
| `frontReflectanceBack` | `T` | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
| `frontTransmittanceBack` | `T` | none | transmittance of the front surface from inside. | A finite number from 0 to 1. |
| `backReflectance` | `T` | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
| `internal` | `T` | none | internal transmittance of the layer. | A finite number from 0 to 1. |

**Result:** `T` plus `error`. A number: the total reflectance.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the repeated-reflection series does not converge: frontReflectanceBack*backReflectance*internal*internal >= 1. Reduce a reflection or the internal transmittance. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.CascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.06989858857
```

**Method:** It adds the power of all bounces between the two surfaces.

### CascadeTransmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `func CascadeTransmittance[T Float](frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frontTransmittance` | `T` | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
| `frontReflectanceBack` | `T` | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
| `backReflectance` | `T` | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
| `backTransmittance` | `T` | none | transmittance of the back surface from inside. | A finite number from 0 to 1. |
| `internal` | `T` | none | internal transmittance of the layer. | A finite number from 0 to 1. |

**Result:** `T` plus `error`. A number: the total transmittance.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the repeated-reflection series does not converge: frontReflectanceBack*backReflectance*internal*internal >= 1. Reduce a reflection or the internal transmittance. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.CascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.8305163492
```

**Method:** It adds the power of all bounces between the two surfaces.

### SlabReflectance

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Call:** `func SlabReflectance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `slab` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `exit` | `T` | none | refractive index of the medium behind the plate. No unit. | A finite number above 0. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A repeated-reflection series can also fail to converge. Reduce the internal reflection or attenuation factor. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.SlabReflectance(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), 1.0, 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.07448957992
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### SlabTransmittance

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Call:** `func SlabTransmittance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `slab` | `Layer[T]` | length | Index gives n + i k; Thickness gives the layer thickness. | All fields finite. Index.Re > 0, Index.Im >= 0, Thickness >= 0. |
| `exit` | `T` | none | refractive index of the medium behind the plate. No unit. | A finite number above 0. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A repeated-reflection series can also fail to converge. Reduce the internal reflection or attenuation factor. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.SlabTransmittance(thinfilm.PolarizationS, 1.0, thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0), 1.0, 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9025193351
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### IncoherentStackReflectance

**In plain words:** Tells you the reflectance of several thick layers with no interference fringes. You need it for a stack under broad-band light.

**Call:** `func IncoherentStackReflectance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `exit` | `T` | none | Exit medium index. | Finite and > 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `T` plus `error`. Total reflectance, a power fraction with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A repeated-reflection series can also fail to converge. Reduce the internal reflection or attenuation factor. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.IncoherentStackReflectance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, 1.0, 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.07448957992
```

**Method:** It cascades surface power fractions and one-pass attenuation from the last layer to the first.

### IncoherentStackTransmittance

**In plain words:** Tells you the transmittance of several thick layers with no interference fringes. You need it for a stack under broad-band light.

**Call:** `func IncoherentStackTransmittance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `exit` | `T` | none | Exit medium index. | Finite and > 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `T` plus `error`. Total transmittance, a power fraction with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A repeated-reflection series can also fail to converge. Reduce the internal reflection or attenuation factor. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.IncoherentStackTransmittance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, 1.0, 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9025193351
```

**Method:** It cascades surface power fractions and one-pass attenuation from the last layer to the first.

### IncoherentStackAbsorptance

**In plain words:** Tells you the absorptance of several thick layers with no interference fringes. You need it for a stack under broad-band light.

**Call:** `func IncoherentStackAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `exit` | `T` | none | Exit medium index. | Finite and > 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |

**Result:** `T` plus `error`. Total absorptance, a power fraction with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A repeated-reflection series can also fail to converge. Reduce the internal reflection or attenuation factor. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.IncoherentStackAbsorptance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, 1.0, 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.02299108498
```

**Method:** It cascades surface power fractions and one-pass attenuation from the last layer to the first.

### NormalIndex

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Call:** `func NormalIndex[T Float](index Complex[T], tangentialIndex T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `Complex[T]` | none | complex refractive index (n + i k). | n is finite and above 0. k is finite and 0 or more. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |

**Result:** `Complex[T]` plus `error`. A complex number: the index of the wave along the normal. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.NormalIndex(thinfilm.ComplexReal(1.5), 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
1.5 +0i
```

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### FresnelReflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Call:** `func FresnelReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
| `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |

**Result:** `Complex[T]` plus `error`. A complex number: the Fresnel amplitude reflection coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FresnelReflection(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.2 +0i
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### FresnelTransmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Call:** `func FresnelTransmission[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
| `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |

**Result:** `Complex[T]` plus `error`. A complex number: the Fresnel amplitude transmission coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.FresnelTransmission(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
0.8 +0i
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### InterfaceReflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Call:** `func InterfaceReflectance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
| `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.InterfaceReflectance(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.04
```

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

### InterfaceTransmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Call:** `func InterfaceTransmittance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. | n is finite and above 0. k is finite and 0 or more. |
| `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. | n is finite and above 0. k is finite and 0 or more. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. | A finite number, 0 or more. |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.InterfaceTransmittance(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.96
```

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### RoughReflection

**In plain words:** Tells you the reflected wave at a boundary with small roughness. You need it to estimate the loss from a rough surface.

**Call:** `func RoughReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `incident` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `transmitted` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `tangentialIndex` | `T` | none | Ambient index times sin(angle). | Finite and >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `roughness` | `T` | length | Root mean square surface height; use in the small-roughness model. | Finite and >= 0; same length unit as wavelength. |

**Result:** `Complex[T]` plus `error`. Complex amplitude coefficient, with no unit. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.RoughReflection(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0, 550.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.1996870279 +0i
```

**Method:** It multiplies the Fresnel reflection by the Nevot-Croce factor exp(-2*k0*k0*roughness*roughness*qi*qt). Here k0 = 2*pi/wavelength.

### DebyeWallerReflection

**In plain words:** Tells you the reflected wave with a rough-surface phase correction. You need it for a Debye-Waller roughness model.

**Call:** `func DebyeWallerReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `incident` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `transmitted` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `tangentialIndex` | `T` | none | Ambient index times sin(angle). | Finite and >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `roughness` | `T` | length | Root mean square surface height; use in the small-roughness model. | Finite and >= 0; same length unit as wavelength. |

**Result:** `Complex[T]` plus `error`. Complex amplitude coefficient, with no unit. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.DebyeWallerReflection(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0, 550.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.1997912975 +0i
```

**Method:** It multiplies the Fresnel reflection by exp(-2*k0*k0*roughness*roughness*qi*qi). Here k0 = 2*pi/wavelength.

### RoughTransmission

**In plain words:** Tells you the transmitted wave at a boundary with small roughness. You need it when a rough-surface model also needs transmission.

**Call:** `func RoughTransmission[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `incident` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `transmitted` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `tangentialIndex` | `T` | none | Ambient index times sin(angle). | Finite and >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `roughness` | `T` | length | Root mean square surface height; use in the small-roughness model. | Finite and >= 0; same length unit as wavelength. |

**Result:** `Complex[T]` plus `error`. Complex amplitude coefficient, with no unit. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.RoughTransmission(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0, 550.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
0.8000522046 +0i
```

**Method:** It multiplies the Fresnel transmission by exp(k0*k0*roughness*roughness*(qi-qt)*(qi-qt)/2). Here k0 = 2*pi/wavelength.

### RoughInterfaceReflectance

**In plain words:** Tells you the power reflected by a boundary with small roughness. You need it to estimate a rough surface reflectance.

**Call:** `func RoughInterfaceReflectance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `incident` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `transmitted` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `tangentialIndex` | `T` | none | Ambient index times sin(angle). | Finite and >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `roughness` | `T` | length | Root mean square surface height; use in the small-roughness model. | Finite and >= 0; same length unit as wavelength. |

**Result:** `T` plus `error`. Power fraction with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.RoughInterfaceReflectance(thinfilm.PolarizationS, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.0, 550.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.03987490913
```

**Method:** It takes the squared size of the Nevot-Croce reflection amplitude. Here k0 = 2*pi/wavelength.

### QuarterWaveThickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Call:** `func QuarterWaveThickness[T Float](index, wavelength, tangentialIndex T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `T` | none | refractive index of the layer. No unit. | A finite number above 0. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `tangentialIndex` | `T` | none | the ambient index times the sine of the angle of incidence. No unit. Use 0 for light that goes straight in. | Finite and >= 0. See Errors when tangentialIndex >= index. |

**Result:** `T` plus `error`. The thickness, in the same length unit as the wavelength.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means tangentialIndex >= index. Reduce tangentialIndex below index to obtain a propagating wave. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.QuarterWaveThickness(1.5, 550.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
91.66666667
```

**Method:** It divides the wavelength by four times the normal index.

### BraggReflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Call:** `func BraggReflectance[T Float](high, low T, pairs uint32, ambient, substrate T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | `T` | none | index of the high-index layer, next to the ambient. | A finite number above 0. |
| `low` | `T` | none | index of the low-index layer. | A finite number above 0. |
| `pairs` | `uint32` | none | pairs input. | number of high and low layer pairs. A whole number, 0 or more. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `substrate` | `T` | none | real refractive index of the substrate. | A finite number above 0. |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.BraggReflectance(2.1, 1.45, uint32(5), 1.0, 1.52)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9372316084
```

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### IdealArIndex

**In plain words:** Tells you the ideal index of a quarter-wave coating that removes reflection. You need it to choose a coating material.

**Call:** `func IdealArIndex[T Float](ambient, substrate T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `substrate` | `T` | none | Substrate refractive index. | Finite and > 0. |

**Result:** `T` plus `error`. Ideal layer index, with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.IdealArIndex(1.0, 1.52)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
1.232882801
```

**Method:** It takes the geometric mean sqrt(ambient)*sqrt(substrate).

### QuarterWaveArReflectance

**In plain words:** Tells you how much light a quarter-wave coating reflects at normal incidence. You need it to check a coating material at its design wavelength.

**Call:** `func QuarterWaveArReflectance[T Float](ambient, film, substrate T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `film` | `T` | none | Film refractive index. | Finite and > 0. |
| `substrate` | `T` | none | Substrate refractive index. | Finite and > 0. |

**Result:** `T` plus `error`. Reflected power fraction, with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.QuarterWaveArReflectance(1.0, 1.38, 1.52)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.01260079021
```

**Method:** It uses the squared quarter-wave reflection ratio (ambient*substrate-film*film)/(ambient*substrate+film*film).

### VCoatThicknesses

**In plain words:** Tells you the thicknesses of two clear layers that cancel reflection at one wavelength. You need it to design a two-layer anti-reflection coating.

**Call:** `func VCoatThicknesses[T Float](ambient, outer, inner, substrate, wavelength T) ([2]T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `outer` | `T` | none | Outer layer index. | Finite and > 0. |
| `inner` | `T` | none | Inner layer index. | Finite and > 0. |
| `substrate` | `T` | none | Substrate refractive index. | Finite and > 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |

**Result:** `[2]T` plus `error`. [outer thickness, inner thickness], in the wavelength length unit; both phase thicknesses are in (0, pi/2].

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means no design exists with both phases in (0, pi/2]. Choose other layer indices. For this branch, (inner - sqrt(ambient*substrate)) and (sqrt(ambient*substrate) - outer) must have the same nonzero sign; substrate - ambient must be nonzero and must not have the opposite sign to outer*sqrt(substrate) - inner*sqrt(ambient). A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.VCoatThicknesses(1.0, 1.2, 1.4, 1.52, 550.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
[97.69798193 45.81779258]
```

**Method:** It solves the two-layer zero-reflection equations with atan2.

### BraggBandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Call:** `func BraggBandwidth[T Float](high, low T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `high` | `T` | none | index of the high-index layer. | A finite number above 0. |
| `low` | `T` | none | index of the low-index layer. | A finite number above 0. |

**Result:** `T` plus `error`. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.BraggBandwidth(2.1, 1.45)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.2344510286
```

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### StackReflection

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Call:** `func StackReflection[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `layers` | `[]Layer[T]` | length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). | An empty list means a bare surface. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `Complex[T]` plus `error`. A complex number: the amplitude reflection coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackReflection(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.1789341919 -0.004333228274i
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### StackTransmission

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Call:** `func StackTransmission[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `layers` | `[]Layer[T]` | length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). | An empty list means a bare surface. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `Complex[T]` plus `error`. A complex number: the amplitude transmission coefficient. The fields `Re` and `Im` hold the real and imaginary parts, in the stated unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackTransmission(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %+.10gi\n", value.Re, value.Im)
```

```text
-0.04810360215 +0.7769300262i
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### StackReflectance

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Call:** `func StackReflectance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `layers` | `[]Layer[T]` | length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). | An empty list means a bare surface. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackReflectance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.0320362219
```

**Method:** It takes the square of the size of the stack reflection coefficient.

### StackTransmittance

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Call:** `func StackTransmittance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `layers` | `[]Layer[T]` | length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). | An empty list means a bare surface. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A zero Fresnel or multiple-reflection denominator also gives `*NoValueError`. Change the media or angle to avoid that singular case. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackTransmittance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9456827567
```

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### StackAbsorptance

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Call:** `func StackAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | polarization input. | the way the light wave swings. `PolarizationS` or `PolarizationP`. |
| `ambient` | `T` | none | refractive index of the medium that the light comes from. No unit. | A finite number above 0. |
| `layers` | `[]Layer[T]` | length | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). | An empty list means a bare surface. |
| `substrate` | `Complex[T]` | none | complex refractive index (n + i k) of the material under the layers. No unit. | n is finite and above 0. k is finite and 0 or more. |
| `wavelength` | `T` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). | A finite number above 0. |
| `angle` | `T` | radians | angle of the light from the normal (the line at a right angle to the surface). Radians. | At least 0 and less than pi/2 (90 degrees). |

**Result:** `T` plus `error`. A number from 0 to 1: one minus the reflectance minus the transmittance.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackAbsorptance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.02228102142
```

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

### StackLayerAbsorptance

**In plain words:** Tells you the share of light absorbed in one layer of a stack. You need it to find which layer heats up.

**Call:** `func StackLayerAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `substrate` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `layer` | `int` | none | Zero-based selected layer number. | 0 <= layer < len(layers). |

**Result:** `T` plus `error`. Absorbed power fraction in the selected layer, with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. The selected layer and depth must also lie in the table ranges. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackLayerAbsorptance(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3, 0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.02228102142
```

**Method:** It subtracts the bottom energy flux from the top energy flux and divides by the incident flux.

### StackLayerAbsorptances

**In plain words:** Tells you the share of light absorbed in each layer of a stack. You need it to compare heat loads across a coating.

**Call:** `func StackLayerAbsorptances[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, out []T) error`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `substrate` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `out` | `[]T` | none | Caller-owned output slice, one absorbed power fraction per layer. | len(out) == len(layers). |

**Result:** `error` only. No result value; out[j] is the absorbed power fraction in layers[j], with no unit. An error can leave earlier entries written.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. The selected layer and depth must also lie in the table ranges. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
out := make([]float64, 1)
err := thinfilm.StackLayerAbsorptances(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3, out)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", out)
```

```text
[0.02228102142]
```

**Method:** It computes the normalized energy-flux loss of each layer.

### StackFluxAt

**In plain words:** Tells you the net light power at a depth in one layer. You need it to follow energy through a coating.

**Call:** `func StackFluxAt[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int, depth T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `substrate` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `layer` | `int` | none | Zero-based selected layer number. | 0 <= layer < len(layers). |
| `depth` | `T` | length | Distance from the top of the selected layer. | Finite; 0 <= depth <= layers[layer].Thickness. |

**Result:** `T` plus `error`. Net normal energy flux divided by incident flux, with no unit.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. The selected layer and depth must also lie in the table ranges. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackFluxAt(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3, 0, 50.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.9564547988
```

**Method:** It evaluates forward and backward waves and their normal Poynting flux.

### StackAbsorptionDensity

**In plain words:** Tells you how much light is absorbed per length at a depth in one layer. You need it to find where heat is deposited.

**Call:** `func StackAbsorptionDensity[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int, depth T) (T, error)`

Use `T = float32` for single precision or `T = float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `polarization` | `Polarization` | none | Direction of the electric field. | PolarizationS or PolarizationP. |
| `ambient` | `T` | none | Ambient refractive index. | Finite and > 0. |
| `layers` | `[]Layer[T]` | index: none; thickness: length | Layers from ambient to exit or substrate. | Each Index.Re > 0, Index.Im >= 0, Thickness >= 0; all finite. Empty is allowed. |
| `substrate` | `Complex[T]` | none | Refractive index n + i k. | Finite Re > 0 and Im >= 0. |
| `wavelength` | `T` | length | Vacuum wavelength. | Finite and > 0. |
| `angle` | `T` | radians | Angle of incidence from the normal. | Finite; 0 <= angle < pi/2. |
| `layer` | `int` | none | Zero-based selected layer number. | 0 <= layer < len(layers). |
| `depth` | `T` | length | Distance from the top of the selected layer. | Finite; 0 <= depth <= layers[layer].Thickness. |

**Result:** `T` plus `error`. Absorbed power per length divided by incident power, in inverse length units.

**Errors:** `*InvalidInputError` (`ErrInvalidInput`) means an input is outside the table limits. Correct the argument named in `Name`. `*NoValueError` (`ErrNoValue`) means the incident energy flux is not positive. Use media and an angle with positive incident flux. The selected layer and depth must also lie in the table ranges. A nonfinite result gives `*NoValueError` (`ErrNoValue`); use less extreme inputs to avoid overflow or a singularity.

**Example:**

```go
value, err := thinfilm.StackAbsorptionDensity(thinfilm.PolarizationS, 1.0, []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.NewComplex(1.46, 0.01), 100.0)}, thinfilm.ComplexReal(1.52), 550.0, 0.3, 0, 50.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.0002224183895
```

**Method:** It evaluates the local loss from the forward and backward waves.

## Errors

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use `errors.Is(err, thinfilm.ErrInvalidInput)` or `errors.Is(err, thinfilm.ErrNoValue)` to classify errors, including wrapped errors. Use `errors.As` with a `*thinfilm.InvalidInputError` or `*thinfilm.NoValueError` variable to read details. `InvalidInputError` has `Name` and `Reason`; `NoValueError` has `Reason`. Both implement `error` and an `Is(error) bool` method. The marked example below shows both checks.

The error text formats match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

Inputs are checked in argument order. The first invalid argument supplies the name; names use the Rust snake_case spelling. Valid inputs can still have no finite result, for example a nonconvergent reflection series. Reason text is provided by the particular check; use the sentinels and typed fields to handle errors rather than parsing strings.

## Number types

`Float` accepts `float32`, `float64`, and defined types with those underlying types.
`Complex[T]` has fields `Re T` and `Im T`. Use `NewComplex(re, im)` or `ComplexReal(re)`.
`Layer[T]` has fields `Index Complex[T]` and `Thickness T`. `NewLayer(index, thickness)` does not validate inputs.
Validation occurs when you call an optical function.

The complex methods are `Conj`, `NormSqr`, `Abs`, `Scale`, `Sqrt`, `Cis`, `IsFinite`, `Add`, `Sub`, `Mul`, `Div` and `Neg`.
`PolarizationS` and `PolarizationP` select the two polarizations. Use these named constants.
`Version` gives the library version.

Angles and phase thicknesses use radians. Refractive indices and power fractions have no unit.
Thickness, depth, roughness and wavelength must use one length unit.
The complex index uses n + i k with n > 0 and k >= 0, for the time factor exp(-i*omega*t).
The ambient medium is lossless. Transmittance includes power that enters an absorbing substrate.

## Accuracy

Go uses the standard `math` package. Its transcendental operations can differ from Rust `libm` by a few last bits.
For `float32`, Go computes these operations in `float64` and converts back.
Both precisions pass the per-case bounds against reference values calculated with mpmath at 60 decimal digits.
The tests also compare independent NumPy float64 formulas and check physical properties, such as conservation of energy.
Each error bound accounts for rounding and for how strongly the result changes with its inputs.
In the Go replay on this checkout, the largest double-precision error was 46.4994 times machine precision times input sensitivity, for FilmTransmittance; its bound was 256.
The largest single-precision error was 28.4944 in the same units, also for FilmTransmittance; its bound was 128.
These are measured errors on the tested inputs, not fixed absolute or relative error guarantees for all inputs.

## Release notes

### 2026-12-13 status

Go has no registry release. Use the local checkout setup above. The checkout provides 58 optical functions in both precisions and an optional C-backed package.
The [full release notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md) record the other language releases.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).
Include the function, inputs, Go version and error text.

## Technical notes

The original [Go implementation and validation notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/go.md) include the port map, commands, optional cgo package and its benchmark measurements.
The examples and output on this page are extracted and executed by `TestGoUserPageExamples` in `go/page_test.go`.
The generated-fixture tests use `abs(result - oracle) <= k * eps * scale`, with eps = 2^-52 for float64 and 2^-23 for float32.
The separate NumPy comparison uses each row's cross-check bound. Neither bound assumes that a result near zero has a useful relative error.
The fixture tables cover complex indices, grazing incidence, thick absorbing layers and long mirrors.
Products that feed sums use `T(x*y) + z` to prevent fused multiply-add from changing the intended rounding steps.
The [saved validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) measures Rust results, not Go results.

### Optional cgo package

The optional package `thinfilmcgo` returns Rust results through the C library.
Build the static library from the repository root before building Go code:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

Import the package with:

```go
import thinfilmcgo "github.com/ricemath/ricemath-thinfilm-rust/go/cgo"
```

A C compiler and `CGO_ENABLED=1` are required. The package links the static
library at `target/release/libricemath_thinfilm_capi.a` and the system libraries
`dl`, `pthread` and `m`. The supplied link flags target a Unix host with those
libraries. Cross builds with `CGO_ENABLED=0` build only the package documentation;
its numerical entry points are unavailable in that mode.

The 30 optical functions exposed by the C header have `float64` entry points
with the pure Go names and `float32` entry points with the suffix `F32`. Inputs
and outputs use `thinfilm.Complex`, `thinfilm.Layer`, `thinfilm.Polarization`,
and fixed arrays. Invalid inputs and missing values return the pure Go typed
errors, usable with `errors.As` and `errors.Is`. Each call owns its C error
detail record, so concurrent calls have independent errors. C rejects invalid
polarization codes and limits a stack to 64 layers (`InvalidInputError` names
`layers_len` above that limit). Spectrum and weight slices must have equal
lengths. The package comment lists the optical functions available only in Go.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/`, using the first
successful fixture row of each function, on Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| BrewsterAngleGo | 7536 |
| BrewsterAngleCgo | 18071 |
| EllipsometricAnglesGo | 2300 |
| EllipsometricAnglesCgo | 11668 |

These single-iteration measurements include first-call overhead and are not
steady-state throughput estimates. Choose pure Go by default for deployment
without Rust or a C compiler and for cross compilation. Choose cgo when results
must have the exact Rust bits in the same precision; it adds a language-boundary
call and does not guarantee the same bits as the pure Go math implementation.
The agreement test checks both precisions against every generated fixture row
and reports equal-bit counts alongside the oracle tolerance checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
