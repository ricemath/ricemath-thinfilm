# ricemath-thinfilm for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour from your own
spectral weights. This page is for Visual Basic (VB.NET) on .NET 10 or later.
Visual Basic uses the .NET assembly `RiceMath.Thinfilm` of the [C# and .NET page](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md);
there is no second package. VBA in Office is not covered: for Excel, see the
[Excel page](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md).

Source and releases: https://github.com/ricemath/ricemath-thinfilm/tree/main/vb

## Install

Build the C library with Cargo, then add a project reference to the C# assembly
and set the variable `RICEMATH_THINFILM_LIB` to the full path of the C library.
The file name of the C library is `libricemath_thinfilm_capi.so` on Linux,
`libricemath_thinfilm_capi.dylib` on macOS or `ricemath_thinfilm_capi.dll` on Windows.
From the source directory:

```sh
cargo build --release -p ricemath-thinfilm-capi
export RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
```

In the project file of your program (`.vbproj`), add the reference. Give the path of
`csharp/src/RiceMath.Thinfilm.csproj` from your project folder:

```xml
<ItemGroup>
  <ProjectReference Include="../csharp/src/RiceMath.Thinfilm.csproj" />
</ItemGroup>
```

If the C library is not found, the error message names the variable
`RICEMATH_THINFILM_LIB` and the expected file name.

## Example

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Thinfilm

Namespace Examples
    Public Module Example
        Public Sub Main()
            Dim reflected As Double = Thinfilm.InterfaceReflectance(
                Polarization.S, New Complex(1.0, 0.0), New Complex(1.5, 0.0), 0.0)
            Console.WriteLine("Reflectance: " & reflected.ToString("F6", CultureInfo.InvariantCulture))
            Try
                Thinfilm.BrewsterAngle(-1.0, 1.5)
            Catch failure As ThinfilmException
                Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field)
            End Try
        End Sub
    End Module
End Namespace
```

Output:

```text
Reflectance: 0.040000
InvalidInput: incident
```

## Inputs and errors

Add `Imports RiceMath.Thinfilm`. The methods are shared members of `Thinfilm`.
Use `Polarization.S` or `Polarization.P` for polarization. Use `New Complex(re, im)`
for a complex index and `New Layer(index, thickness)` for one layer. Indices have no unit.
Passive media have a positive real part and a nonnegative imaginary part.
All angles are radians from the normal. Thickness, depth, roughness and wavelength
share one length unit of your choice. Each numerical method also has a `Single` form
that takes `ComplexF32` and `LayerF32`. Calls may run on many threads.

A rejected input throws `ThinfilmException`. Catch it as the example shows.
`Kind` is `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`,
`BadCorrelation` or `Unavailable`. `Field` names the argument and `Reason` explains the
failure. `ArgumentPosition`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`
have a value only when the library gives one. Test them with `HasValue`. The program does not stop.

## Numbers with an uncertainty

You can pass a measured number, a value and its standard deviation, to a method of the same name.
Use `New Measured(value, stdDev)` for each real input, in the order of the plain call, and
`Measured.Exact(x)` for an exact input. The result is an `UncertainResult` (an array of them when
the function has more than one output). Read `Value`, `StdDev`, `Gradient`, `Warnings`,
`IsAvailable` and `Reason`:

```vb
Dim measured As UncertainResult = Thinfilm.BrewsterAngle(
    New Measured(1.0, 0.001), New Measured(1.5, 0.001))
Console.WriteLine(measured.Value & " +/- " & measured.StdDev)
Console.WriteLine(measured.Warnings.Count)
```

