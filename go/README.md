# thinfilm

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/thinfilm.svg)](https://pkg.go.dev/ricemath.com/thinfilm)

This package calculates thin-film reflection, transmission, absorption, ellipsometry,
refraction, colour, and quarter-wave coating designs. It is a pure Go port of the
Rust crate in this repository.

## Install

```sh
go get ricemath.com/thinfilm@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.
See [INSTALL.md](INSTALL.md) for fixed versions and offline builds.

## Example

```go
package main

import (
	"fmt"

	thinfilm "ricemath.com/thinfilm"
)

func main() {
	angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Brewster angle: %.10g rad\n", angle)
}
```

Its output:

```text
Brewster angle: 0.9827937232 rad
```

## Functions

The package has 58 optical functions. They accept `float32` and `float64`.
Angles are in radians. Thickness and wavelength share a caller-chosen length unit.
Indices are dimensionless. Colour weights and index data are caller inputs.

| Function or type | Purpose |
|---|---|
| `Float` | Type set `~float32 \| ~float64`. |
| `Complex[T]` | Real and imaginary components. |
| `NewComplex` | Construct a complex value. |
| `ComplexReal` | Construct a real complex value. |
| `Layer[T]` | Complex index and thickness. |
| `NewLayer` | Construct a layer without validation. |
| `Polarization` | Select `PolarizationS` or `PolarizationP`. |
| `InvalidInputError` | First invalid argument and reason. |
| `NoValueError` | Reason no finite result exists. |
| `BrewsterAngle` | Returns atan(transmitted/incident), in radians. |
| `CriticalAngle` | Returns asin(transmitted/incident), in radians. |
| `RefractionAngle` | Returns asin(incident*sin(angle)/transmitted), in radians. |
| `TirPhaseShifts` | Returns [s,p] phases -2*atan2(w,cos(angle)) and. |
| `TirPhaseDifference` | Returns p-s in radians, with the errors of TirPhaseShifts. |
| `PenetrationDepth` | Returns wavelength/(2*pi*incident*sqrt(sin²(angle)-n²)),. |
| `Tristimulus` | Returns [X,Y,Z]=100*sum(spectrum*weight)/sum(yWeights). |
| `Chromaticity` | Returns dimensionless [X/(X+Y+Z),Y/(X+Y+Z)]. |
| `Cielab` | Returns dimensionless [116*f(Y/Yn)-16,500*(f(X/Xn)-f(Y/Yn)),. |
| `XyzFromCielab` | Inverts Cielab: fy=(L+16)/116, fx=fy+a/500, fz=fy-b/200;. |
| `Cielch` | Returns [L,hypot(a,b),atan2(b,a)] with hue in [0,2*pi) radians;. |
| `DeltaE76` | Returns dimensionless hypot(hypot(dL,da),db). |
| `DeltaE2000` | Returns dimensionless CIEDE2000 with kL=kC=kH=1:. |
| `EllipsometricAngles` | Returns [atan2(|rp|,|rs|), arg(rp/rs)] in radians. |
| `PseudoDielectric` | Returns ambient²*sin²(angle)*(1+tan²(angle)*((1-rho)/(1+rho))²),. |
| `StackEllipsometricAngles` | Returns [psi,delta] from P/S = tan(psi)*exp(i*delta),. |
| `RhoFromAngles` | Returns dimensionless tan(psi)*exp(i*delta) for angles in radians. |
| `EllipsometricNsc` | Returns dimensionless [cos(2*psi),sin(2*psi)*cos(delta),. |
| `PseudoDielectricFromAngles` | Returns PseudoDielectric(tan(psi)*exp(i*delta),1,. |
| `FilmReflection` | Returns (r01+r12*exp(2i*beta))/(1+r01*r12*exp(2i*beta)), dimensionless. |
| `FilmTransmission` | Returns t01*t12*exp(i*beta)/(1+r01*r12*exp(2i*beta)), dimensionless. |
| `FilmReflectance` | Returns |FilmReflection|², dimensionless. |
| `FilmTransmittance` | Returns |FilmTransmission|²*ft/f0, dimensionless, using normal energy flux. |
| `FilmPhaseThickness` | Returns beta=2*pi*q*thickness/wavelength in radians. |
| `FilmExtremumWavelength` | Returns 4*thickness*sqrt(filmIndex²-(ambient*sin(angle))²)/order, in the thickness length unit. |
| `FilmThicknessFromFringes` | Returns wavelength1*wavelength2/(2*q*abs(wavelength1-wavelength2)), in the shared wavelength length unit. |
| `InternalTransmittance` | Returns exp(-4*pi*d*Im(q)/wavelength), a dimensionless one-pass flux fraction. |
| `CascadeReflectance` | Returns Rf+Tf*TfBack*Rb*a^2/(1-RfBack*Rb*a^2), dimensionless. |
| `CascadeTransmittance` | Returns Tf*Tb*a/(1-RfBack*Rb*a^2), dimensionless. |
| `SlabReflectance` | Cascades the bare surfaces: Rf+Tf*TfBack*Rb*a^2/(1-RfBack*Rb*a^2). |
| `SlabTransmittance` | Cascades bare surfaces: Tf*Tb*a/(1-RfBack*Rb*a^2). |
| `IncoherentStackReflectance` | Returns dimensionless R by cascading intensities from the exit toward the ambient. |
| `IncoherentStackTransmittance` | Returns dimensionless T by cascading intensities from the exit toward the ambient. |
| `IncoherentStackAbsorptance` | Returns (1-R)-T, dimensionless, without clamping. |
| `NormalIndex` | Returns sqrt((index-xi)*(index+xi)), dimensionless, on the forward-wave branch. |
| `FresnelReflection` | Returns dimensionless r_s=(qi-qt)/(qi+qt) or r_p=(Nt²*qi-Ni²*qt)/(Nt²*qi+Ni²*qt). |
| `FresnelTransmission` | Returns dimensionless t_s=2*qi/(qi+qt) or t_p=2*Ni*Nt*qi/(Nt²*qi+Ni²*qt). |
| `InterfaceReflectance` | Returns |r|², dimensionless, for dimensionless indices and xi. |
| `InterfaceTransmittance` | Returns |t|²*ft/fi, dimensionless, with f=Re(q) for s and Re(N*conj(q)/conj(N)) for p. |
| `RoughReflection` | Returns dimensionless r*exp(-2*k1*k2*roughness²), k=2*pi*q/wavelength. |
| `DebyeWallerReflection` | Returns dimensionless r*exp(-2*k1²*roughness²), k1=2*pi*qi/wavelength. |
| `RoughTransmission` | Returns dimensionless t*exp((k1-k2)²*roughness²/2), k=2*pi*q/wavelength. |
| `RoughInterfaceReflectance` | Returns |RoughReflection|², dimensionless. |
| `QuarterWaveThickness` | Returns wavelength/(4*sqrt((index-xi)*(index+xi))). |
| `BraggReflectance` | Returns tanh(pairs*ln(high/low)+ln(substrate/ambient)/2)^2, the dimensionless design-wavelength reflectance of a quarter-wave mirror. |
| `IdealArIndex` | Returns sqrt(ambient)*sqrt(substrate), a dimensionless index. |
| `QuarterWaveArReflectance` | Returns ((ambient*substrate-film^2)/ (ambient*substrate+film^2))^2, dimensionless, using a scaled factored form. |
| `VCoatThicknesses` | Returns outer and inner thicknesses p/(2*pi*n)*wavelength, where the phases solve zero normal-incidence reflection in (0, pi/2]. |
| `BraggBandwidth` | Returns (4/pi)*atan2(abs(high-low),2*sqrt(high)*sqrt(low)), the dimensionless fractional stop-band width. |
| `StackReflection` | Returns the amplitude reflection coefficient r of a coherent stack (Airy recursion), dimensionless. |
| `StackTransmission` | Returns the amplitude transmission coefficient t of a coherent stack, dimensionless. |
| `StackReflectance` | Returns R=|r|², dimensionless. |
| `StackTransmittance` | Returns T=|t|²*fs/f0, dimensionless, where light entering an absorbing substrate counts. |
| `StackAbsorptance` | Returns A=(1-R)-T, the fraction absorbed in the layers, dimensionless. |
| `StackLayerAbsorptance` | Returns A_j of layers[layer]: net normal Poynting flux at its top less that at its bottom, over the incident flux, dimensionless. |
| `StackLayerAbsorptances` | Writes StackLayerAbsorptance of every layer into out, bit for bit, dimensionless. |
| `StackFluxAt` | Returns the net normal Poynting flux at depth in layers[layer] over the incident flux, dimensionless. |
| `StackAbsorptionDensity` | Returns the absorbed power per length unit at depth in layers[layer], over the incident flux, in 1/(length unit). |

The `Complex` methods are `Conj`, `NormSqr`, `Abs`, `Scale`, `Sqrt`, `Cis`,
`IsFinite`, `Add`, `Sub`, `Mul`, `Div`, and `Neg`.
`Version` is the library version. `Polarization.String` returns the polarization name.

## Errors

A nil error means success. Check the error before using the result.

| Error | Meaning |
|---|---|
| `ErrInvalidInput`, `*InvalidInputError` | An argument is invalid. `Name` and `Reason` give the details. |
| `ErrNoValue`, `*NoValueError` | Valid inputs have no finite result. `Reason` gives the details. |

Use `errors.Is` to classify errors. Use `errors.As` to read typed details.
Inputs are checked in argument order. Argument names use snake_case.

## Accuracy

The Go tests use the same bounds as the Rust tests.
They compare results with independent reference values and check optical properties.
The bound for each reference row is `abs(result - oracle) <= k * eps * scale`.
Here, `eps` is `2^-52` for `float64` and `2^-23` for `float32`.
Go uses `math` for transcendental functions. It computes these operations in
`float64` before conversion to `float32`. Results can differ from Rust in the last bits.

## Versions

Release tags use `go/vX.Y.Z`, for example `go/v0.1.1`.
The Go version number is the Rust crate version number.
Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- [Go reference](https://pkg.go.dev/ricemath.com/thinfilm)
- [Go API and validation](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/go.md)
- [Contribution guide](CONTRIBUTING.md)

## Licence

MIT OR Apache-2.0. Choose [LICENSE-MIT](LICENSE-MIT) or
[LICENSE-APACHE](LICENSE-APACHE).

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	thinfilm "ricemath.com/thinfilm"
)

func main() {
	// A film of index 1.38 and thickness 99.6 on glass of index 1.52.
	// The light has a wavelength of 550 and hits the film straight on.
	film := thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)
	r, err := thinfilm.FilmReflectance(thinfilm.PolarizationS, 1.0, film,
		thinfilm.ComplexReal(1.52), 550.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Reflectance: %.10g\n", r)
}
```

Its output:

```text
Reflectance: 0.01260080113
```

A program that shows an error:

```go
package main

import (
	"errors"
	"fmt"

	thinfilm "ricemath.com/thinfilm"
)

func main() {
	// The index 0 is not allowed: it must be above 0.
	_, err := thinfilm.NormalIndex(thinfilm.ComplexReal(0.0), 0.5)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, thinfilm.ErrInvalidInput))
	var detail *thinfilm.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
}
```

Its output:

```text
Invalid input: true
Argument: index; reason: must be greater than 0
Error: invalid input index: must be greater than 0
```

## Function examples

The Go package has 58 optical functions. This page has a section for each of the 30 functions of the Rust crate root. The last paragraph of this part names the other 28. Each function has a `float64` and a `float32` version.

| Function | What it does |
|---|---|
| [`BrewsterAngle`](README.md#brewsterangle) | Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. |
| [`CriticalAngle`](README.md#criticalangle) | Tells you at which angle the light stays fully inside a dense material and does not come out. |
| [`RefractionAngle`](README.md#refractionangle) | Tells you in which direction the light goes after it crosses a boundary. |
| [`Chromaticity`](README.md#chromaticity) | Tells you the colour of a light apart from its brightness. |
| [`Cielab`](README.md#cielab) | Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. |
| [`Tristimulus`](README.md#tristimulus) | Tells you the three colour values (X, Y and Z) of a film from its spectrum. |
| [`EllipsometricAngles`](README.md#ellipsometricangles) | Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. |
| [`PseudoDielectric`](README.md#pseudodielectric) | Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. |
| [`FilmReflectance`](README.md#filmreflectance) | Tells you how much of the light one film reflects. |
| [`FilmReflection`](README.md#filmreflection) | Tells you the size and phase of the reflected light wave from one film on a substrate. |
| [`FilmTransmission`](README.md#filmtransmission) | Tells you the size and phase of the light wave that goes through one film into the substrate. |
| [`FilmTransmittance`](README.md#filmtransmittance) | Tells you how much of the light goes through one film into the substrate. |
| [`CascadeReflectance`](README.md#cascadereflectance) | Tells you the total reflection of a thick layer when you know the values of its two surfaces. |
| [`CascadeTransmittance`](README.md#cascadetransmittance) | Tells you the total light that goes through a thick layer when you know the values of its two surfaces. |
| [`InternalTransmittance`](README.md#internaltransmittance) | Tells you what share of the light power crosses a layer once, with no boundary loss. |
| [`SlabReflectance`](README.md#slabreflectance) | Tells you how much light a thick plate reflects, with no fringes. |
| [`SlabTransmittance`](README.md#slabtransmittance) | Tells you how much light goes through a thick plate, with no fringes. |
| [`BraggBandwidth`](README.md#braggbandwidth) | Tells you how wide the band of high reflection of a quarter-wave mirror is. |
| [`BraggReflectance`](README.md#braggreflectance) | Tells you how much light a quarter-wave mirror reflects at its design wavelength. |
| [`QuarterWaveThickness`](README.md#quarterwavethickness) | Tells you how thick a layer must be for a quarter-wave coating at your wavelength. |
| [`StackAbsorptance`](README.md#stackabsorptance) | Tells you how much of the light the layers absorb. |
| [`StackReflectance`](README.md#stackreflectance) | Tells you how much of the light a stack of layers reflects. |
| [`StackReflection`](README.md#stackreflection) | Tells you the size and phase of the reflected light wave from a stack of layers. |
| [`StackTransmission`](README.md#stacktransmission) | Tells you the size and phase of the light wave that goes through a stack of layers. |
| [`StackTransmittance`](README.md#stacktransmittance) | Tells you how much of the light goes through a stack of layers. |
| [`FresnelReflection`](README.md#fresnelreflection) | Tells you the size and phase of the reflected wave at one boundary. |
| [`FresnelTransmission`](README.md#fresneltransmission) | Tells you the size and phase of the wave that crosses one boundary. |
| [`InterfaceReflectance`](README.md#interfacereflectance) | Tells you how much of the light one boundary reflects. |
| [`InterfaceTransmittance`](README.md#interfacetransmittance) | Tells you how much of the light goes through one boundary. |
| [`NormalIndex`](README.md#normalindex) | Tells you how fast a light wave moves toward a boundary in a material, at a given angle. |

In all sections, `T` means `float64` or `float32`. The Go compiler picks `T` from your arguments. A bare number such as `1.0` has type `float64`. To use `float32`, give `float32` values or write the type, for example `thinfilm.BrewsterAngle[float32](1, 1.5)`. Angles are in radians. Thickness and wavelength use one length unit that you choose, for example nanometres.

### `BrewsterAngle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `func BrewsterAngle[T Float](incident, transmitted T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `T` | No unit | real refractive index of the first medium. | A finite number above 0. |
  | `transmitted` | `T` | No unit | real refractive index of the second medium. | A finite number above 0. |

- **Result:** type `T`. The angle in radians, above 0 and below pi/2. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g rad\n", angle)
  ```

  Printed result:

  ```text
  0.9827937232 rad
  ```

- **Method:** It takes the arctangent of the ratio of the two indices.
- **Single precision:** call `thinfilm.BrewsterAngle[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `CriticalAngle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `func CriticalAngle[T Float](incident, transmitted T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `T` | No unit | real refractive index of the first medium. | A finite number above 0. |
  | `transmitted` | `T` | No unit | real refractive index of the second medium. | A finite number above 0. It must be less than `incident`. |

- **Result:** type `T`. The angle in radians, above 0 and below pi/2. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `transmitted` is equal to or more than `incident` (there is no such angle). The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  angle, err := thinfilm.CriticalAngle(1.5, 1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g rad\n", angle)
  ```

  Printed result:

  ```text
  0.7297276562 rad
  ```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.
- **Single precision:** call `thinfilm.CriticalAngle[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `RefractionAngle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `func RefractionAngle[T Float](incident, transmitted, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `T` | No unit | real refractive index of the first medium. | A finite number above 0. |
  | `transmitted` | `T` | No unit | real refractive index of the second medium. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. The angle of the bent ray in radians, from the normal. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): The light cannot enter (total internal reflection). The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  angle, err := thinfilm.RefractionAngle(1.0, 1.5, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g rad\n", angle)
  ```

  Printed result:

  ```text
  0.3253252852 rad
  ```

- **Method:** It uses Snell's law, which links the two angles and the two indices.
- **Single precision:** call `thinfilm.RefractionAngle[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `Chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `func Chromaticity[T Float](xyz [3]T) ([2]T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `[3]T` | none | the three colour values `[X, Y, Z]`. | Finite numbers. |

- **Result:** type `[2]T`. Two numbers `[x, y]`. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): A value is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): X + Y + Z is 0. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  xy, err := thinfilm.Chromaticity([3]float64{41.2, 21.3, 1.9})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("x=%.10g y=%.10g\n", xy[0], xy[1])
  ```

  Printed result:

  ```text
  x=0.6397515528 y=0.3307453416
  ```

- **Method:** It divides X and Y by the sum X + Y + Z.
- **Single precision:** call `thinfilm.Chromaticity[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `Cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `func Cielab[T Float](xyz, white [3]T) ([3]T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `[3]T` | none | the colour values `[X, Y, Z]` of the sample. | Finite numbers, 0 or more. |
  | `white` | `[3]T` | none | the colour values of the white light. | Finite numbers above 0. |

- **Result:** type `[3]T`. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `xyz` has a value below 0 or not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `white` has a value that is 0 or less. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  lab, err := thinfilm.Cielab([3]float64{41.2, 21.3, 1.9}, [3]float64{100, 100, 100})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("L=%.10g a=%.10g b=%.10g\n", lab[0], lab[1], lab[2])
  ```

  Printed result:

  ```text
  L=53.27627439 a=73.44631205 b=66.07381942
  ```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.
- **Single precision:** call `thinfilm.Cielab[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `Tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `func Tristimulus[T Float](spectrum, xWeights, yWeights, zWeights []T) ([3]T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `spectrum` | `[]T` | No unit | reflectance or transmittance at each sample wavelength. | A list that is not empty, with finite numbers. |
  | `xWeights` | `[]T` | none | weights for X at the same wavelengths (colour-matching function times light source times step). | A list of the same length, with finite numbers. |
  | `yWeights` | `[]T` | none | the same for Y. | see meaning |
  | `zWeights` | `[]T` | none | the same for Z. | see meaning |

- **Result:** type `[3]T`. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): A list is empty, a list has a different length or has a number that is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): The sum of the Y weights is 0. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  xyz, err := thinfilm.Tristimulus(
  	[]float64{0.5, 0.5, 0.5},
  	[]float64{20, 50, 30},
  	[]float64{30, 40, 30},
  	[]float64{50, 10, 0},
  )
  if err != nil {
  	panic(err)
  }
  fmt.Printf("X=%.10g Y=%.10g Z=%.10g\n", xyz[0], xyz[1], xyz[2])
  ```

  Printed result:

  ```text
  X=50 Y=50 Z=30
  ```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.
- **Single precision:** call `thinfilm.Tristimulus[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `EllipsometricAngles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `func EllipsometricAngles[T Float](rp, rs Complex[T]) ([2]T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rp` | `Complex[T]` | none | complex reflection coefficient for P light. | Finite parts. It is not 0. |
  | `rs` | `Complex[T]` | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |

- **Result:** type `[2]T`. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): A part is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `r_p` or `r_s` is 0. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  angles, err := thinfilm.EllipsometricAngles(
  	thinfilm.NewComplex(-0.1, 0.02), thinfilm.NewComplex(-0.4, 0.05))
  if err != nil {
  	panic(err)
  }
  fmt.Printf("psi=%.10g delta=%.10g\n", angles[0], angles[1])
  ```

  Printed result:

  ```text
  psi=0.2477834762 delta=-0.0730405653
  ```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.
- **Single precision:** call `thinfilm.EllipsometricAngles[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `PseudoDielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `func PseudoDielectric[T Float](rp, rs Complex[T], ambient, angle T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rp` | `Complex[T]` | none | complex reflection coefficient for P light. | Finite parts. |
  | `rs` | `Complex[T]` | none | complex reflection coefficient for S light. | Finite parts. It is not 0. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `angle` | `T` | none | angle of incidence in radians. | Above 0 and less than pi/2. |

- **Result:** type `Complex[T]`. A complex number: the pseudo dielectric function. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): A part is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `r_s` is 0 or `r_p / r_s` is -1. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.PseudoDielectric(
  	thinfilm.NewComplex(-0.1, 0.02), thinfilm.NewComplex(-0.4, 0.05), 1.0, 1.1)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  1.884231259 +0.08612855923i
  ```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.
- **Single precision:** call `thinfilm.PseudoDielectric[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FilmReflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `func FilmReflectance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `film` | `Layer[T]` | none | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1: the share of the light power that is reflected. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FilmReflectance(thinfilm.PolarizationS, 1.0,
  	thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6),
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.01260080113
  ```

- **Method:** It takes the square of the size of the Airy reflection coefficient.
- **Single precision:** call `thinfilm.FilmReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FilmReflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `func FilmReflection[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `film` | `Layer[T]` | none | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `Complex[T]`. A complex number: the amplitude reflection coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FilmReflection(thinfilm.PolarizationS, 1.0,
  	thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6),
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  -0.1122532757 -5.676577277e-05i
  ```

- **Method:** It adds the reflections inside the film with the Airy formula.
- **Single precision:** call `thinfilm.FilmReflection[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FilmTransmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `func FilmTransmission[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `film` | `Layer[T]` | none | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `Complex[T]`. A complex number: the amplitude transmission coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FilmTransmission(thinfilm.PolarizationS, 1.0,
  	thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6),
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  0.0004862282912 +0.8059804586i
  ```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.
- **Single precision:** call `thinfilm.FilmTransmission[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FilmTransmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `func FilmTransmittance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `film` | `Layer[T]` | none | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. | The thickness is finite and 0 or more, in the same length unit as the wavelength. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1: the share of the light power that goes through. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The light power in the ambient is 0 or less. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FilmTransmittance(thinfilm.PolarizationS, 1.0,
  	thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6),
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9873991989
  ```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.
- **Single precision:** call `thinfilm.FilmTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `CascadeReflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `func CascadeReflectance[T Float](frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frontReflectance` | `T` | none | reflectance of the front surface from outside. | A finite number from 0 to 1. |
  | `frontTransmittance` | `T` | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
  | `frontReflectanceBack` | `T` | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
  | `frontTransmittanceBack` | `T` | none | transmittance of the front surface from inside. | A finite number from 0 to 1. |
  | `backReflectance` | `T` | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
  | `internal` | `T` | none | internal transmittance of the layer. | A finite number from 0 to 1. |

- **Result:** type `T`. A number: the total reflectance. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is not finite or is outside 0 to 1. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The result is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
- **Example:**

  ```go
  r, err := thinfilm.CascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.06989858857
  ```

- **Method:** It adds the power of all bounces between the two surfaces.
- **Single precision:** call `thinfilm.CascadeReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `CascadeTransmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `func CascadeTransmittance[T Float](frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frontTransmittance` | `T` | none | transmittance of the front surface from outside. | A finite number from 0 to 1. |
  | `frontReflectanceBack` | `T` | none | reflectance of the front surface from inside. | A finite number from 0 to 1. |
  | `backReflectance` | `T` | none | reflectance of the back surface from inside. | A finite number from 0 to 1. |
  | `backTransmittance` | `T` | none | transmittance of the back surface from inside. | A finite number from 0 to 1. |
  | `internal` | `T` | none | internal transmittance of the layer. | A finite number from 0 to 1. |

- **Result:** type `T`. A number: the total transmittance. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is not finite or is outside 0 to 1. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The result is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
- **Example:**

  ```go
  r, err := thinfilm.CascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.8305163492
  ```

- **Method:** It adds the power of all bounces between the two surfaces.
- **Single precision:** call `thinfilm.CascadeTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `InternalTransmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `func InternalTransmittance[T Float](layer Layer[T], tangentialIndex, wavelength T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layer` | `Layer[T]` | none | a layer with a complex index and a thickness (limits as for a film). | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layer := thinfilm.NewLayer(thinfilm.NewComplex(1.5, 0.0001), 1000.0)
  r, err := thinfilm.InternalTransmittance(layer, 0.0, 550.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9977178135
  ```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.
- **Single precision:** call `thinfilm.InternalTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `SlabReflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `func SlabReflectance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `slab` | `Layer[T]` | none | the plate, with a complex index and a thickness (limits as for a film). | see meaning |
  | `exit` | `T` | No unit | refractive index of the medium behind the plate. | A finite number above 0. |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  slab := thinfilm.NewLayer(thinfilm.NewComplex(1.5, 0.0001), 1000.0)
  r, err := thinfilm.SlabReflectance(thinfilm.PolarizationS, 1.0, slab, 1.0, 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.07675447299
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.
- **Single precision:** call `thinfilm.SlabReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `SlabTransmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `func SlabTransmittance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `slab` | `Layer[T]` | none | the plate, with a complex index and a thickness (limits as for a film). | see meaning |
  | `exit` | `T` | No unit | refractive index of the medium behind the plate. | A finite number above 0. |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  slab := thinfilm.NewLayer(thinfilm.NewComplex(1.5, 0.0001), 1000.0)
  r, err := thinfilm.SlabTransmittance(thinfilm.PolarizationS, 1.0, slab, 1.0, 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9209635618
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.
- **Single precision:** call `thinfilm.SlabTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `BraggBandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `func BraggBandwidth[T Float](high, low T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `T` | none | index of the high-index layer. | A finite number above 0. |
  | `low` | `T` | none | index of the low-index layer. | A finite number above 0. |

- **Result:** type `T`. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.BraggBandwidth(2.35, 1.38)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.3349609722
  ```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.
- **Single precision:** call `thinfilm.BraggBandwidth[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `BraggReflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `func BraggReflectance[T Float](high, low T, pairs uint32, ambient, substrate T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `T` | none | index of the high-index layer, next to the ambient. | A finite number above 0. |
  | `low` | `T` | none | index of the low-index layer. | A finite number above 0. |
  | `pairs` | `uint32` | none | number of high and low layer pairs. | A whole number, 0 or more. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `substrate` | `T` | none | real refractive index of the substrate. | A finite number above 0. |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.BraggReflectance(2.35, 1.38, 5, 1.0, 1.52)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9872489352
  ```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.
- **Single precision:** call `thinfilm.BraggReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `QuarterWaveThickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `func QuarterWaveThickness[T Float](index, wavelength, tangentialIndex T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `T` | No unit | refractive index of the layer. | A finite number above 0. |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. |

- **Result:** type `T`. The thickness, in the same length unit as the wavelength. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): `tangential_index` is equal to or more than `index`. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.QuarterWaveThickness(1.38, 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  99.63768116
  ```

- **Method:** It divides the wavelength by four times the normal index.
- **Single precision:** call `thinfilm.QuarterWaveThickness[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `StackAbsorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `func StackAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `layers` | `[]Layer[T]` | none | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1: one minus the reflectance minus the transmittance. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layers := []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)}
  r, err := thinfilm.StackAbsorptance(thinfilm.PolarizationS, 1.0, layers,
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  -3.330669074e-16
  ```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.
- **Single precision:** call `thinfilm.StackAbsorptance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `StackReflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `func StackReflectance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `layers` | `[]Layer[T]` | none | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layers := []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)}
  r, err := thinfilm.StackReflectance(thinfilm.PolarizationS, 1.0, layers,
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.01260080113
  ```

- **Method:** It takes the square of the size of the stack reflection coefficient.
- **Single precision:** call `thinfilm.StackReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `StackReflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `func StackReflection[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `layers` | `[]Layer[T]` | none | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `Complex[T]`. A complex number: the amplitude reflection coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layers := []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)}
  r, err := thinfilm.StackReflection(thinfilm.PolarizationS, 1.0, layers,
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  -0.1122532757 -5.676577277e-05i
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).
- **Single precision:** call `thinfilm.StackReflection[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `StackTransmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `func StackTransmission[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `layers` | `[]Layer[T]` | none | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `Complex[T]`. A complex number: the amplitude transmission coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layers := []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)}
  r, err := thinfilm.StackTransmission(thinfilm.PolarizationS, 1.0, layers,
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  0.0004862282912 +0.8059804586i
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).
- **Single precision:** call `thinfilm.StackTransmission[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `StackTransmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `func StackTransmittance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `ambient` | `T` | No unit | refractive index of the medium that the light comes from. | A finite number above 0. |
  | `layers` | `[]Layer[T]` | none | the list of layers, from the ambient side to the substrate side. | Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. |
  | `substrate` | `Complex[T]` | No unit. n is finite and above 0. k is finite and 0 or more | complex refractive index (n + i k) of the material under the layers. | see meaning |
  | `wavelength` | `T` | Same length unit as the thicknesses (for example nanometres) | wavelength of the light in vacuum. | A finite number above 0. |
  | `angle` | `T` | Radians | angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2 (90 degrees). |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The light power in the ambient is 0 or less. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  layers := []thinfilm.Layer[float64]{thinfilm.NewLayer(thinfilm.ComplexReal(1.38), 99.6)}
  r, err := thinfilm.StackTransmittance(thinfilm.PolarizationS, 1.0, layers,
  	thinfilm.ComplexReal(1.52), 550.0, 0.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9873991989
  ```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.
- **Single precision:** call `thinfilm.StackTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FresnelReflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `func FresnelReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** type `Complex[T]`. A complex number: the Fresnel amplitude reflection coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The Fresnel denominator is 0. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FresnelReflection(thinfilm.PolarizationS,
  	thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  -0.2404082058 +0i
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.
- **Single precision:** call `thinfilm.FresnelReflection[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `FresnelTransmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `func FresnelTransmission[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** type `Complex[T]`. A complex number: the Fresnel amplitude transmission coefficient. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The Fresnel denominator is 0. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.FresnelTransmission(thinfilm.PolarizationS,
  	thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  0.7595917942 +0i
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.
- **Single precision:** call `thinfilm.FresnelTransmission[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `InterfaceReflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `func InterfaceReflectance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The Fresnel denominator is 0. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.InterfaceReflectance(thinfilm.PolarizationS,
  	thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.0577961054
  ```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.
- **Single precision:** call `thinfilm.InterfaceReflectance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `InterfaceTransmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `func InterfaceTransmittance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | the way the light wave swings. | `S` or `P`. |
  | `incident` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `transmitted` | `Complex[T]` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** type `T`. A number from 0 to 1. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The Fresnel denominator is 0, or the light power in the first medium is 0 or less. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrNoValue` (`*thinfilm.NoValueError`): A result that is not a finite number. The inputs are valid but have no finite result. Change the inputs, for example the angle or the weights.
- **Example:**

  ```go
  r, err := thinfilm.InterfaceTransmittance(thinfilm.PolarizationS,
  	thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", r)
  ```

  Printed result:

  ```text
  0.9422038946
  ```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.
- **Single precision:** call `thinfilm.InterfaceTransmittance[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

### `NormalIndex`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `func NormalIndex[T Float](index Complex[T], tangentialIndex T) (Complex[T], error)`
- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `Complex[T]` | none | complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more. | see meaning |
  | `tangentialIndex` | `T` | No unit | the ambient index times the sine of the angle of incidence. | A finite number, 0 or more. |

- **Result:** type `Complex[T]`. A complex number: the index of the wave along the normal. The Go call returns the value first and an `error` second.
- **Errors:**
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): An input is outside the limits above. The `Name` field says which argument. Correct that argument to the limits in the table.
  - `ErrInvalidInput` (`*thinfilm.InvalidInputError`): The result is not finite. The `Name` field says which argument. Correct that argument to the limits in the table.
- **Example:**

  ```go
  r, err := thinfilm.NormalIndex(thinfilm.NewComplex(1.5, 0.1), 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g %+.10gi\n", r.Re, r.Im)
  ```

  Printed result:

  ```text
  1.414652965 +0.1060330722i
  ```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.
- **Single precision:** call `thinfilm.NormalIndex[float32](...)` or give `float32` values. The result has type `float32`. Go computes the sine, cosine and similar functions in `float64` and then rounds to `float32`.

Other functions of the Go package, with the same error rules: `Cielch`, `DebyeWallerReflection`, `DeltaE2000`, `DeltaE76`, `EllipsometricNsc`, `FilmExtremumWavelength`, `FilmPhaseThickness`, `FilmThicknessFromFringes`, `IdealArIndex`, `IncoherentStackAbsorptance`, `IncoherentStackReflectance`, `IncoherentStackTransmittance`, `NewLayer`, `PenetrationDepth`, `PseudoDielectricFromAngles`, `QuarterWaveArReflectance`, `RhoFromAngles`, `RoughInterfaceReflectance`, `RoughReflection`, `RoughTransmission`, `StackAbsorptionDensity`, `StackEllipsometricAngles`, `StackFluxAt`, `StackLayerAbsorptance`, `StackLayerAbsorptances`, `TirPhaseDifference`, `TirPhaseShifts`, `VCoatThicknesses`, `XyzFromCielab`. Their signatures are in the Go documentation of the package (`go doc`).

## Number types

- Every function is generic. `T` is `float64` or `float32`, or a defined type with one of these underlying types.
- A complex number is `thinfilm.Complex[T]` with the fields `Re` and `Im`. Go built-in complex types are not used. Make one with `thinfilm.NewComplex(re, im)` or `thinfilm.ComplexReal(re)`.
- A layer is `thinfilm.Layer[T]` with the fields `Index` (a complex index n + i k) and `Thickness`. Make one with `thinfilm.NewLayer(index, thickness)`. Layers run from the ambient side to the substrate side.
- The polarization is `thinfilm.PolarizationS` or `thinfilm.PolarizationP`.
- Colour values and weights are arrays `[3]T` or slices `[]T`.
- The `float32` results use `float64` for sine, cosine and similar functions, and are then rounded. The results can differ from the Rust library in the last bits.


## Release notes

See [CHANGELOG.md](CHANGELOG.md) for the Go release contents.

## Technical notes

`go/` is a pure Go port of every public function in the Rust crate. Package `thinfilm` supports `float32` and `float64` and uses the standard library only. It has no cgo dependency and is not published.

### Status

| Part | Status |
|---|---|
| 1 | done |
| 2 | done |
| 3 | done |
| 4 | done |
| 5 | done |
| 6 | done |
| 7 | done |
| 8: document and checked examples | done |
| 9: cgo package | done |

### Use

Use Go 1.24 or later. The module path is `ricemath.com/thinfilm`.
The package name is `thinfilm`. Install it from the module proxy:

```sh
go get ricemath.com/thinfilm@latest
```

See the [Go module README](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/go/README.md)
for a complete program and installation details.

Import it with:

```go
import "ricemath.com/thinfilm"
```

The example bodies below belong in a function, with `fmt` and, for the error example, `errors` imported from the standard library.

### API

The 58 optical functions return a result and an `error`, except `StackLayerAbsorptances`, which fills the caller's output slice and returns only an `error`. A nil error means success. Check the error before using a result. Function arguments follow the Rust signatures, using slices for borrowed arrays. Explicitly instantiate a generic function when its type cannot be inferred, for example `thinfilm.BrewsterAngle[float32](1, 1.5)`.

| Rust type, variant or constant | Go name | Meaning |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | Type set `~float32 \| ~float64`; also accepts defined types with these underlying types |
| `Complex<T>` | `Complex[T]` | Fields `Re`, `Im`; Go built-in complex types are not used |
| `Complex::new`, `Complex::real` | `NewComplex`, `ComplexReal` | Constructors |
| `Complex::conj`, `Complex::norm_sqr`, `Complex::abs` | `Conj`, `NormSqr`, `Abs` | Complex methods |
| `Complex::scale`, `Complex::sqrt`, `Complex::cis`, `Complex::is_finite` | `Scale`, `Sqrt`, `Cis`, `IsFinite` | Complex methods |
| `Add`, `Sub`, `Mul`, `Div`, `Neg` implementations | `Add`, `Sub`, `Mul`, `Div`, `Neg` | Explicit complex arithmetic methods |
| `Layer<T>`, `Layer::new` | `Layer[T]`, `NewLayer` | Fields `Index`, `Thickness`; construction does not validate |
| `Polarization`, `Polarization::S`, `Polarization::P` | `Polarization`, `PolarizationS`, `PolarizationP` | Electric field normal to / parallel to the incidence plane |
| `Error` | `error` | Go's built-in interface |
| `Error::InvalidInput { name, reason }` | `InvalidInputError`, `ErrInvalidInput` | Typed error and sentinel |
| `Error::NoValue { reason }` | `NoValueError`, `ErrNoValue` | Typed error and sentinel |
| Crate version | `Version` | Library version string |

Angles and phase thicknesses are in radians. Thickness, depth, roughness, penetration depth and wavelength share a caller-chosen length unit. Refractive indices, tangential indices, amplitudes, reflectance, transmittance and absorptance are dimensionless. Absorption density is per caller length unit. The incident medium is lossless; passive complex indices use `n + i*k`, with `n > 0` and `k >= 0`. Layers run from ambient to substrate. Layer positions are zero-based; layer errors name `layers`.

Colour weights and index data are caller inputs. `Tristimulus` returns relative XYZ with Y = 100 for a perfect reflector; `Chromaticity` returns dimensionless [x, y]. Lab, LCh and colour differences use CIELAB coordinates (hue in radians). `BraggBandwidth` is a fractional width in design-wavelength / wavelength.

| Rust function | Go function |
|---|---|
| `brewster_angle` | `BrewsterAngle` |
| `critical_angle` | `CriticalAngle` |
| `refraction_angle` | `RefractionAngle` |
| `tir_phase_shifts` | `TirPhaseShifts` |
| `tir_phase_difference` | `TirPhaseDifference` |
| `penetration_depth` | `PenetrationDepth` |
| `tristimulus` | `Tristimulus` |
| `chromaticity` | `Chromaticity` |
| `cielab` | `Cielab` |
| `xyz_from_cielab` | `XyzFromCielab` |
| `cielch` | `Cielch` |
| `delta_e76` | `DeltaE76` |
| `delta_e2000` | `DeltaE2000` |
| `ellipsometric_angles` | `EllipsometricAngles` |
| `pseudo_dielectric` | `PseudoDielectric` |
| `stack_ellipsometric_angles` | `StackEllipsometricAngles` |
| `rho_from_angles` | `RhoFromAngles` |
| `ellipsometric_nsc` | `EllipsometricNsc` |
| `pseudo_dielectric_from_angles` | `PseudoDielectricFromAngles` |
| `film_reflection` | `FilmReflection` |
| `film_transmission` | `FilmTransmission` |
| `film_reflectance` | `FilmReflectance` |
| `film_transmittance` | `FilmTransmittance` |
| `film_phase_thickness` | `FilmPhaseThickness` |
| `film_extremum_wavelength` | `FilmExtremumWavelength` |
| `film_thickness_from_fringes` | `FilmThicknessFromFringes` |
| `internal_transmittance` | `InternalTransmittance` |
| `cascade_reflectance` | `CascadeReflectance` |
| `cascade_transmittance` | `CascadeTransmittance` |
| `slab_reflectance` | `SlabReflectance` |
| `slab_transmittance` | `SlabTransmittance` |
| `incoherent_stack_reflectance` | `IncoherentStackReflectance` |
| `incoherent_stack_transmittance` | `IncoherentStackTransmittance` |
| `incoherent_stack_absorptance` | `IncoherentStackAbsorptance` |
| `normal_index` | `NormalIndex` |
| `fresnel_reflection` | `FresnelReflection` |
| `fresnel_transmission` | `FresnelTransmission` |
| `interface_reflectance` | `InterfaceReflectance` |
| `interface_transmittance` | `InterfaceTransmittance` |
| `rough_reflection` | `RoughReflection` |
| `debye_waller_reflection` | `DebyeWallerReflection` |
| `rough_transmission` | `RoughTransmission` |
| `rough_interface_reflectance` | `RoughInterfaceReflectance` |
| `quarter_wave_thickness` | `QuarterWaveThickness` |
| `bragg_reflectance` | `BraggReflectance` |
| `ideal_ar_index` | `IdealArIndex` |
| `quarter_wave_ar_reflectance` | `QuarterWaveArReflectance` |
| `v_coat_thicknesses` | `VCoatThicknesses` |
| `bragg_bandwidth` | `BraggBandwidth` |
| `stack_reflection` | `StackReflection` |
| `stack_transmission` | `StackTransmission` |
| `stack_reflectance` | `StackReflectance` |
| `stack_transmittance` | `StackTransmittance` |
| `stack_absorptance` | `StackAbsorptance` |
| `stack_layer_absorptance` | `StackLayerAbsorptance` |
| `stack_layer_absorptances` | `StackLayerAbsorptances` |
| `stack_flux_at` | `StackFluxAt` |
| `stack_absorption_density` | `StackAbsorptionDensity` |

### Errors

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use `errors.Is(err, thinfilm.ErrInvalidInput)` or `errors.Is(err, thinfilm.ErrNoValue)` to classify errors, including wrapped errors. Use `errors.As` with a `*thinfilm.InvalidInputError` or `*thinfilm.NoValueError` variable to read details. `InvalidInputError` has `Name` and `Reason`; `NoValueError` has `Reason`. Both implement `error` and an `Is(error) bool` method. The marked example below shows both checks.

The error text formats match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

Inputs are checked in argument order. The first invalid argument supplies the name; names use the Rust snake_case spelling. Valid inputs can still have no finite result, for example a nonconvergent reflection series. Reason text is provided by the particular check; use the sentinels and typed fields to handle errors rather than parsing strings.

### Results and bits

Go functions take the steps of the Rust code. Go's `math` transcendental functions are not the Rust `libm` algorithms, and the Go port computes the `float32` transcendental operations in `float64` before converting back. Results can differ in the last bits: Go results are not bit-identical to Rust.

The Go fixture tests hold every tested result within the tolerance of its fixture row, using the same bounds as the Rust tests. The oracle bound is `abs(result - oracle) <= k * eps * scale`, with `eps = 2^-52` for `float64` and `eps = 2^-23` for `float32`. Each row supplies `k` and `scale`; the independent textbook route is checked where the fixture supplies it.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product so an architecture cannot fuse it with the sum into an FMA (fused multiply-add). This preserves the intended sequence of rounding steps.

### Tests

Tests replay the generated files in `tests/fixtures/`: `values.tsv`, `values_f32.tsv`. They also replay the `tests/data/` tables `rough`, `tir`, `ar_design`, `color2`, `inc_stack`, `layer_abs`, `profile` and `ellips2`, each with `.tsv` and `_f32.tsv` variants. The generator sources and manifest remain the reference for fixture values. Property tests cover limiting cases and error handling in both precisions. `TestEveryRustFunctionHasAGoFunction` checks all 58 Rust functions against the Go port map. `TestDocsGoNamesEveryFunction` uses that map to check this document. `TestDocsGoHoldsTheExample` checks the marked code blocks and expected output, and verifies that changing an output line reports the document line number.

Run the repository gate from the root:

```sh
tools/gate.sh
```

The Go steps use the following commands (from the root unless `cd go` is shown). Optional tools run when installed; the race detector requires a C compiler. The gate disables network module lookup with `GOPROXY=off` and uses the local Go toolchain. The library has no `require` directive and no `go.sum`.

```sh
gofumpt -l go
goimports -l go
(cd go && go build ./... && go vet ./...)
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...) # reads go/.golangci.yml
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The last target checks big-endian support. Cross builds check compilation; they do not execute tests on those targets. Without a C compiler the gate uses `CGO_ENABLED=0 go test -count=1 ./...` and the same benchmark command without cgo. A successful full gate ends with `GATE GREEN`.

### Example

These bodies are copied from the marked regions of `go/example_test.go`. The four successful examples use the first good row for their function in `tests/fixtures/values.tsv`; the error example uses the first `normal_index` `InvalidInput:index` row. Numbers print to 10 significant digits.

```go
angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("Brewster angle: %.10g rad\n", angle)
```

```go
_, err := thinfilm.NormalIndex(thinfilm.ComplexReal(0.0), 0.5)
fmt.Printf("Invalid input: %t\n", errors.Is(err, thinfilm.ErrInvalidInput))
var detail *thinfilm.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("Error: %v\n", err)
```

<!-- expected output of go/example_test.go -->

```text
Brewster angle: 0.9827937232 rad
Invalid input: true
Argument: index; reason: must be greater than 0
Error: invalid input index: must be greater than 0
```

### cgo package

The optional package `thinfilmcgo` returns Rust results through the C library.
Build the static library from the repository root before building Go code:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

Import the package with:

```go
import thinfilmcgo "ricemath.com/thinfilm/cgo"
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
