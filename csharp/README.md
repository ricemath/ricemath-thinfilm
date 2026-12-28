# ricemath-thinfilm for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour from your own
spectral weights. Use .NET 10 or later. No third-party package is needed.

Source and releases: https://github.com/ricemath/ricemath-thinfilm/tree/main/csharp

## Install

The package is not on NuGet yet. Until then, build it from the source. Build the C library
for your platform with Cargo, then the assembly. The file name of the C library is
`libricemath_thinfilm_capi.so` on Linux, `libricemath_thinfilm_capi.dylib` on macOS or
`ricemath_thinfilm_capi.dll` on Windows. From the source directory:

```sh
cargo build --release -p ricemath-thinfilm-capi
dotnet build csharp/src/RiceMath.Thinfilm.csproj -c Release
dotnet add reference csharp/src/RiceMath.Thinfilm.csproj
export RICEMATH_THINFILM_LIB="$PWD/target/release/libricemath_thinfilm_capi.so"
```

Run `dotnet add reference` in the folder of your own project and give the path of the
project file from there. Set the environment variable `RICEMATH_THINFILM_LIB` to the full
path of the C library. The loader tries these locations in order:

1. The file named by the environment variable `RICEMATH_THINFILM_LIB`.
2. The library in `runtimes/<rid>/native/` or next to the assembly (the NuGet package puts it there).
3. The system library search path.

If none works, the error message names the variable `RICEMATH_THINFILM_LIB` and the
expected file name.

The script `csharp/pack.sh` builds the package into `target/csharp/pkg`, checks it and runs
the replay of the test data against it from that local folder. The workflow `nuget.yml` builds the
files of all platforms and keeps the package as an artifact; it publishes nothing.
When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Thinfilm
```

The package will have no dependency and will hold the C library `ricemath_thinfilm_capi` in
`runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64,
osx-arm64 and win-x64. It will have no library for win-arm64, because no release
workflow builds that platform. On win-arm64, build the C library yourself and set
`RICEMATH_THINFILM_LIB`.

## Example

```csharp
using System;
using System.Globalization;
using RiceMath.Thinfilm;

namespace Examples;

public static class Example
{
    public static void Main()
    {
        double reflected = Thinfilm.InterfaceReflectance(
            Polarization.S, new Complex(1.0, 0.0), new Complex(1.5, 0.0), 0.0);
        Console.WriteLine("Reflectance: " + reflected.ToString("F6", CultureInfo.InvariantCulture));
        try
        {
            Thinfilm.BrewsterAngle(-1.0, 1.5);
        }
        catch (ThinfilmException error)
        {
            Console.WriteLine(error.Kind + ": " + error.Field);
        }
    }
}
```

Output:

```text
Reflectance: 0.040000
InvalidInput: incident
```

### Example in F#

```fsharp
open System
open RiceMath.Thinfilm

let reflected =
    Thinfilm.InterfaceReflectance(Polarization.S, Complex(1.0, 0.0), Complex(1.5, 0.0), 0.0)
printfn "Reflectance: %.6f" reflected
try
    Thinfilm.BrewsterAngle(-1.0, 1.5) |> ignore
with :? ThinfilmException as error ->
    printfn "%A: %s" error.Kind error.Field
```

### Example in Visual Basic

```vb
Imports System
Imports RiceMath.Thinfilm

Module Example
    Sub Main()
        Dim reflected As Double = Thinfilm.InterfaceReflectance(
            Polarization.S, New Complex(1.0, 0.0), New Complex(1.5, 0.0), 0.0)
        Console.WriteLine("Reflectance: " & reflected.ToString("F6", Globalization.CultureInfo.InvariantCulture))
        Try
            Thinfilm.BrewsterAngle(-1.0, 1.5)
        Catch error As ThinfilmException
            Console.WriteLine(error.Kind.ToString() & ": " & error.Field)
        End Try
    End Sub
End Module
```

## Inputs and errors

Import the namespace `RiceMath.Thinfilm`. Methods are static members of `Thinfilm`.
Use `Polarization.S` or `Polarization.P` for polarization. Use `new Complex(re, im)`
for a complex index and `new Layer(index, thickness)` for one layer. Indices have no unit.
Passive media have a positive real part and a nonnegative imaginary part.
The ambient is lossless. All angles are radians from the normal.
Thickness, depth, roughness and wavelength share one length unit of your choice.

Each numerical method has a `double` form and a `float` form. The float form takes
`ComplexF32`, `LayerF32` and `ReadOnlySpan<float>` where applicable. The double form takes
`ReadOnlySpan<double>` for a slice. Complex and layer results are `readonly record struct`
values. Other results are scalars or fresh arrays. Calls may run on multiple threads.