A warning (`near_limit`) means that the value plus or minus 2 standard deviations of an input
leaves its range. You get the full result and the warning, which names the input. A standard
deviation that is negative, infinite or not a number throws with `Kind` `BadStdDev` and
`Field` `std_dev`. If a result is next to a place where the formula changes, `IsAvailable`
is false, and reading `Value` throws with `Kind` `Unavailable`. For inputs that are not
independent, call the method with the ending `Propagate`, for example `BrewsterAnglePropagate`.
See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Each function is a shared method of `Thinfilm`. The signatures below show the double form. Use
`Single`, `ComplexF32` and `LayerF32` for the single form. The table has one line for each
function. The same functions are on the [C# and .NET page](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md).

| Function | What it does |
| --- | --- |
| `NormalIndex` | Tells you how fast a light wave moves toward a boundary in a material, at a given angle. |
| `FresnelReflection` | Tells you the size and phase of the reflected wave at one boundary. |
| `FresnelTransmission` | Tells you the size and phase of the wave that crosses one boundary. |
| `InterfaceReflectance` | Tells you how much of the light one boundary reflects. |
| `InterfaceTransmittance` | Tells you how much of the light goes through one boundary. |
| `BrewsterAngle` | Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. |
| `CriticalAngle` | Tells you at which angle the light stays fully inside a dense material and does not come out. |
| `RefractionAngle` | Tells you in which direction the light goes after it crosses a boundary. |
| `FilmReflection` | Tells you the size and phase of the reflected light wave from one film on a substrate. |
| `FilmTransmission` | Tells you the size and phase of the light wave that goes through one film into the substrate. |
| `FilmReflectance` | Tells you how much of the light one film reflects. |
| `FilmTransmittance` | Tells you how much of the light goes through one film into the substrate. |
| `InternalTransmittance` | Tells you what share of the light power crosses a layer once, with no boundary loss. |
| `CascadeReflectance` | Tells you the total reflection of a thick layer when you know the values of its two surfaces. |
| `CascadeTransmittance` | Tells you the total light that goes through a thick layer when you know the values of its two surfaces. |
| `SlabReflectance` | Tells you how much light a thick plate reflects, with no fringes. |
| `SlabTransmittance` | Tells you how much light goes through a thick plate, with no fringes. |
| `PseudoDielectric` | Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. |
| `QuarterWaveThickness` | Tells you how thick a layer must be for a quarter-wave coating at your wavelength. |
| `BraggReflectance` | Tells you how much light a quarter-wave mirror reflects at its design wavelength. |
| `BraggBandwidth` | Tells you how wide the band of high reflection of a quarter-wave mirror is. |
| `EllipsometricAngles` | Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. |
| `Chromaticity` | Tells you the colour of a light apart from its brightness. |
| `Cielab` | Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. |
| `StackReflection` | Tells you the size and phase of the reflected light wave from a stack of layers. |
| `StackTransmission` | Tells you the size and phase of the light wave that goes through a stack of layers. |
| `StackReflectance` | Tells you how much of the light a stack of layers reflects. |
| `StackTransmittance` | Tells you how much of the light goes through a stack of layers. |
| `StackAbsorptance` | Tells you how much of the light the layers absorb. |
| `Tristimulus` | Tells you the three colour values (X, Y and Z) of a film from its spectrum. |
| `IdealArIndex` | Tells you the best refractive index for a one-layer anti-reflection coating. |
| `QuarterWaveArReflectance` | Tells you how much light a one-layer quarter-wave coating still reflects at its design wavelength. |
| `VCoatThicknesses` | Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that reflects nothing at one wavelength. |
| `RhoFromAngles` | Tells you the complex ratio of the P and S reflection from the angles psi and delta. |
| `EllipsometricNsc` | Tells you three numbers (N, S and C) that you can compute from psi and delta. |
| `PseudoDielectricFromAngles` | Tells you the pseudo dielectric function straight from the angles psi and delta. |
| `IncoherentStackReflectance` | Tells you what share of the light a stack of thick layers reflects, when you add power and not waves. |
| `IncoherentStackTransmittance` | Tells you what share of the light goes through a stack of thick layers, when you add power and not waves. |
| `IncoherentStackAbsorptance` | Tells you what share of the light a stack of thick layers absorbs. |
| `StackLayerAbsorptance` | Tells you what share of the light one chosen layer of a stack absorbs. |
| `StackFluxAt` | Tells you how much light power flows at one depth inside one layer of a stack. |
| `StackAbsorptionDensity` | Tells you how much light power flows at one depth inside one layer of a stack. |
| `StackLayerAbsorptances` | Tells you what share of the light each layer of a stack absorbs. |
| `StackEllipsometricAngles` | Tells you the ellipsometer angles psi and delta of a whole stack of layers. |
| `TirPhaseShifts` | Tells you how much the phase of the light jumps when it is totally reflected inside a dense material. |
| `TirPhaseDifference` | Tells you the difference between the phase jumps of the two polarizations in total internal reflection. |
| `PenetrationDepth` | Tells you how deep the light reaches into the second material when it is totally reflected. |
| `XyzFromCielab` | Tells you the X, Y and Z colour values that belong to a CIELAB colour. |
| `Cielch` | Tells you a CIELAB colour as lightness, colour strength (chroma) and hue angle. |
| `DeltaE76` | Tells you how far apart two colours are, with the simple 1976 formula. |
| `DeltaE2000` | Tells you how far apart two colours are, with the CIEDE2000 formula that follows the eye more closely. |
| `RoughReflection` | Tells you the size and phase of the light that a rough boundary reflects. |
| `DebyeWallerReflection` | Tells you the size and phase of the light that a rough boundary reflects, with the simpler roughness model. |
| `RoughTransmission` | Tells you the size and phase of the light that goes through a rough boundary. |
| `RoughInterfaceReflectance` | Tells you what share of the light power a rough boundary reflects. |
| `FilmPhaseThickness` | Tells you how far the light wave turns while it crosses the film. |
| `FilmExtremumWavelength` | Tells you at which wavelength a film has a peak or a dip of reflection. |
| `FilmThicknessFromFringes` | Tells you the thickness of a film from two neighbouring interference fringes in a measured spectrum. |
| `Version` | Gives the version of the C library. |
| `ErrorKind` | Code 0 gives `OK`. |
| `ErrorKindName` | The input has no unit. |

### NormalIndex

`Function NormalIndex(index As Complex, tangentialIndex As Double) As Complex`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

### FresnelReflection

`Function FresnelReflection(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double) As Complex`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### FresnelTransmission

`Function FresnelTransmission(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double) As Complex`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### InterfaceReflectance

`Function InterfaceReflectance(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double) As Double`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### InterfaceTransmittance

`Function InterfaceTransmittance(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double) As Double`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

### BrewsterAngle

`Function BrewsterAngle(incident As Double, transmitted As Double) As Double`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### CriticalAngle

`Function CriticalAngle(incident As Double, transmitted As Double) As Double`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

### RefractionAngle

`Function RefractionAngle(incident As Double, transmitted As Double, angle As Double) As Double`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

### FilmReflection

`Function FilmReflection(polarization As Polarization, ambient As Double, film As Layer, substrate As Complex, wavelength As Double, angle As Double) As Complex`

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

### FilmTransmission

`Function FilmTransmission(polarization As Polarization, ambient As Double, film As Layer, substrate As Complex, wavelength As Double, angle As Double) As Complex`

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

### FilmReflectance

`Function FilmReflectance(polarization As Polarization, ambient As Double, film As Layer, substrate As Complex, wavelength As Double, angle As Double) As Double`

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

### FilmTransmittance

`Function FilmTransmittance(polarization As Polarization, ambient As Double, film As Layer, substrate As Complex, wavelength As Double, angle As Double) As Double`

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

### InternalTransmittance

`Function InternalTransmittance(layer As Layer, tangentialIndex As Double, wavelength As Double) As Double`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### CascadeReflectance

`Function CascadeReflectance(frontReflectance As Double, frontTransmittance As Double, frontReflectanceBack As Double, frontTransmittanceBack As Double, backReflectance As Double, internalTransmittance As Double) As Double`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `frontReflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.
- `frontTransmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `frontReflectanceBack`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `frontTransmittanceBack`: transmittance of the front surface from inside. A finite number from 0 to 1.
- `backReflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total reflectance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### CascadeTransmittance

`Function CascadeTransmittance(frontTransmittance As Double, frontReflectanceBack As Double, backReflectance As Double, backTransmittance As Double, internalTransmittance As Double) As Double`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `frontTransmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `frontReflectanceBack`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `backReflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `backTransmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### SlabReflectance

`Function SlabReflectance(polarization As Polarization, ambient As Double, slab As Layer, exit As Double, wavelength As Double, angle As Double) As Double`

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

### SlabTransmittance

`Function SlabTransmittance(polarization As Polarization, ambient As Double, slab As Layer, exit As Double, wavelength As Double, angle As Double) As Double`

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

### PseudoDielectric

`Function PseudoDielectric(rP As Complex, rS As Complex, ambient As Double, angle As Double) As Complex`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `rP`: complex reflection coefficient for P light. Finite parts.
- `rS`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

### QuarterWaveThickness

`Function QuarterWaveThickness(index As Double, wavelength As Double, tangentialIndex As Double) As Double`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

### BraggReflectance

`Function BraggReflectance(high As Double, low As Double, pairs As UInteger, ambient As Double, substrate As Double) As Double`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### BraggBandwidth

`Function BraggBandwidth(high As Double, low As Double) As Double`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**It fails when:** An input is outside the limits above. A result that is not a finite number.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### EllipsometricAngles

`Function EllipsometricAngles(rP As Complex, rS As Complex) As Double()`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `rP`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `rS`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

### Chromaticity

`Function Chromaticity(xyz As Double()) As Double()`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

### Cielab

`Function Cielab(xyz As Double(), white As Double()) As Double()`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

### StackReflection

`Function StackReflection(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Complex`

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

### StackTransmission

`Function StackTransmission(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Complex`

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

### StackReflectance

`Function StackReflectance(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Double`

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

### StackTransmittance

`Function StackTransmittance(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Double`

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

### StackAbsorptance

`Function StackAbsorptance(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Double`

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

### Tristimulus

`Function Tristimulus(spectrum As Double(), xWeights As Double(), yWeights As Double(), zWeights As Double()) As Double()`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `xWeights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `yWeights`: the same for Y.
- `zWeights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

### IdealArIndex

`Function IdealArIndex(ambient As Double, substrate As Double) As Double`

**In plain words:** Tells you the best refractive index for a one-layer anti-reflection coating. You need it to pick a coating material.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double`: the ideal refractive index of a single film.

### QuarterWaveArReflectance

`Function QuarterWaveArReflectance(ambient As Double, film As Double, substrate As Double) As Double`

**In plain words:** Tells you how much light a one-layer quarter-wave coating still reflects at its design wavelength. You need it to check an anti-reflection coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: Refractive index of the film. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double` from 0 to 1: the reflectance at the design wavelength.

### VCoatThicknesses

`Function VCoatThicknesses(ambient As Double, outer As Double, inner As Double, substrate As Double, wavelength As Double) As Double()`

**In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that reflects nothing at one wavelength. You need it to design that coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `outer`: Refractive index of the outer layer. Unit: none. Finite and above 0.
- `inner`: Refractive index of the inner layer. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** An array of two `double`: the thickness of the outer layer and of the inner layer, in the length unit of `wavelength`.

### RhoFromAngles

`Function RhoFromAngles(psi As Double, delta As Double) As Complex`

**In plain words:** Tells you the complex ratio of the P and S reflection from the angles psi and delta. You need it to go from a measurement back to the reflection values.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** `Complex`: the ratio rho of the P and S reflection coefficients.

### EllipsometricNsc

`Function EllipsometricNsc(psi As Double, delta As Double) As Double()`

**In plain words:** Tells you three numbers (N, S and C) that you can compute from psi and delta. You need them to look at an ellipsometer measurement in a form that has no phase jump.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** An array of three `double`: the values N, S and C.

### PseudoDielectricFromAngles

`Function PseudoDielectricFromAngles(psi As Double, delta As Double, ambient As Double, angle As Double) As Complex`

**In plain words:** Tells you the pseudo dielectric function straight from the angles psi and delta. You need it for a quick check of a measurement.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the pseudo dielectric function.

### IncoherentStackReflectance

`Function IncoherentStackReflectance(polarization As Polarization, ambient As Double, layers As Layer(), exit As Double, wavelength As Double, angle As Double) As Double`

**In plain words:** Tells you what share of the light a stack of thick layers reflects, when you add power and not waves. You need it for glass plates and wafers in broad-band light.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that is reflected.

### IncoherentStackTransmittance

`Function IncoherentStackTransmittance(polarization As Polarization, ambient As Double, layers As Layer(), exit As Double, wavelength As Double, angle As Double) As Double`

**In plain words:** Tells you what share of the light goes through a stack of thick layers, when you add power and not waves. You need it for glass plates and wafers in broad-band light.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that goes through.

### IncoherentStackAbsorptance

`Function IncoherentStackAbsorptance(polarization As Polarization, ambient As Double, layers As Layer(), exit As Double, wavelength As Double, angle As Double) As Double`

**In plain words:** Tells you what share of the light a stack of thick layers absorbs. You need it to find how much light a plate takes in.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `exit`: Refractive index of the medium behind the layers. Unit: none. Finite and above 0.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double` from 0 to 1: the share of power that the stack absorbs.

### StackLayerAbsorptance

`Function StackLayerAbsorptance(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double, layer As ULong) As Double`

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

### StackFluxAt

`Function StackFluxAt(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double, layer As ULong, depth As Double) As Double`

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

### StackAbsorptionDensity

`Function StackAbsorptionDensity(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double, layer As ULong, depth As Double) As Double`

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

### StackLayerAbsorptances

`Function StackLayerAbsorptances(polarization As Polarization, ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Double`

**In plain words:** Tells you what share of the light each layer of a stack absorbs. You need it to see the energy balance of the whole stack.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** A `double[]`: one absorptance for each layer, in the order of `layers`.

### StackEllipsometricAngles

`Function StackEllipsometricAngles(ambient As Double, layers As Layer(), substrate As Complex, wavelength As Double, angle As Double) As Double`

**In plain words:** Tells you the ellipsometer angles psi and delta of a whole stack of layers. You need it to compare a stack model with a measurement.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** An array `(psi, delta)` of two `double`, in radians.

### TirPhaseShifts

`Function TirPhaseShifts(incident As Double, transmitted As Double, angle As Double) As Double()`

**In plain words:** Tells you how much the phase of the light jumps when it is totally reflected inside a dense material. You need it to design prisms and polarization optics.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** A `PhaseShifts` with the phase shift of S light and of P light, in radians.

### TirPhaseDifference

`Function TirPhaseDifference(incident As Double, transmitted As Double, angle As Double) As Double`

**In plain words:** Tells you the difference between the phase jumps of the two polarizations in total internal reflection. You need it to design a Fresnel rhomb.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double`, radians: the P phase shift minus the S phase shift.

### PenetrationDepth

`Function PenetrationDepth(incident As Double, transmitted As Double, angle As Double, wavelength As Double) As Double`

**In plain words:** Tells you how deep the light reaches into the second material when it is totally reflected. You need it for sensors that use the light that leaks out of a prism.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of `wavelength`: the depth where the wave field falls to 1/e.

### XyzFromCielab

`Function XyzFromCielab(lab As Double(), white As Double()) As Double()`

**In plain words:** Tells you the X, Y and Z colour values that belong to a CIELAB colour. You need it to go back from CIELAB to XYZ.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.
- `white`: The white point `[Xn, Yn, Zn]` that you supply. Unit: none. Three finite numbers above 0.

**Result:** `double[]`: the colour values.

### Cielch

`Function Cielch(lab As Double()) As Double()`

**In plain words:** Tells you a CIELAB colour as lightness, colour strength (chroma) and hue angle. You need it to talk about a colour in the way that people see it.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `LCh`: lightness, chroma and hue.

### DeltaE76

`Function DeltaE76(lab1 As Double(), lab2 As Double()) As Double`

**In plain words:** Tells you how far apart two colours are, with the simple 1976 formula. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### DeltaE2000

`Function DeltaE2000(lab1 As Double(), lab2 As Double()) As Double`

**In plain words:** Tells you how far apart two colours are, with the CIEDE2000 formula that follows the eye more closely. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### RoughReflection

`Function RoughReflection(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double, wavelength As Double, roughness As Double) As Complex`

**In plain words:** Tells you the size and phase of the light that a rough boundary reflects. You need it when a surface is not perfectly smooth.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.

### DebyeWallerReflection

`Function DebyeWallerReflection(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double, wavelength As Double, roughness As Double) As Complex`

**In plain words:** Tells you the size and phase of the light that a rough boundary reflects, with the simpler roughness model. You need it for a quick estimate.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.

### RoughTransmission

`Function RoughTransmission(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double, wavelength As Double, roughness As Double) As Complex`

**In plain words:** Tells you the size and phase of the light that goes through a rough boundary. You need it when a surface is not perfectly smooth.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `Complex`: the amplitude transmission coefficient of the rough boundary.

### RoughInterfaceReflectance

`Function RoughInterfaceReflectance(polarization As Polarization, incident As Complex, transmitted As Complex, tangentialIndex As Double, wavelength As Double, roughness As Double) As Double`

**In plain words:** Tells you what share of the light power a rough boundary reflects. You need it to see how roughness changes the reflection.

**Inputs:**

- `polarization`: The way the light wave swings: `Thinfilm.S` or `Thinfilm.P` (or the integer 0 or 1). Unit: none. S or P.
- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `tangentialIndex`: The ambient index times the sine of the angle of incidence. Unit: none. Finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `roughness`: Root-mean-square height of the rough surface. Use the same unit as the wavelength. Unit: length unit you choose. Finite, 0 or more.

**Result:** `double` from 0 to 1: the share of power that the rough boundary reflects.

### FilmPhaseThickness

`Function FilmPhaseThickness(ambient As Double, film As Layer, wavelength As Double, angle As Double) As Complex`

**In plain words:** Tells you how far the light wave turns while it crosses the film. You need it to know where the fringes of the film are.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: The film: a `Layer`. Unit: none; length unit. Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the phase change of the light across the film, in radians (the imaginary part comes from absorption).

### FilmExtremumWavelength

`Function FilmExtremumWavelength(ambient As Double, filmIndex As Double, thickness As Double, angle As Double, order As Double) As Double`

**In plain words:** Tells you at which wavelength a film has a peak or a dip of reflection. You need it to place a filter at the wavelength that you want.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `thickness`: Thickness of the film. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `order`: Order of the fringe (a whole or half number). Unit: none. Finite and above 0.

**Result:** `double`, in the length unit of `thickness`: the wavelength of the extremum of that order.

### FilmThicknessFromFringes

`Function FilmThicknessFromFringes(ambient As Double, filmIndex As Double, angle As Double, wavelength1 As Double, wavelength2 As Double) As Double`

**In plain words:** Tells you the thickness of a film from two neighbouring interference fringes in a measured spectrum. You need it to measure a film without touching it.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength1`: First wavelength. Unit: length unit you choose. Finite and above 0.
- `wavelength2`: Wavelength of the neighbouring fringe. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of the wavelengths: the film thickness.

### Version

`Function Version() As String`

### ErrorKind

`Function ErrorKind(code As Integer) As ThinfilmErrorKind`
Code 0 gives `OK`. An unknown kind gives `UNKNOWN_ERROR`.

### ErrorKindName

`Function ErrorKindName(code As Integer) As String`
The input has no unit. The string is copied into .NET memory.

Not in this language: batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch. These Rust batch helpers have no C export; use a Visual Basic loop over the scalar methods.

## Release notes

### 0.1.2

Visual Basic example, tests and page. Visual Basic uses the C# assembly `RiceMath.Thinfilm`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
