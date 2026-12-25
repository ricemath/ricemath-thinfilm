# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

`ricemath_thinfilm` is a native Ada 2022 library. It gives you the same thin-film functions as the Rust library. You can find how much light a coating reflects, how much goes through and how much it absorbs. You can also design quarter-wave coatings, measure a film with ellipsometry and turn spectra into CIELAB colour. It has no C code, no exceptions and no dependency except the Ada standard library.

## Install

The library is not in the Alire index yet, so `alr with ricemath_thinfilm` does not work. Make a copy of this repository, then use one of these ways.

With Alire, add the crate from the copy. The crate name is in `ada/alire.toml`. Replace `<path of the copy>` with the folder of your copy:

```sh
alr with ricemath_thinfilm --use=<path of the copy>/ada
```

Or put the library project in the `with` clause of your project file and build with `gprbuild`. For a copy named `ricemath-thinfilm`:

```ada
with "ricemath-thinfilm/ada/ricemath_thinfilm.gpr";
```

You need GNAT with Ada 2022 support. The library builds with `gprbuild -P ada/ricemath_thinfilm.gpr`.

## Use

Each function package is generic. The package `Ricemath_Thinfilm.Instances` holds the ready instances for `Float` (`f32`) and `Long_Float` (`f64`). For example, `Angles_Long_Float` and `Angles_Float` are the instances of `Angles`. Use a `renames` clause to give an instance a short name:

```ada
with Ricemath_Thinfilm.Instances;
package Angles renames Ricemath_Thinfilm.Instances.Angles_Long_Float;
```

Each optical function returns a record with the discriminant `Ok`. When `Ok` is true, the field `Value` has the answer. `Stack_Layer_Absorptances` returns `Ricemath_Thinfilm.Status` and writes its answers to the caller's output array. When `Ok` is false, the field `Failure` says why. The library never raises an exception for bad input. `Ricemath_Thinfilm.Display (Failure)` gives the text of the error. `Failure.Kind` is `Invalid_Input` (with `Failure.Name`, the name of the argument) or `No_Value` (the result is not a finite number).

Angles are in radians. Thickness, depth and wavelength use one length unit that you choose. Refractive indices, reflectance, transmittance and absorptance have no unit. A complex index is `n + i k` with `n > 0` and `k >= 0`. The complex type has the fields `Re` and `Im`. A layer has the fields `Index` and `Thickness`. The polarization is `S` or `P`. The argument lists below follow the Rust crate. Each section shows the exact Ada call.

## Angles

### Brewster_Angle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Ada call:**

```ada
function Brewster_Angle (Incident, Transmitted : Real) return Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`.

**Example:**

```ada
Answer : constant Angles.Result := Angles.Brewster_Angle
  (Incident => My_Incident, Transmitted => My_Transmitted);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Critical_Angle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

**Ada call:**

```ada
function Critical_Angle (Incident, Transmitted : Real) return Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`.

**Example:**

```ada
Answer : constant Angles.Result := Angles.Critical_Angle
  (Incident => My_Incident, Transmitted => My_Transmitted);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Refraction_Angle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

**Ada call:**