A failure of the library throws `ThinfilmException`. The example shows how to catch one.
`Kind` is `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` or `Unavailable`.
`Field` names the argument and `Reason` explains the failure. `ArgumentPosition`,
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are set when the
library gives them, and are null otherwise. A method never returns a numeric status code.
The process does not stop on a rejected input.

Fixed colour vectors must contain exactly three values. Spectra and all three
weight arrays must have equal lengths. Stacks have at most 64 layers, ambient first.
Pair counts range from 0 to 4294967295.

## Numbers with an uncertainty

You can pass a measured number, a value and its standard deviation, to a method of the same name.
Use `Measured(value, stdDev)` for each real input, in the order of the plain call, and `Measured.Exact(x)`
for an exact input. A complex input is a `MeasuredComplex` and a layer is a `MeasuredLayer`.
The result is an `UncertainResult` (an array of them when the function has more than one output) with
`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable` and `Reason`. Plain calls do not change: they have
the same signature, the same result bits and the same errors. The plain and the uncertain call side by side:

```csharp
using System;
using System.Globalization;
using RiceMath.Thinfilm;

namespace Examples;

public static class ExampleUncertain
{
    public static void Main()
    {
        double plain = Thinfilm.BrewsterAngle(1.0, 1.5);
        Console.WriteLine("Plain: " + plain.ToString("F6", CultureInfo.InvariantCulture));
        UncertainResult measured = Thinfilm.BrewsterAngle(new Measured(1.0, 0.001), new Measured(1.5, 0.001));
        Console.WriteLine("Uncertain: " + measured.Value.ToString("F6", CultureInfo.InvariantCulture)
            + " +/- " + measured.StdDev.ToString("F6", CultureInfo.InvariantCulture));
        UncertainResult near = Thinfilm.BrewsterAngle(new Measured(1.0, 0.6), Measured.Exact(1.5));
        Console.WriteLine("Warnings: " + near.Warnings.Count);
    }
}
```

The output is:

```text
Plain: 0.982794
Uncertain: 0.982794 +/- 0.000555
Warnings: 1
```