```ada
function Refraction_Angle (Incident, Transmitted, Angle : Real) return Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Angles.Result := Angles.Refraction_Angle
  (Incident => My_Incident, Transmitted => My_Transmitted, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Tir_Phase_Shifts

Total-internal-reflection phase shifts [s, p], in radians. Needs transmitted < incident and an angle beyond the critical angle. Errors: as Refraction_Angle; No_Value without total internal reflection.

**Ada call:**

```ada
function Tir_Phase_Shifts (Incident, Transmitted, Angle : Real) return Pair_Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Angles.Pair_Result := Angles.Tir_Phase_Shifts
  (Incident => My_Incident, Transmitted => My_Transmitted, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Tir_Phase_Difference

The p phase minus the s phase of Tir_Phase_Shifts, in radians. Errors: the errors of Tir_Phase_Shifts.

**Ada call:**

```ada
function Tir_Phase_Difference (Incident, Transmitted, Angle : Real) return Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Angles.Result := Angles.Tir_Phase_Difference
  (Incident => My_Incident, Transmitted => My_Transmitted, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Penetration_Depth

Field 1/e penetration depth of the evanescent wave, in the unit of wavelength. Errors: as Tir_Phase_Shifts, and Invalid_Input "wavelength" (checked after "angle").

**Ada call:**

```ada
function Penetration_Depth (Incident, Transmitted, Angle, Wavelength : Real) return Result
```

**Ada types:** `Incident`: `Real`; `Transmitted`: `Real`; `Angle`: `Real`; `Wavelength`: `Real`.

**Example:**

```ada
Answer : constant Angles.Result := Angles.Penetration_Depth
  (Incident => My_Incident, Transmitted => My_Transmitted, Angle => My_Angle, Wavelength => My_Wavelength);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Colour

### Tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `y_weights`: the same for Y.
- `z_weights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

**Ada call:**

```ada
function Tristimulus (Spectrum, X_Weights, Y_Weights, Z_Weights : Vector) return Triple_Result
```

**Ada types:** `Spectrum`: `Vector`; `X_Weights`: `Vector`; `Y_Weights`: `Vector`; `Z_Weights`: `Vector`.

**Example:**

```ada
Answer : constant Color.Triple_Result := Color.Tristimulus
  (Spectrum => My_Spectrum, X_Weights => My_X_Weights, Y_Weights => My_Y_Weights, Z_Weights => My_Z_Weights);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

**Units:** The input XYZ values share one scale. The output x and y have no unit.

**Ada call:**

```ada
function Chromaticity (XYZ : Triple) return Pair_Result
```

**Ada types:** `XYZ`: `Triple`.

**Example:**

```ada
Answer : constant Color.Pair_Result := Color.Chromaticity
  (XYZ => My_XYZ);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

**Units:** XYZ and white use the same scale. The output Lab values have no unit.

**Ada call:**

```ada
function Cielab (XYZ, White : Triple) return Triple_Result
```

**Ada types:** `XYZ`: `Triple`; `White`: `Triple`.

**Example:**

```ada
Answer : constant Color.Triple_Result := Color.Cielab
  (XYZ => My_XYZ, White => My_White);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Xyz_From_Cielab

The inverse of Cielab: fy = (L* + 16) / 116, fx = fy + a* / 500, fz = fy - b* / 200. Errors: Invalid_Input "lab" (not finite), "white" (not finite or not above 0); No_Value when a result is not finite.

**Units:** Lab has no unit. The output XYZ values use the scale of White.

**Ada call:**

```ada
function Xyz_From_Cielab (Lab, White : Triple) return Triple_Result
```

**Ada types:** `Lab`: `Triple`; `White`: `Triple`.

**Example:**

```ada
Answer : constant Color.Triple_Result := Color.Xyz_From_Cielab
  (Lab => My_Lab, White => My_White);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Cielch

LCh [L*, C*, h] of Lab: C* = hypot (a*, b*), h = atan2 (b*, a*) in [0, 2 pi) radians. Errors: Invalid_Input "lab" (not finite); No_Value when a result is not finite.

**Ada call:**

```ada
function Cielch (Lab : Triple) return Triple_Result
```

**Ada types:** `Lab`: `Triple`.

**Example:**

```ada
Answer : constant Color.Triple_Result := Color.Cielch
  (Lab => My_Lab);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Delta_E76

CIE 1976 colour difference: hypot (hypot (dL, da), db). Unit: none. Errors: Invalid_Input "lab1" then "lab2" (not finite); No_Value when not finite.

**Ada call:**

```ada
function Delta_E76 (Lab1, Lab2 : Triple) return Result
```

**Ada types:** `Lab1`: `Triple`; `Lab2`: `Triple`.

**Example:**

```ada
Answer : constant Color.Result := Color.Delta_E76
  (Lab1 => My_Lab1, Lab2 => My_Lab2);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Delta_E2000

CIEDE2000 colour difference with kL = kC = kH = 1. Unit: none. Errors: Invalid_Input "lab1" then "lab2" (not finite); No_Value when not finite.

**Ada call:**

```ada
function Delta_E2000 (Lab1, Lab2 : Triple) return Result
```

**Ada types:** `Lab1`: `Triple`; `Lab2`: `Triple`.

**Example:**

```ada
Answer : constant Color.Result := Color.Delta_E2000
  (Lab1 => My_Lab1, Lab2 => My_Lab2);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Ellipsometry

These functions give the ellipsometric angles of a surface.

### Ellipsometric_Angles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

**Ada call:**

```ada
function Ellipsometric_Angles (Rp, Rs : Complex) return Pair_Result
```

**Ada types:** `Rp`: `Complex`; `Rs`: `Complex`.

**Example:**

```ada
Answer : constant Ellipsometry.Pair_Result := Ellipsometry.Ellipsometric_Angles
  (Rp => My_Rp, Rs => My_Rs);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Pseudo_Dielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

**Ada call:**

```ada
function Pseudo_Dielectric (Rp, Rs : Complex; Ambient, Angle : Real) return P.Complex_Result
```

**Ada types:** `Rp`: `Complex`; `Rs`: `Complex`; `Ambient`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Ellipsometry.Pseudo_Dielectric
  (Rp => My_Rp, Rs => My_Rs, Ambient => My_Ambient, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Ellipsometric_Angles

Angles of stack reflection P then S. Lengths share the wavelength unit. Errors propagate from Stack_Reflection then Ellipsometric_Angles.

**Ada call:**

```ada
function Stack_Ellipsometric_Angles (Ambient : Real; Layers : St.Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Pair_Result
```

**Ada types:** `Ambient`: `Real`; `Layers`: `St.Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Ellipsometry.Pair_Result := Ellipsometry.Stack_Ellipsometric_Angles
  (Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Rho_From_Angles

rho = tan(psi) exp(i delta). Errors: Invalid_Input: psi outside finite [0,pi/2), then nonfinite delta. No_Value: nonfinite result.

**Units:** Psi and Phase are in radians. The complex result has no unit.

**Ada call:**

```ada
function Rho_From_Angles (Psi, Phase : Real) return P.Complex_Result
```

**Ada types:** `Psi`: `Real`; `Phase`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Ellipsometry.Rho_From_Angles
  (Psi => My_Psi, Phase => My_Phase);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Ellipsometric_Nsc

[cos(2 psi), sin(2 psi) cos(delta), sin(2 psi) sin(delta)]. Errors: Invalid_Input checks as Rho_From_Angles. Dimensionless output.

**Ada call:**

```ada
function Ellipsometric_Nsc (Psi, Phase : Real) return Triple_Result
```

**Ada types:** `Psi`: `Real`; `Phase`: `Real`.

**Example:**

```ada
Answer : constant Ellipsometry.Triple_Result := Ellipsometry.Ellipsometric_Nsc
  (Psi => My_Psi, Phase => My_Phase);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

**Uncertain forms (Ellipsometry):** `Ellipsometric_Nsc (Psi, Phase : Measured; Rho : Real := 0.0) return Triple_Measured_Result` and `Ellipsometric_Angles (Rp_Re, Rp_Im, Rs_Re, Rs_Im : Measured; Rho : Real := 0.0) return Pair_Measured_Result`. Each gives the value (the bits of the plain result), the standard deviation (full gradient, one correlation Rho for every pair), the note and the gradient. The note is `near_limit` for `psi` within 2 Std_Dev of 0 or pi/2, for `r_p` or `r_s` within 2 Std_Dev of 0, and for `delta` near the cut of the negative real axis.

### Pseudo_Dielectric_From_Angles

Pseudo_Dielectric (tan(psi) exp(i delta), 1, ambient, angle). Errors propagate from Rho_From_Angles then Pseudo_Dielectric.

**Units:** Psi, Phase and Angle are in radians. Ambient and the complex result have no unit.

**Ada call:**

```ada
function Pseudo_Dielectric_From_Angles (Psi, Phase, Ambient, Angle : Real) return P.Complex_Result
```

**Ada types:** `Psi`: `Real`; `Phase`: `Real`; `Ambient`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Ellipsometry.Pseudo_Dielectric_From_Angles
  (Psi => My_Psi, Phase => My_Phase, Ambient => My_Ambient, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Boundaries (Fresnel)

### Normal_Index

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

**Ada call:**

```ada
function Normal_Index (Index : Complex; Xi : Real) return Complex_Result
```

**Ada types:** `Index`: `Complex`; `Xi`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Normal_Index
  (Index => My_Index, Xi => My_Xi);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Fresnel_Reflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Ada call:**

```ada
function Fresnel_Reflection (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real) return Complex_Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Fresnel_Reflection
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Fresnel_Transmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Ada call:**

```ada
function Fresnel_Transmission (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real) return Complex_Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Fresnel_Transmission
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Interface_Reflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Ada call:**

```ada
function Interface_Reflectance (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real) return Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`.

**Example:**

```ada
Answer : constant Plane.Result := Plane.Interface_Reflectance
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Interface_Transmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

**Ada call:**

```ada
function Interface_Transmittance (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real) return Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`.

**Example:**

```ada
Answer : constant Plane.Result := Plane.Interface_Transmittance
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Rough_Reflection

Rough interface: r exp (-2 k1 k2 sigma^2), with kj = 2 pi qj / wavelength. Wavelength and roughness share a length unit. Errors: the checks of Fresnel_Reflection, then Invalid_Input "wavelength" (> 0), "roughness" (>= 0).

**Ada call:**

```ada
function Rough_Reflection (Pol : Polarization; Incident, Transmitted : Complex; Xi, Wavelength, Roughness : Real) return Complex_Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`; `Wavelength`: `Real`; `Roughness`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Rough_Reflection
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi, Wavelength => My_Wavelength, Roughness => My_Roughness);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Debye_Waller_Reflection

Debye-Waller form: r exp (-2 k1^2 sigma^2). Errors as Rough_Reflection.

**Units:** Wavelength and Roughness share one length unit. Indices, Xi and the result have no unit.

**Ada call:**

```ada
function Debye_Waller_Reflection (Pol : Polarization; Incident, Transmitted : Complex; Xi, Wavelength, Roughness : Real) return Complex_Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`; `Wavelength`: `Real`; `Roughness`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Debye_Waller_Reflection
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi, Wavelength => My_Wavelength, Roughness => My_Roughness);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Rough_Transmission

Rough transmission: t exp ((k1 - k2)^2 sigma^2 / 2). Errors as Rough_Reflection.

**Units:** Wavelength and Roughness share one length unit. Indices, Xi and the result have no unit.

**Ada call:**

```ada
function Rough_Transmission (Pol : Polarization; Incident, Transmitted : Complex; Xi, Wavelength, Roughness : Real) return Complex_Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`; `Wavelength`: `Real`; `Roughness`: `Real`.

**Example:**

```ada
Answer : constant Plane.Complex_Result := Plane.Rough_Transmission
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi, Wavelength => My_Wavelength, Roughness => My_Roughness);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Rough_Interface_Reflectance

Rough reflectance |rough_reflection|^2. Errors as Rough_Reflection.

**Units:** Wavelength and Roughness share one length unit. Indices, Xi and the result have no unit.

**Ada call:**

```ada
function Rough_Interface_Reflectance (Pol : Polarization; Incident, Transmitted : Complex; Xi, Wavelength, Roughness : Real) return Result
```

**Ada types:** `Pol`: `Polarization`; `Incident`: `Complex`; `Transmitted`: `Complex`; `Xi`: `Real`; `Wavelength`: `Real`; `Roughness`: `Real`.

**Example:**

```ada
Answer : constant Plane.Result := Plane.Rough_Interface_Reflectance
  (Pol => My_Pol, Incident => My_Incident, Transmitted => My_Transmitted, Xi => My_Xi, Wavelength => My_Wavelength, Roughness => My_Roughness);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Single film

### Film_Reflection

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

**Ada call:**

```ada
function Film_Reflection (Pol : P.Polarization; Ambient : Real; Film : Layer; Substrate : Complex; Wavelength : Real; Angle : Real) return Complex_Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Film`: `Layer`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Film.Complex_Result := Film.Film_Reflection
  (Pol => My_Pol, Ambient => My_Ambient, Film => My_Film, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Transmission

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

**Ada call:**

```ada
function Film_Transmission (Pol : P.Polarization; Ambient : Real; Film : Layer; Substrate : Complex; Wavelength : Real; Angle : Real) return Complex_Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Film`: `Layer`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Film.Complex_Result := Film.Film_Transmission
  (Pol => My_Pol, Ambient => My_Ambient, Film => My_Film, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Reflectance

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

**Ada call:**

```ada
function Film_Reflectance (Pol : P.Polarization; Ambient : Real; Film : Layer; Substrate : Complex; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Film`: `Layer`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Film.Result := Film.Film_Reflectance
  (Pol => My_Pol, Ambient => My_Ambient, Film => My_Film, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Transmittance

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

**Ada call:**

```ada
function Film_Transmittance (Pol : P.Polarization; Ambient : Real; Film : Layer; Substrate : Complex; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Film`: `Layer`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Film.Result := Film.Film_Transmittance
  (Pol => My_Pol, Ambient => My_Ambient, Film => My_Film, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Phase_Thickness

Complex phase thickness beta = 2 pi d q1 / wavelength. Errors: "ambient", "film", "wavelength", "angle" (this order); No_Value for a non-finite result.

**Units:** Film.Thickness and Wavelength share one length unit. Angle and the complex phase are in radians.

**Ada call:**

```ada
function Film_Phase_Thickness (Ambient : Real; Film : Layer; Wavelength : Real; Angle : Real) return Complex_Result
```

**Ada types:** `Ambient`: `Real`; `Film`: `Layer`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Film.Complex_Result := Film.Film_Phase_Thickness
  (Ambient => My_Ambient, Film => My_Film, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Extremum_Wavelength

Wavelength of the extremum of an order: 4 d q / order, q = sqrt (n^2 - xi^2), xi = ambient sin (angle). Errors: Invalid_Input "ambient", "film_index", "thickness", "angle", "order" (a whole number >= 1); No_Value when n^2 - xi^2 <= 0.

**Units:** Thickness and the output wavelength share one length unit. Angle is in radians. Indices and Order have no unit.

**Ada call:**

```ada
function Film_Extremum_Wavelength (Ambient, Film_Index, Thickness, Angle, Order : Real) return Result
```

**Ada types:** `Ambient`: `Real`; `Film_Index`: `Real`; `Thickness`: `Real`; `Angle`: `Real`; `Order`: `Real`.

**Example:**

```ada
Answer : constant Film.Result := Film.Film_Extremum_Wavelength
  (Ambient => My_Ambient, Film_Index => My_Film_Index, Thickness => My_Thickness, Angle => My_Angle, Order => My_Order);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Film_Thickness_From_Fringes

Thickness from two adjacent extrema: l1 l2 / (2 q |l1 - l2|). Errors: Invalid_Input "ambient", "film_index", "angle", "wavelength_1", "wavelength_2" (also when equal to wavelength_1); No_Value when n^2 - xi^2 <= 0.

**Units:** The two wavelengths and the output thickness share one length unit. Angle is in radians. Indices have no unit.

**Ada call:**

```ada
function Film_Thickness_From_Fringes (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Real) return Result
```

**Ada types:** `Ambient`: `Real`; `Film_Index`: `Real`; `Angle`: `Real`; `Wavelength_1`: `Real`; `Wavelength_2`: `Real`.

**Example:**

```ada
Answer : constant Film.Result := Film.Film_Thickness_From_Fringes
  (Ambient => My_Ambient, Film_Index => My_Film_Index, Angle => My_Angle, Wavelength_1 => My_Wavelength_1, Wavelength_2 => My_Wavelength_2);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

**Uncertain forms (Film):** `Film_Extremum_Wavelength (Ambient, Film_Index, Thickness, Angle : Measured; Order : Real; Rho : Real := 0.0) return Measured_Result` and `Film_Thickness_From_Fringes (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Measured; Rho : Real := 0.0) return Fringe_Measured_Result`. Each gives the value (the bits of the plain result), the standard deviation (full gradient, one correlation Rho for every pair), the note and the gradient. The note is `near_limit` when an input is within 2 Std_Dev of its limit, or the gap n^2 - xi^2 is within 2 Std_Dev of 0 (`film_index`).

## Multilayer stack

### Stack_Reflection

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

**Ada call:**

```ada
function Stack_Reflection (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Complex_Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Stack.Complex_Result := Stack.Stack_Reflection
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Transmission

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

**Ada call:**

```ada
function Stack_Transmission (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Complex_Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Stack.Complex_Result := Stack.Stack_Transmission
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Reflectance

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

**Ada call:**

```ada
function Stack_Reflectance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Reflectance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Transmittance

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

**Ada call:**

```ada
function Stack_Transmittance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Transmittance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Absorptance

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

**Ada call:**

```ada
function Stack_Absorptance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Absorptance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Layer_Absorptance

The result is the fraction of incoming power absorbed in one layer. Errors: as Stack_Absorptance, then Invalid_Input "layer". Selected is a zero-based offset and must be less than the layer count.

**Units:** Thickness and Wavelength share one length unit. Angle is in radians. Indices and the result have no unit.

**Ada call:**

```ada
function Stack_Layer_Absorptance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real; Selected : Natural) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`; `Selected`: `Natural`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Layer_Absorptance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle, Selected => My_Selected);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Flux_At

The result is the net power flow at Depth, divided by incoming power. Errors: as Stack_Layer_Absorptance, then Invalid_Input "depth". Depth must be finite and between zero and the selected layer thickness.

**Units:** Thickness, Depth and Wavelength share one length unit. Angle is in radians. Indices and the result have no unit.

**Ada call:**

```ada
function Stack_Flux_At (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real; Selected : Natural; Depth : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`; `Selected`: `Natural`; `Depth`: `Real`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Flux_At
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle, Selected => My_Selected, Depth => My_Depth);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Absorption_Density

-d(flux / incoming)/d(depth), in inverse length. Errors as Stack_Flux_At.

**Units:** Thickness, Depth and Wavelength share one length unit. Angle is in radians. The result is per length unit.

**Ada call:**

```ada
function Stack_Absorption_Density (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real; Selected : Natural; Depth : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`; `Selected`: `Natural`; `Depth`: `Real`.

**Example:**

```ada
Answer : constant Stack.Result := Stack.Stack_Absorption_Density
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle, Selected => My_Selected, Depth => My_Depth);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Stack_Layer_Absorptances

Each output equals Stack_Layer_Absorptance by bits. Units and Errors: as Stack_Layer_Absorptance. Invalid_Input "out" for unequal lengths; outputs may be partly written on No_Value.

**Ada call:**

```ada
function Stack_Layer_Absorptances (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Substrate : Complex; Wavelength, Angle : Real; Output : in out Real_Array) return Status
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Substrate`: `Complex`; `Wavelength`: `Real`; `Angle`: `Real`; `Output`: `in out Real_Array`.

**Example:**

```ada
Answer : constant Ricemath_Thinfilm.Status := Stack.Stack_Layer_Absorptances
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Substrate => My_Substrate, Wavelength => My_Wavelength, Angle => My_Angle, Output => My_Output);
```

Check `Answer.Ok`. When it is true, read `My_Output`. When it is false, read `Answer.Failure`. A failed call can leave some output elements written.

## Thick layers (incoherent)

### Internal_Transmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Ada call:**

```ada
function Internal_Transmittance (L : Layer; Tangential_Index, Wavelength : Real) return Result
```

**Ada types:** `L`: `Layer`; `Tangential_Index`: `Real`; `Wavelength`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Internal_Transmittance
  (L => My_L, Tangential_Index => My_Tangential_Index, Wavelength => My_Wavelength);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Cascade_Reflectance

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

**Units:** All inputs and the result are power fractions with no unit.

**Ada call:**

```ada
function Cascade_Reflectance (Front_Reflectance : Real; Front_Transmittance : Real; Front_Reflectance_Back : Real; Front_Transmittance_Back : Real; Back_Reflectance : Real; Internal : Real) return Result
```

**Ada types:** `Front_Reflectance`: `Real`; `Front_Transmittance`: `Real`; `Front_Reflectance_Back`: `Real`; `Front_Transmittance_Back`: `Real`; `Back_Reflectance`: `Real`; `Internal`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Cascade_Reflectance
  (Front_Reflectance => My_Front_Reflectance, Front_Transmittance => My_Front_Transmittance, Front_Reflectance_Back => My_Front_Reflectance_Back, Front_Transmittance_Back => My_Front_Transmittance_Back, Back_Reflectance => My_Back_Reflectance, Internal => My_Internal);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Cascade_Transmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

**Units:** All inputs and the result are power fractions with no unit.

**Ada call:**

```ada
function Cascade_Transmittance (Front_Transmittance : Real; Front_Reflectance_Back : Real; Back_Reflectance : Real; Back_Transmittance : Real; Internal : Real) return Result
```

**Ada types:** `Front_Transmittance`: `Real`; `Front_Reflectance_Back`: `Real`; `Back_Reflectance`: `Real`; `Back_Transmittance`: `Real`; `Internal`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Cascade_Transmittance
  (Front_Transmittance => My_Front_Transmittance, Front_Reflectance_Back => My_Front_Reflectance_Back, Back_Reflectance => My_Back_Reflectance, Back_Transmittance => My_Back_Transmittance, Internal => My_Internal);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Slab_Reflectance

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

**Ada call:**

```ada
function Slab_Reflectance (Pol : P.Polarization; Ambient : Real; Slab : Layer; Exit_Index : Real; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Slab`: `Layer`; `Exit_Index`: `Real`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Slab_Reflectance
  (Pol => My_Pol, Ambient => My_Ambient, Slab => My_Slab, Exit_Index => My_Exit_Index, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Slab_Transmittance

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

**Ada call:**

```ada
function Slab_Transmittance (Pol : P.Polarization; Ambient : Real; Slab : Layer; Exit_Index : Real; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Slab`: `Layer`; `Exit_Index`: `Real`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Slab_Transmittance
  (Pol => My_Pol, Ambient => My_Ambient, Slab => My_Slab, Exit_Index => My_Exit_Index, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Incoherent_Stack_Reflectance

Reflectance of incoherent layers, from the exit back to the ambient. Errors: "ambient", "layers" (each layer: index, then thickness), "exit", "wavelength", "angle".

**Units:** Thickness and Wavelength share one length unit. Angle is in radians. Indices and the result have no unit.

**Ada call:**

```ada
function Incoherent_Stack_Reflectance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Exit_Index : Real; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Exit_Index`: `Real`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Incoherent_Stack_Reflectance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Exit_Index => My_Exit_Index, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Incoherent_Stack_Transmittance

Transmittance of incoherent layers. Errors as Incoherent_Stack_Reflectance.

**Units:** Thickness and Wavelength share one length unit. Angle is in radians. Indices and the result have no unit.

**Ada call:**

```ada
function Incoherent_Stack_Transmittance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Exit_Index : Real; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Exit_Index`: `Real`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Incoherent_Stack_Transmittance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Exit_Index => My_Exit_Index, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Incoherent_Stack_Absorptance

A = 1 - R - T. Errors as Incoherent_Stack_Reflectance.

**Units:** Thickness and Wavelength share one length unit. Angle is in radians. Indices and the result have no unit.

**Ada call:**

```ada
function Incoherent_Stack_Absorptance (Pol : P.Polarization; Ambient : Real; Layers : Layer_Array; Exit_Index : Real; Wavelength : Real; Angle : Real) return Result
```

**Ada types:** `Pol`: `P.Polarization`; `Ambient`: `Real`; `Layers`: `Layer_Array`; `Exit_Index`: `Real`; `Wavelength`: `Real`; `Angle`: `Real`.

**Example:**

```ada
Answer : constant Incoherent.Result := Incoherent.Incoherent_Stack_Absorptance
  (Pol => My_Pol, Ambient => My_Ambient, Layers => My_Layers, Exit_Index => My_Exit_Index, Wavelength => My_Wavelength, Angle => My_Angle);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Quarter-wave design

### Quarter_Wave_Thickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

**Ada call:**

```ada
function Quarter_Wave_Thickness (Index, Wavelength, Tangential_Index : Real) return Result
```

**Ada types:** `Index`: `Real`; `Wavelength`: `Real`; `Tangential_Index`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Result := Quarterwave.Quarter_Wave_Thickness
  (Index => My_Index, Wavelength => My_Wavelength, Tangential_Index => My_Tangential_Index);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Bragg_Reflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Ada call:**

```ada
function Bragg_Reflectance (High, Low : Real; Pairs : Interfaces.Unsigned_32; Ambient, Substrate : Real) return Result
```

**Ada types:** `High`: `Real`; `Low`: `Real`; `Pairs`: `Interfaces.Unsigned_32`; `Ambient`: `Real`; `Substrate`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Result := Quarterwave.Bragg_Reflectance
  (High => My_High, Low => My_Low, Pairs => My_Pairs, Ambient => My_Ambient, Substrate => My_Substrate);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Ideal_Ar_Index

n = sqrt (ambient) sqrt (substrate), the index of a single-layer anti-reflection film. Errors: Invalid_Input "ambient", "substrate"; No_Value for a non-finite result.

**Units:** All inputs and the result are refractive indices with no unit. Each input must be finite and above zero.

**Ada call:**

```ada
function Ideal_Ar_Index (Ambient, Substrate : Real) return Result
```

**Ada types:** `Ambient`: `Real`; `Substrate`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Result := Quarterwave.Ideal_Ar_Index
  (Ambient => My_Ambient, Substrate => My_Substrate);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Quarter_Wave_Ar_Reflectance

R = ((m - film) / h) ((m + film) / h) squared, m = sqrt (ambient) sqrt (substrate), h = hypot (m, film). Errors: Invalid_Input "ambient", "film", "substrate".

**Units:** All inputs are refractive indices with no unit. Each must be finite and above zero. The result is a power fraction with no unit.

**Ada call:**

```ada
function Quarter_Wave_Ar_Reflectance (Ambient, Film, Substrate : Real) return Result
```

**Ada types:** `Ambient`: `Real`; `Film`: `Real`; `Substrate`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Result := Quarterwave.Quarter_Wave_Ar_Reflectance
  (Ambient => My_Ambient, Film => My_Film, Substrate => My_Substrate);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### V_Coat_Thicknesses

Thicknesses p / (2 pi n) wavelength of the two layers of a V coat, in length units of the wavelength. Errors: Invalid_Input "ambient", "outer", "inner", "substrate", "wavelength"; No_Value when no phases in (0, pi/2] give zero reflectance.

**Ada call:**

```ada
function V_Coat_Thicknesses (Ambient, Outer, Inner, Substrate, Wavelength : Real) return Pair_Result
```

**Ada types:** `Ambient`: `Real`; `Outer`: `Real`; `Inner`: `Real`; `Substrate`: `Real`; `Wavelength`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Pair_Result := Quarterwave.V_Coat_Thicknesses
  (Ambient => My_Ambient, Outer => My_Outer, Inner => My_Inner, Substrate => My_Substrate, Wavelength => My_Wavelength);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

### Bragg_Bandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Ada call:**

```ada
function Bragg_Bandwidth (High, Low : Real) return Result
```

**Ada types:** `High`: `Real`; `Low`: `Real`.

**Example:**

```ada
Answer : constant Quarterwave.Result := Quarterwave.Bragg_Bandwidth
  (High => My_High, Low => My_Low);
```

Check `Answer.Ok`. When it is true, read `Answer.Value`. When it is false, read `Answer.Failure`.

## Not in this language

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel

## Checked example

This program is the file `ada/examples/example.adb`. A test builds it, runs it and compares the code and the output with this page.

<!-- example source -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Thinfilm;
with Ricemath_Thinfilm.Instances;

procedure Example is
   package Angles renames Ricemath_Thinfilm.Instances.Angles_Long_Float;
   package Plane renames Ricemath_Thinfilm.Instances.Plane_Long_Float;
   package Film renames Ricemath_Thinfilm.Instances.Film_Long_Float;
   package Design renames Ricemath_Thinfilm.Instances.Quarterwave_Long_Float;

   function Fmt (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fmt;

   procedure Show (Label : String; Answer : Angles.Result) is
   begin
      if Answer.Ok then
         Ada.Text_IO.Put_Line (Label & ": " & Fmt (Answer.Value));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Ricemath_Thinfilm.Display (Answer.Failure));
      end if;
   end Show;

   procedure Show (Label : String; Answer : Design.Result) is
   begin
      if Answer.Ok then
         Ada.Text_IO.Put_Line (Label & ": " & Fmt (Answer.Value));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Ricemath_Thinfilm.Display (Answer.Failure));
      end if;
   end Show;


begin
   Show ("Film reflectance at 550 nm",
         Film.Film_Reflectance
           (Plane.Ty.S, 1.0, (Index => (1.38, 0.0), Thickness => 99.6),
            (1.52, 0.0), 550.0, 0.0));
   Show ("Brewster angle, air to glass (radians)", Angles.Brewster_Angle (1.0, 1.5));
   Show ("Quarter-wave thickness of MgF2 at 550 nm (nm)",
         Design.Quarter_Wave_Thickness (1.38, 550.0, 0.0));
   Show ("Bragg mirror of 4 pairs, reflectance",
         Design.Bragg_Reflectance (2.35, 1.38, 4, 1.0, 1.52));
   Show ("Brewster angle with a zero index", Angles.Brewster_Angle (0.0, 1.5));
end Example;
```

Output:

<!-- example output -->
```text
Film reflectance at 550 nm: 0.012601
Brewster angle, air to glass (radians): 0.982794
Quarter-wave thickness of MgF2 at 550 nm (nm): 99.637681
Bragg mirror of 4 pairs, reflectance: 0.963469
Brewster angle with a zero index: invalid input incident: must be greater than 0
```

## Numbers with an uncertainty

Plain calls do not change: same arguments, same types, same error texts, same result bits.
This section is for a reader who wants a standard deviation with the result.
It covers the six functions of the angles package: `Brewster_Angle`, `Critical_Angle`,
`Refraction_Angle`, `Tir_Phase_Shifts`, `Tir_Phase_Difference` and `Penetration_Depth`.
The quarter-wave package has the forms of `Bragg_Reflectance`, `Ideal_Ar_Index` and
`Bragg_Bandwidth`, `Quarter_Wave_Thickness` and `Quarter_Wave_Ar_Reflectance`; they take an optional `Rho`, the correlation of every pair of inputs
(default 0).
`Interface_Reflectance` of the plane-interface package has an uncertain form too. It takes a `Measured_Complex` (`Re` and `Im`, each a `Measured`; the C header uses the same layout) for the incident and transmitted index and a `Measured` tangential index, and returns `Interface_Measured_Result` with the value, the standard deviation, the gradient (5 places) and the note. `Check_Std_Dev (Z)` gives Invalid_Input `std_dev` when a standard deviation of a `Measured_Complex` is not finite or is below 0. When the index is within 2 standard deviations of the tangential index with `k` within 2 standard deviations of 0, the call gives No_Value, as the Rust core gives an unavailable output.
`Fresnel_Reflection` and `Fresnel_Transmission` have the same uncertain inputs and return `Complex_Measured_Result`: an `Output` and a gradient (5 places) for the real part (`Re_Item`, `Re_Grad`) and for the imaginary part (`Im_Item`, `Im_Grad`). A part with no finite standard deviation is unavailable; when both are, the call gives No_Value.

`Debye_Waller_Reflection` has the same uncertain inputs plus `Wavelength` and `Roughness` (both `Measured`) and returns `Rough_Complex_Measured_Result`: as `Complex_Measured_Result`, with 7-place gradients (incident re, im, transmitted re, im, tangential index, wavelength, roughness). Errors, the near_limit note and the No_Value rule are those of the uncertain `Fresnel_Reflection`.
`Film_Phase_Thickness` of the film package has an uncertain form: `Measured` ambient, `Measured_Complex` film index, `Measured` thickness, wavelength and angle, optional `Rho`; it returns `Phase_Measured_Result` (`Re_Item`, `Im_Item`, `Re_Grad`, `Im_Grad` with 6 places: ambient, index re, index im, thickness, wavelength, angle). The note is near_limit when an input is within 2 Std_Dev of its limit.

`Film_Reflection`, `Film_Transmission`, `Film_Reflectance` and `Film_Transmittance` of the film package have uncertain forms: `Measured` ambient, `Measured_Complex` film index, `Measured` thickness, `Measured_Complex` substrate, `Measured` wavelength and angle, optional `Rho`. The amplitude forms return `Film_Complex_Measured_Result` (`Re_Item`, `Im_Item`, `Re_Grad`, `Im_Grad`); the power forms return `Film_Real_Measured_Result` (`Item`, `Grad`). The gradient has 8 places: ambient, index re, index im, thickness, substrate re, substrate im, wavelength, angle. The value has the bits of the plain result; the note is near_limit when an input is within 2 Std_Dev of its limit.
`Interface_Transmittance` has the uncertain form of `Interface_Reflectance` (`Interface_Measured_Result`). `Rough_Reflection` and `Rough_Transmission` have the uncertain form of `Debye_Waller_Reflection` (`Rough_Complex_Measured_Result`, 7-place gradients); `Rough_Interface_Reflectance` returns `Rough_Real_Measured_Result` (one `Item`, one 7-place `Grad`). `Normal_Index` takes a `Measured_Complex` index, a `Measured` tangential index and `Rho`, and returns `Index_Measured_Result` (`Re_Item`, `Im_Item` and 3-place gradients: index re, index im, tangential index). `Pseudo_Dielectric` of the ellipsometry package takes `Measured_Complex` r_p and r_s, `Measured` ambient and angle and `Rho`, and returns `Pseudo_Measured_Result` (6-place gradients). `Slab_Reflectance` and `Slab_Transmittance` of the incoherent package take `Measured` ambient, a `Measured_Layer`, `Measured` exit index, wavelength and angle and `Rho`, and return `Slab_Measured_Result` (`Item` and a 7-place `Grad`: ambient, index re, index im, thickness, exit index, wavelength, angle). `V_Coat_Thicknesses` of the quarterwave package takes five `Measured` inputs and `Rho` and returns `V_Coat_Measured_Result` (`Outer_Item`, `Inner_Item` and 5-place gradients; one thickness can be unavailable on its own, the call is No_Value when both are, and within 2 Std_Dev of the point where the four indices are equal). The value has the bits of the plain result; the seam rule, the near_limit note and the No_Value cases follow the Rust core.

Every function that has an uncertain form in the C header has one in Ada too. The list of
exceptions is empty: no function lacks an Ada form. Run
`python3 tests/test_ada_uncertainty_coverage.py --list-missing` to check; it prints no name.
A function that cannot have a form goes in `ADA_EXCEPTIONS` of that script, with a technical
reason. "Not written yet" is not a reason.

A complex input is a `Measured_Complex`: a `Re` and an `Im`, each a `Measured`. Every
uncertain call takes an optional `Rho`, the correlation of every pair of inputs (default 0).
The call below uses a correlation of 0.4:

```ada
Rough : constant Rough_Complex_Measured_Result :=
  Debye_Waller_Reflection (N1, N2, Tangential, Wavelength, Roughness, Rho => 0.4);
```

Each uncertain call has the same name and takes one `Measured` number (`Value`, `Std_Dev`)
for each input, in the order of the plain function. `Std_Dev` has the unit of its input.
A `Std_Dev` of 0 is an exact input.

```ada
Plain : constant Angles.Result := Angles.Brewster_Angle (1.0, 1.5);

Uncertain : constant Angles.Measured_Result :=
  Angles.Brewster_Angle ((Value => 1.0, Std_Dev => 0.001),
                         (Value => 1.5, Std_Dev => 0.001));
--  Angles.Value (Uncertain.Item) has the bits of Plain.Value.
--  Angles.Std_Dev (Uncertain.Item) is the standard deviation of the angle.
--  Uncertain.Grad holds the partial derivatives, in the order of the inputs.
```

### How to read the note

`Angles.Image (Angles.Note_Of (Uncertain.Item))` gives one of three texts:

- `clear`: nothing to report.
- `near_limit: incident`: the nominal value plus or minus 2 standard deviations of that input
  leaves its range. The result is whole and no exception is raised. Check the input.
- `unavailable: <reason>`: this output has no standard deviation. Reading its `Value` or
  `Std_Dev` raises `Unavailable_Output`; the other outputs are normal. A function with one
  output gives an error value instead.

A `Std_Dev` that is negative, infinite or not a number gives an error value that names
`std_dev`. A nominal value outside its range gives the same error as the plain call.
The functions of the angles package have one formula over their whole range, so none of their
outputs is unavailable today.

Plain calls do not change.

## Release notes

- 0.1.1: the Ada library has every public function of the Rust crate, the same error texts, and replays of the same reference data. The page and the checked example are new.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