A warning (`near_limit`) means that the value plus or minus 2 standard deviations of an input leaves its range.
You get the full result and the warning, which names the input. `ToString` shows it after the value and the standard deviation, in square brackets. A nominal value outside its range is an error,
as in the plain call. If a result is next to a place where the formula changes, a jump makes that output
unavailable: `IsAvailable` is false, and reading `Value`, `StdDev` or `Gradient` throws `ThinfilmException`
with `Kind` `Unavailable` and the reason. A standard deviation that is negative, infinite or not a number
throws with `Kind` `BadStdDev` and `Field` `std_dev`. For inputs that are not independent, call the method with the
ending `Propagate` (for example `BrewsterAnglePropagate`): it takes spans of values and standard deviations
and a correlation matrix (row-major, or an empty span for independent inputs).
See [Numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

## Functions

The signatures show the double form. Use `float`, `ComplexF32` and `LayerF32` for the
single form. Slice lengths are inferred from the spans. Ellipsometry returns psi and delta;
phase shifts return s and p. Layer absorptances follow the input order. Layer indices start at 0.
This version of the C header has no callbacks, so no method takes a delegate.
Every C function has a C# method, except the ones in the line that starts with
"Not in this language" below.

### NormalIndex

`Complex NormalIndex(Complex index, double tangentialIndex)`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

### FresnelReflection

`Complex FresnelReflection(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex)`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### FresnelTransmission

`Complex FresnelTransmission(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex)`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### InterfaceReflectance

`double InterfaceReflectance(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex)`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### InterfaceTransmittance

`double InterfaceTransmittance(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex)`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

### BrewsterAngle

`double BrewsterAngle(double incident, double transmitted)`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### CriticalAngle

`double CriticalAngle(double incident, double transmitted)`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

### RefractionAngle

`double RefractionAngle(double incident, double transmitted, double angle)`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

### FilmReflection

`Complex FilmReflection(Polarization polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle)`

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

`Complex FilmTransmission(Polarization polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle)`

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

`double FilmReflectance(Polarization polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle)`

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

`double FilmTransmittance(Polarization polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle)`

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

`double InternalTransmittance(Layer layer, double tangentialIndex, double wavelength)`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### CascadeReflectance

`double CascadeReflectance(double frontReflectance, double frontTransmittance, double frontReflectanceBack, double frontTransmittanceBack, double backReflectance, double internalTransmittance)`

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

`double CascadeTransmittance(double frontTransmittance, double frontReflectanceBack, double backReflectance, double backTransmittance, double internalTransmittance)`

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

`double SlabReflectance(Polarization polarization, double ambient, Layer slab, double exit, double wavelength, double angle)`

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

`double SlabTransmittance(Polarization polarization, double ambient, Layer slab, double exit, double wavelength, double angle)`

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

`Complex PseudoDielectric(Complex rP, Complex rS, double ambient, double angle)`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `rP`: complex reflection coefficient for P light. Finite parts.
- `rS`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

### QuarterWaveThickness

`double QuarterWaveThickness(double index, double wavelength, double tangentialIndex)`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangentialIndex`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

### BraggReflectance

`double BraggReflectance(double high, double low, uint pairs, double ambient, double substrate)`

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

`double BraggBandwidth(double high, double low)`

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

`double[] EllipsometricAngles(Complex rP, Complex rS)`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `rP`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `rS`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

### Chromaticity

`double[] Chromaticity(ReadOnlySpan<double> xyz)`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

### Cielab

`double[] Cielab(ReadOnlySpan<double> xyz, ReadOnlySpan<double> white)`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

### StackReflection

`Complex StackReflection(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`Complex StackTransmission(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`double StackReflectance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`double StackTransmittance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`double StackAbsorptance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`double[] Tristimulus(ReadOnlySpan<double> spectrum, ReadOnlySpan<double> xWeights, ReadOnlySpan<double> yWeights, ReadOnlySpan<double> zWeights)`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `xWeights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `yWeights`: the same for Y.
- `zWeights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

### IdealArIndex

`double IdealArIndex(double ambient, double substrate)`

**In plain words:** Tells you the best refractive index for a one-layer anti-reflection coating. You need it to pick a coating material.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double`: the ideal refractive index of a single film.

### QuarterWaveArReflectance

`double QuarterWaveArReflectance(double ambient, double film, double substrate)`

**In plain words:** Tells you how much light a one-layer quarter-wave coating still reflects at its design wavelength. You need it to check an anti-reflection coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: Refractive index of the film. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.

**Result:** `double` from 0 to 1: the reflectance at the design wavelength.

### VCoatThicknesses

`double[] VCoatThicknesses(double ambient, double outer, double inner, double substrate, double wavelength)`

**In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that reflects nothing at one wavelength. You need it to design that coating.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `outer`: Refractive index of the outer layer. Unit: none. Finite and above 0.
- `inner`: Refractive index of the inner layer. Unit: none. Finite and above 0.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** An array of two `double`: the thickness of the outer layer and of the inner layer, in the length unit of `wavelength`.

### RhoFromAngles

`Complex RhoFromAngles(double psi, double delta)`

**In plain words:** Tells you the complex ratio of the P and S reflection from the angles psi and delta. You need it to go from a measurement back to the reflection values.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** `Complex`: the ratio rho of the P and S reflection coefficients.

### EllipsometricNsc

`double[] EllipsometricNsc(double psi, double delta)`

**In plain words:** Tells you three numbers (N, S and C) that you can compute from psi and delta. You need them to look at an ellipsometer measurement in a form that has no phase jump.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.

**Result:** An array of three `double`: the values N, S and C.

### PseudoDielectricFromAngles

`Complex PseudoDielectricFromAngles(double psi, double delta, double ambient, double angle)`

**In plain words:** Tells you the pseudo dielectric function straight from the angles psi and delta. You need it for a quick check of a measurement.

**Inputs:**

- `psi`: Ellipsometer angle psi. Unit: radians. Finite.
- `delta`: Ellipsometer angle delta. Unit: radians. Finite.
- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the pseudo dielectric function.

### IncoherentStackReflectance

`double IncoherentStackReflectance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, double exit, double wavelength, double angle)`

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

`double IncoherentStackTransmittance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, double exit, double wavelength, double angle)`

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

`double IncoherentStackAbsorptance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, double exit, double wavelength, double angle)`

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

`double StackLayerAbsorptance(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle, ulong layer)`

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

`double StackFluxAt(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle, ulong layer, double depth)`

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

`double StackAbsorptionDensity(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle, ulong layer, double depth)`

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

`double StackLayerAbsorptances(Polarization polarization, double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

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

`double StackEllipsometricAngles(double ambient, ReadOnlySpan<Layer> layers, Complex substrate, double wavelength, double angle)`

**In plain words:** Tells you the ellipsometer angles psi and delta of a whole stack of layers. You need it to compare a stack model with a measurement.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `layers`: The layers from the ambient side to the substrate side. Each is a `Layer`. Unit: none; length unit. At most 64 layers. An empty array means a bare surface.
- `substrate`: Refractive index of the material under the layers. Unit: none. Complex index n + ik: n finite and above 0, k finite and 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** An array `(psi, delta)` of two `double`, in radians.

### TirPhaseShifts

`double[] TirPhaseShifts(double incident, double transmitted, double angle)`

**In plain words:** Tells you how much the phase of the light jumps when it is totally reflected inside a dense material. You need it to design prisms and polarization optics.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** A `PhaseShifts` with the phase shift of S light and of P light, in radians.

### TirPhaseDifference

`double TirPhaseDifference(double incident, double transmitted, double angle)`

**In plain words:** Tells you the difference between the phase jumps of the two polarizations in total internal reflection. You need it to design a Fresnel rhomb.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `double`, radians: the P phase shift minus the S phase shift.

### PenetrationDepth

`double PenetrationDepth(double incident, double transmitted, double angle, double wavelength)`

**In plain words:** Tells you how deep the light reaches into the second material when it is totally reflected. You need it for sensors that use the light that leaks out of a prism.

**Inputs:**

- `incident`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `transmitted`: Refractive index of the medium that the light goes into. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of `wavelength`: the depth where the wave field falls to 1/e.

### XyzFromCielab

`double[] XyzFromCielab(ReadOnlySpan<double> lab, ReadOnlySpan<double> white)`

**In plain words:** Tells you the X, Y and Z colour values that belong to a CIELAB colour. You need it to go back from CIELAB to XYZ.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.
- `white`: The white point `[Xn, Yn, Zn]` that you supply. Unit: none. Three finite numbers above 0.

**Result:** `double[]`: the colour values.

### Cielch

`double[] Cielch(ReadOnlySpan<double> lab)`

**In plain words:** Tells you a CIELAB colour as lightness, colour strength (chroma) and hue angle. You need it to talk about a colour in the way that people see it.

**Inputs:**

- `lab`: Three CIELAB values `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `LCh`: lightness, chroma and hue.

### DeltaE76

`double DeltaE76(ReadOnlySpan<double> lab1, ReadOnlySpan<double> lab2)`

**In plain words:** Tells you how far apart two colours are, with the simple 1976 formula. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### DeltaE2000

`double DeltaE2000(ReadOnlySpan<double> lab1, ReadOnlySpan<double> lab2)`

**In plain words:** Tells you how far apart two colours are, with the CIEDE2000 formula that follows the eye more closely. You need it to check if two coatings look the same.

**Inputs:**

- `lab1`: First colour as `[L, a, b]`. Unit: none. Three finite numbers.
- `lab2`: Second colour as `[L, a, b]`. Unit: none. Three finite numbers.

**Result:** `double`: the colour difference. 0 means the same colour.

### RoughReflection

`Complex RoughReflection(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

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

`Complex DebyeWallerReflection(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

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

`Complex RoughTransmission(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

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

`double RoughInterfaceReflectance(Polarization polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness)`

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

`Complex FilmPhaseThickness(double ambient, Layer film, double wavelength, double angle)`

**In plain words:** Tells you how far the light wave turns while it crosses the film. You need it to know where the fringes of the film are.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `film`: The film: a `Layer`. Unit: none; length unit. Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more.
- `wavelength`: Wavelength of the light in vacuum. Use the same unit as the thicknesses. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.

**Result:** `Complex`: the phase change of the light across the film, in radians (the imaginary part comes from absorption).

### FilmExtremumWavelength

`double FilmExtremumWavelength(double ambient, double filmIndex, double thickness, double angle, double order)`

**In plain words:** Tells you at which wavelength a film has a peak or a dip of reflection. You need it to place a filter at the wavelength that you want.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `thickness`: Thickness of the film. Unit: length unit you choose. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `order`: Order of the fringe (a whole or half number). Unit: none. Finite and above 0.

**Result:** `double`, in the length unit of `thickness`: the wavelength of the extremum of that order.

### FilmThicknessFromFringes

`double FilmThicknessFromFringes(double ambient, double filmIndex, double angle, double wavelength1, double wavelength2)`

**In plain words:** Tells you the thickness of a film from two neighbouring interference fringes in a measured spectrum. You need it to measure a film without touching it.

**Inputs:**

- `ambient`: Refractive index of the medium that the light comes from. Unit: none. Finite and above 0.
- `filmIndex`: Refractive index of the film. Unit: none. Finite and above 0.
- `angle`: Angle of the light from the normal (the line at a right angle to the surface). Unit: radians. At least 0 and less than pi/2.
- `wavelength1`: First wavelength. Unit: length unit you choose. Finite and above 0.
- `wavelength2`: Wavelength of the neighbouring fringe. Unit: length unit you choose. Finite and above 0.

**Result:** `double`, in the length unit of the wavelengths: the film thickness.

### Version

`string Version()`

### ErrorKind

`ThinfilmErrorKind ErrorKind(int code)`
Code 0 gives `OK`. An unknown kind gives `UNKNOWN_ERROR`.

### ErrorKindName

`string ErrorKindName(int code)`
The input has no unit. The string is copied into Java memory.

Not in this language: batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch. These Rust batch helpers have no C export; use a C# loop over the scalar methods.

## Release notes

### 0.1.2

C# and .NET binding for every C function. Includes double and float forms,
complex and layer records, detailed exceptions and concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

