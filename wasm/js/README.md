# @ricemath/thinfilm, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

## Install

```sh
npm install @ricemath/thinfilm
```

Version 0.1.1 is on npm (2026-12-11).
Use Node 22 or later, or a browser with WebAssembly and ES module support.
The package is an ES module only.
It includes TypeScript declarations and the WebAssembly binary.
The import line is `import {load, ThinfilmError} from '@ricemath/thinfilm';`.
No native library is needed on the host platform.

## Quick start

Save this Node program as `example.mjs`, then run `node example.mjs`.

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(m.version);
console.log(m.f64.brewsterAngle(1, 1.5));
console.log(m.f64.interfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0));
```

```text
0.1.1
0.982793723247329
0.04000000000000001
```

This complete Node program catches an input error.

```js
import {load, ThinfilmError} from '@ricemath/thinfilm';
const m = await load();
try {
  m.f64.brewsterAngle(-1, 1.5);
} catch (e) {
  if (!(e instanceof ThinfilmError)) throw e;
  console.log(e.code, e.input);
}
```

```text
invalid_input incident
```

For a browser, use a bundler that resolves the package import.
Serve the packaged binary at `/assets/thinfilm.wasm`.
Run this program in a module script. Read the result in the browser console.

```js
import {load} from '@ricemath/thinfilm';
const bytes = await (await fetch('/assets/thinfilm.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.brewsterAngle(1, 1.5));
```

```text
0.982793723247329
```

TypeScript uses the same calls. The package supplies these input and result types.
Use an ES module project with ES2022 and DOM types for WebAssembly.

```ts
import {load} from '@ricemath/thinfilm';
const m = await load();
const angle: number = m.f64.brewsterAngle(1, 1.5);
console.log(angle);
```

```text
0.982793723247329
```

## Functions

Each optical function below is a member of both `m.f64` and `m.f32`.
Replace `m.f64` with `m.f32` for single precision. The call types stay the same.
All examples use nanometres for lengths and radians for angles.
Each function example loads its own module so it can run alone.
`console.log(JSON.stringify(...))` prints objects and arrays in a fixed form.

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

A complex number is `Complex = Readonly<{re: number; im: number}>`.
For a refractive index, `re` is n and `im` is k.
A `Layer` is `Readonly<{index: Complex; thickness: number}>`.
`Polarization` is `0 | 1`.
`Pair` is `readonly [number, number]`. `Triple` is `readonly [number, number, number]`.
`NumericArray` is `readonly number[] | Float32Array | Float64Array`.
Result objects and arrays are frozen. They do not hold views into module memory.
The tables below give all finite input limits. Precision rounding occurs before core checks.
All functions can also reject malformed calls; see [Errors](#errors).

| Function | Use |
|---|---|
| [load](#load) | Load the module. |
| [call](#call) | Call with flat numeric arguments. |
| [normalIndex](#normalindex) | Tells you how fast a light wave moves toward a boundary in a material, at a given angle. |
| [fresnelReflection](#fresnelreflection) | Tells you the size and phase of the reflected wave at one boundary. |
| [fresnelTransmission](#fresneltransmission) | Tells you the size and phase of the wave that crosses one boundary. |
| [interfaceReflectance](#interfacereflectance) | Tells you how much of the light one boundary reflects. |
| [interfaceTransmittance](#interfacetransmittance) | Tells you how much of the light goes through one boundary. |
| [brewsterAngle](#brewsterangle) | Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. |
| [criticalAngle](#criticalangle) | Tells you at which angle the light stays fully inside a dense material and does not come out. |
| [refractionAngle](#refractionangle) | Tells you in which direction the light goes after it crosses a boundary. |
| [filmReflection](#filmreflection) | Tells you the size and phase of the reflected light wave from one film on a substrate. |
| [filmTransmission](#filmtransmission) | Tells you the size and phase of the light wave that goes through one film into the substrate. |
| [filmReflectance](#filmreflectance) | Tells you how much of the light one film reflects. |
| [filmTransmittance](#filmtransmittance) | Tells you how much of the light goes through one film into the substrate. |
| [internalTransmittance](#internaltransmittance) | Tells you what share of the light power crosses a layer once, with no boundary loss. |
| [cascadeReflectance](#cascadereflectance) | Tells you the total reflection of a thick layer when you know the values of its two surfaces. |
| [cascadeTransmittance](#cascadetransmittance) | Tells you the total light that goes through a thick layer when you know the values of its two surfaces. |
| [slabReflectance](#slabreflectance) | Tells you how much light a thick plate reflects, with no fringes. |
| [slabTransmittance](#slabtransmittance) | Tells you how much light goes through a thick plate, with no fringes. |
| [pseudoDielectric](#pseudodielectric) | Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. |
| [quarterWaveThickness](#quarterwavethickness) | Tells you how thick a layer must be for a quarter-wave coating at your wavelength. |
| [braggReflectance](#braggreflectance) | Tells you how much light a quarter-wave mirror reflects at its design wavelength. |
| [braggBandwidth](#braggbandwidth) | Tells you how wide the band of high reflection of a quarter-wave mirror is. |
| [ellipsometricAngles](#ellipsometricangles) | Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. |
| [chromaticity](#chromaticity) | Tells you the colour of a light apart from its brightness. |
| [cielab](#cielab) | Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. |
| [stackReflection](#stackreflection) | Tells you the size and phase of the reflected light wave from a stack of layers. |
| [stackTransmission](#stacktransmission) | Tells you the size and phase of the light wave that goes through a stack of layers. |
| [stackReflectance](#stackreflectance) | Tells you how much of the light a stack of layers reflects. |
| [stackTransmittance](#stacktransmittance) | Tells you how much of the light goes through a stack of layers. |
| [stackAbsorptance](#stackabsorptance) | Tells you how much of the light the layers absorb. |
| [tristimulus](#tristimulus) | Tells you the three colour values (X, Y and Z) of a film from its spectrum. |
| [tirPhaseShifts](#tirphaseshifts) | Tells you how total internal reflection changes the phase of S and P light. |
| [tirPhaseDifference](#tirphasedifference) | Tells you the phase difference between P and S light after total internal reflection. |
| [penetrationDepth](#penetrationdepth) | Tells you how far the light field reaches past a surface during total internal reflection. |
| [xyzFromCielab](#xyzfromcielab) | Tells you the XYZ colour values of a CIELAB colour. |
| [cielch](#cielch) | Tells you the lightness, chroma and hue of a CIELAB colour. |
| [deltaE76](#deltae76) | Tells you the distance between two colours in CIELAB. |
| [deltaE2000](#deltae2000) | Tells you the difference between two colours with the CIEDE2000 correction for the eye. |
| [stackEllipsometricAngles](#stackellipsometricangles) | Tells you the ellipsometer angles of a stack of layers. |
| [rhoFromAngles](#rhofromangles) | Tells you the complex ratio of P reflection to S reflection from ellipsometer angles. |
| [ellipsometricNsc](#ellipsometricnsc) | Tells you three normalized values from ellipsometer angles. |
| [pseudoDielectricFromAngles](#pseudodielectricfromangles) | Tells you the apparent dielectric function from ellipsometer angles. |
| [filmPhaseThickness](#filmphasethickness) | Tells you how much phase a light wave gains in one pass through a film. |
| [filmExtremumWavelength](#filmextremumwavelength) | Tells you the wavelength of a film interference maximum or minimum. |
| [filmThicknessFromFringes](#filmthicknessfromfringes) | Tells you a film thickness from two adjacent fringes of the same kind. |
| [incoherentStackReflectance](#incoherentstackreflectance) | Tells you how much light a stack of thick layers reflects, with no fringes. |
| [incoherentStackTransmittance](#incoherentstacktransmittance) | Tells you how much light a stack of thick layers transmits, with no fringes. |
| [incoherentStackAbsorptance](#incoherentstackabsorptance) | Tells you how much light a stack of thick layers absorbs, with no fringes. |
| [idealArIndex](#idealarindex) | Tells you the ideal index of a single layer that removes reflection. |
| [quarterWaveArReflectance](#quarterwavearreflectance) | Tells you how much a quarter-wave antireflection film reflects. |
| [vCoatThicknesses](#vcoatthicknesses) | Tells you the thicknesses of two layers that remove reflection at one wavelength. |
| [stackLayerAbsorptance](#stacklayerabsorptance) | Tells you how much light one layer in a stack absorbs. |
| [stackLayerAbsorptances](#stacklayerabsorptances) | Tells you how much light each layer in a stack absorbs. |
| [stackFluxAt](#stackfluxat) | Tells you the net light power at a depth inside a layer. |
| [stackAbsorptionDensity](#stackabsorptiondensity) | Tells you how much light a small part of a layer absorbs per unit depth. |
| [roughReflection](#roughreflection) | Tells you how surface roughness changes the reflected at one boundary. |
| [debyeWallerReflection](#debyewallerreflection) | Tells you how surface roughness changes the reflected at one boundary. |
| [roughTransmission](#roughtransmission) | Tells you how surface roughness changes the transmitted at one boundary. |
| [roughInterfaceReflectance](#roughinterfacereflectance) | Tells you how surface roughness changes the reflected power at one boundary. |

### load

**In plain words:** Loads the optical functions before you call them.

**Call:** `await load(source?)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| source | `ArrayBuffer` or `ArrayBufferView` or `WebAssembly.Module`; optional | bytes | Compiled module or binary | Must be a valid compatible WebAssembly module; omit to load the packaged binary |

**Result:** `Promise<ThinfilmModule>`. Its fields are `version: string`, `exports: WebAssembly.Exports & {memory: WebAssembly.Memory}`, `functionNames: readonly string[]`, `f64: Functions` and `f32: Functions`.
`functionNames` lists the raw names for `call`. `exports` gives direct access to the module.

**Errors:** The promise rejects if the file cannot be read or fetched. Correct the asset path and server response.
Invalid bytes can give `WebAssembly.CompileError`; an incompatible module can give `WebAssembly.LinkError` or `TypeError`. Supply the packaged binary.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(m.version);
```

```text
0.1.1
```

**Method:** It compiles and instantiates a WebAssembly module with no imports.

### call

**In plain words:** Calls an optical function with a flat list of numbers.

**Call:** `m.f64.call(name, args)` or `m.f32.call(name, args)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| name | `string` | none | Raw function name, such as `brewster_angle` | Must occur in `m.functionNames` |
| args | `NumericArray` | units of the named function | Flat numeric input slots | Correct count and order; at most 16777216 slots; core limits still apply |

**Result:** `readonly number[]`, a frozen array of numeric result slots.
Complex results have `[re, im]` slots. Other arrays use the order in the named function section.

**Errors:** `bad_call` for an unknown name, wrong slot count or malformed slots. Correct the name and numeric layout.
`invalid_input` and `no_value` follow the named function's limits. Correct those inputs as that function describes.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.call('brewster_angle', [1, 1.5])));
```

```text
[0.982793723247329]
```

**Method:** It sends flat numeric slots to the numbered module function.

### normalIndex

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Call:** `m.f64.normalIndex(index, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| index | `Complex` | none | complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |

**Result:** `Complex`. A complex number: the index of the wave along the normal. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.normalIndex({re: 1.5, im: 0}, 0)));
console.log(JSON.stringify(m.f32.normalIndex({re: 1.5, im: 0}, 0)));
```

```text
{"re":1.5,"im":0}
{"re":1.5,"im":0}
```

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### fresnelReflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Call:** `m.f64.fresnelReflection(polarization, incident, transmitted, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| incident | `Complex` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |

**Result:** `Complex`. A complex number: the Fresnel amplitude reflection coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.fresnelReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
console.log(JSON.stringify(m.f32.fresnelReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
```

```text
{"re":-0.2,"im":0}
{"re":-0.20000000298023224,"im":0}
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### fresnelTransmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Call:** `m.f64.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| incident | `Complex` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |

**Result:** `Complex`. A complex number: the Fresnel amplitude transmission coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.fresnelTransmission(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
console.log(JSON.stringify(m.f32.fresnelTransmission(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
```

```text
{"re":0.8,"im":0}
{"re":0.800000011920929,"im":0}
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### interfaceReflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Call:** `m.f64.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| incident | `Complex` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.interfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
console.log(JSON.stringify(m.f32.interfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
```

```text
0.04000000000000001
0.04000000283122063
```

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

### interfaceTransmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Call:** `m.f64.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| incident | `Complex` | none | complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.interfaceTransmittance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
console.log(JSON.stringify(m.f32.interfaceTransmittance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)));
```

```text
0.9600000000000002
0.9600000381469727
```

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### brewsterAngle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Call:** `m.f64.brewsterAngle(incident, transmitted)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | real refractive index of the first medium. No unit. A finite number above 0. | Finite; > 0 |
| transmitted | `number` | none | real refractive index of the second medium. No unit. A finite number above 0. | Finite; > 0 |

**Result:** `number`. The angle in radians, above 0 and below pi/2.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.brewsterAngle(1, 1.5)));
console.log(JSON.stringify(m.f32.brewsterAngle(1, 1.5)));
```

```text
0.982793723247329
0.9827937483787537
```

**Method:** It takes the arctangent of the ratio of the two indices.

### criticalAngle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Call:** `m.f64.criticalAngle(incident, transmitted)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | real refractive index of the first medium. No unit. A finite number above 0. | Finite; > 0 |
| transmitted | `number` | none | real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`. | Finite; > 0 |

**Result:** `number`. The angle in radians, above 0 and below pi/2.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.criticalAngle(1.5, 1)));
console.log(JSON.stringify(m.f32.criticalAngle(1.5, 1)));
```

```text
0.7297276562269663
0.7297276258468628
```

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### refractionAngle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Call:** `m.f64.refractionAngle(incident, transmitted, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | real refractive index of the first medium. No unit. A finite number above 0. | Finite; > 0 |
| transmitted | `number` | none | real refractive index of the second medium. No unit. A finite number above 0. | Finite; > 0 |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. The angle of the bent ray in radians, from the normal.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.refractionAngle(1, 1.5, 0.5)));
console.log(JSON.stringify(m.f32.refractionAngle(1, 1.5, 0.5)));
```

```text
0.32532528522279924
0.32532528042793274
```

**Method:** It uses Snell's law, which links the two angles and the two indices.

### filmReflection

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Call:** `m.f64.filmReflection(polarization, ambient, film, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| film | `Layer` | length for thickness; none for index | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `Complex`. A complex number: the amplitude reflection coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmReflection(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.filmReflection(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
```

```text
{"re":-0.14701418991324913,"im":-0.008452123300736173}
{"re":-0.14701421558856964,"im":-0.008452112786471844}
```

**Method:** It adds the reflections inside the film with the Airy formula.

### filmTransmission

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Call:** `m.f64.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| film | `Layer` | length for thickness; none for index | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `Complex`. A complex number: the amplitude transmission coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmTransmission(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.filmTransmission(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
```

```text
{"re":0.07306709741744212,"im":0.7737661461115678}
{"re":0.07306700944900513,"im":0.7737661600112915}
```

**Method:** It adds the transmitted waves inside the film with the Airy formula.

### filmReflectance

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Call:** `m.f64.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| film | `Layer` | length for thickness; none for index | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1: the share of the light power that is reflected.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmReflectance(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.filmReflectance(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
```

```text
0.02168461042413973
0.021684616804122925
```

**Method:** It takes the square of the size of the Airy reflection coefficient.

### filmTransmittance

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Call:** `m.f64.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| film | `Layer` | length for thickness; none for index | one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength. | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1: the share of the light power that goes through.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmTransmittance(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.filmTransmittance(0, 1, {index: {re: 1.38, im: 0}, thickness: 100}, {re: 1.5, im: 0}, 550, 0.5)));
```

```text
0.97831538957586
0.9783153533935547
```

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### internalTransmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Call:** `m.f64.internalTransmittance(layer, tangentialIndex, wavelength)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| layer | `Layer` | length for thickness; none for index | a layer with a complex index and a thickness (limits as for a film). | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. | Finite; >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.internalTransmittance({index: {re: 1.38, im: 0}, thickness: 100}, 0, 550)));
console.log(JSON.stringify(m.f32.internalTransmittance({index: {re: 1.38, im: 0}, thickness: 100}, 0, 550)));
```

```text
1
1
```

**Method:** It takes the exponential of minus the absorption along the path in the layer.

### cascadeReflectance

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `m.f64.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| frontReflectance | `number` | none | reflectance of the front surface from outside. A finite number from 0 to 1. | Finite; 0 to 1 |
| frontTransmittance | `number` | none | transmittance of the front surface from outside. A finite number from 0 to 1. | Finite; 0 to 1 |
| frontReflectanceBack | `number` | none | reflectance of the front surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| frontTransmittanceBack | `number` | none | transmittance of the front surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| backReflectance | `number` | none | reflectance of the back surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| internal | `number` | none | internal transmittance of the layer. A finite number from 0 to 1. | Finite; 0 to 1 |

**Result:** `number`. A number: the total reflectance.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is not finite or is outside 0 to 1. The result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.cascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)));
console.log(JSON.stringify(m.f32.cascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)));
```

```text
0.06989858857078775
0.0698985829949379
```

**Method:** It adds the power of all bounces between the two surfaces.

### cascadeTransmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:** `m.f64.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| frontTransmittance | `number` | none | transmittance of the front surface from outside. A finite number from 0 to 1. | Finite; 0 to 1 |
| frontReflectanceBack | `number` | none | reflectance of the front surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| backReflectance | `number` | none | reflectance of the back surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| backTransmittance | `number` | none | transmittance of the back surface from inside. A finite number from 0 to 1. | Finite; 0 to 1 |
| internal | `number` | none | internal transmittance of the layer. A finite number from 0 to 1. | Finite; 0 to 1 |

**Result:** `number`. A number: the total transmittance.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is not finite or is outside 0 to 1. The result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.cascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9)));
console.log(JSON.stringify(m.f32.cascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9)));
```

```text
0.8305163491885483
0.8305162787437439
```

**Method:** It adds the power of all bounces between the two surfaces.

### slabReflectance

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Call:** `m.f64.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| slab | `Layer` | length for thickness; none for index | the plate, with a complex index and a thickness (limits as for a film). | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| exit | `number` | none | refractive index of the medium behind the plate. No unit. A finite number above 0. | Finite; > 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.slabReflectance(0, 1, {index: {re: 1.5, im: 0.001}, thickness: 10000}, 1, 550, 0.5)));
console.log(JSON.stringify(m.f32.slabReflectance(0, 1, {index: {re: 1.5, im: 0.001}, thickness: 10000}, 1, 550, 0.5)));
```

```text
0.08678369315398543
0.08678368479013443
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### slabTransmittance

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Call:** `m.f64.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| slab | `Layer` | length for thickness; none for index | the plate, with a complex index and a thickness (limits as for a film). | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| exit | `number` | none | refractive index of the medium behind the plate. No unit. A finite number above 0. | Finite; > 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.slabTransmittance(0, 1, {index: {re: 1.5, im: 0.001}, thickness: 10000}, 1, 550, 0.5)));
console.log(JSON.stringify(m.f32.slabTransmittance(0, 1, {index: {re: 1.5, im: 0.001}, thickness: 10000}, 1, 550, 0.5)));
```

```text
0.7016444532539104
0.7016445398330688
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### pseudoDielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Call:** `m.f64.pseudoDielectric(rP, rS, ambient, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| rP | `Complex` | none | complex reflection coefficient for P light. Finite parts. | Finite re and im; zero limits are in Errors |
| rS | `Complex` | none | complex reflection coefficient for S light. Finite parts. It is not 0. | Finite re and im; zero limits are in Errors |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| angle | `number` | rad | angle of incidence in radians. Above 0 and less than pi/2. | Finite; 0 < angle < pi/2 |

**Result:** `Complex`. A complex number: the pseudo dielectric function. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: A part is not finite. `rS` is 0 or `r_p / r_s` is -1. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.pseudoDielectric({re: 0.1, im: 0.05}, {re: -0.2, im: 0.02}, 1, 0.5)));
console.log(JSON.stringify(m.f32.pseudoDielectric({re: 0.1, im: 0.05}, {re: -0.2, im: 0.02}, 1, 0.5)));
```

```text
{"re":0.29239032175795754,"im":0.4137915266417819}
{"re":0.2923903465270996,"im":0.4137914478778839}
```

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### quarterWaveThickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Call:** `m.f64.quarterWaveThickness(index, wavelength, tangentialIndex)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| index | `number` | none | refractive index of the layer. No unit. A finite number above 0. | Finite; > 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| tangentialIndex | `number` | none | the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`. | Finite; >= 0 |

**Result:** `number`. The thickness, in the same length unit as the wavelength.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. `tangentialIndex` is equal to or more than `index`. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.quarterWaveThickness(1.38, 550, 0)));
console.log(JSON.stringify(m.f32.quarterWaveThickness(1.38, 550, 0)));
```

```text
99.6376811594203
99.63768005371094
```

**Method:** It divides the wavelength by four times the normal index.

### braggReflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Call:** `m.f64.braggReflectance(high, low, pairs, ambient, substrate)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| high | `number` | none | index of the high-index layer, next to the ambient. A finite number above 0. | Finite; > 0 |
| low | `number` | none | index of the low-index layer. A finite number above 0. | Finite; > 0 |
| pairs | `number` | none | number of high and low layer pairs. A whole number, 0 or more. | Integer from 0 to 4294967295 |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| substrate | `number` | none | real refractive index of the substrate. A finite number above 0. | Finite; > 0 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.braggReflectance(2.1, 1.45, 8, 1, 1.5)));
console.log(JSON.stringify(m.f32.braggReflectance(2.1, 1.45, 8, 1, 1.5)));
```

```text
0.9929074271195606
0.9929074048995972
```

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### braggBandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Call:** `m.f64.braggBandwidth(high, low)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| high | `number` | none | index of the high-index layer. A finite number above 0. | Finite; > 0 |
| low | `number` | none | index of the low-index layer. A finite number above 0. | Finite; > 0 |

**Result:** `number`. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.braggBandwidth(2.1, 1.45)));
console.log(JSON.stringify(m.f32.braggBandwidth(2.1, 1.45)));
```

```text
0.2344510286194974
0.23445095121860504
```

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### ellipsometricAngles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Call:** `m.f64.ellipsometricAngles(rP, rS)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| rP | `Complex` | none | complex reflection coefficient for P light. Finite parts. It is not 0. | Finite re and im; zero limits are in Errors |
| rS | `Complex` | none | complex reflection coefficient for S light. Finite parts. It is not 0. | Finite re and im; zero limits are in Errors |

**Result:** `EllipsometricAngles`. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: A part is not finite. `rP` or `rS` is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.ellipsometricAngles({re: 0.1, im: 0.05}, {re: -0.2, im: 0.02})));
console.log(JSON.stringify(m.f32.ellipsometricAngles({re: 0.1, im: 0.05}, {re: -0.2, im: 0.02})));
```

```text
[0.5076234328045056,-2.578276392097825]
[0.5076234340667725,-2.5782763957977295]
```

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Call:** `m.f64.chromaticity(xyz)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| xyz | `Triple` | colour coordinates | the three colour values `[X, Y, Z]`. Finite numbers. | Three finite numbers |

**Result:** `Chromaticity`. Two numbers `[x, y]`.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: A value is not finite. X + Y + Z is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.chromaticity([20, 30, 10])));
console.log(JSON.stringify(m.f32.chromaticity([20, 30, 10])));
```

```text
[0.3333333333333333,0.5]
[0.3333333432674408,0.5]
```

**Method:** It divides X and Y by the sum X + Y + Z.

### cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Call:** `m.f64.cielab(xyz, white)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| xyz | `Triple` | colour coordinates | the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more. | Three finite numbers; each >= 0 |
| white | `Triple` | colour coordinates | the colour values of the white light. Finite numbers above 0. | Three finite numbers; each > 0 |

**Result:** `Cielab`. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.cielab([20, 30, 10], [95, 100, 109])));
console.log(JSON.stringify(m.f32.cielab([20, 30, 10], [95, 100, 109])));
```

```text
[61.65422220953167,-37.2723004115833,43.68355235390686]
[61.65422058105469,-37.27230453491211,43.68355178833008]
```

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

### stackReflection

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Call:** `m.f64.stackReflection(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `Complex`. A complex number: the amplitude reflection coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackReflection(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackReflection(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
{"re":-0.3750821587617169,"im":-0.07659441531703697}
{"re":-0.3750821352005005,"im":-0.07659440487623215}
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stackTransmission

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Call:** `m.f64.stackTransmission(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `Complex`. A complex number: the amplitude transmission coefficient. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackTransmission(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackTransmission(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
{"re":-0.2544100202645032,"im":0.6362633625002311}
{"re":-0.2544100284576416,"im":0.636263370513916}
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stackReflectance

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Call:** `m.f64.stackReflectance(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackReflectance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackReflectance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
0.14655333027910855
0.14655330777168274
```

**Method:** It takes the square of the size of the stack reflection coefficient.

### stackTransmittance

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Call:** `m.f64.stackTransmittance(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackTransmittance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackTransmittance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
0.7604854385688249
0.7604854702949524
```

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### stackAbsorptance

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Call:** `m.f64.stackAbsorptance(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | the way the light wave swings. `0` (s) or `1` (p). | 0 for s; 1 for p |
| ambient | `number` | none | refractive index of the medium that the light comes from. No unit. A finite number above 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees). | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number from 0 to 1: one minus the reflectance minus the transmittance.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
0.09296123115206656
0.09296125173568726
```

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

### tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Call:** `m.f64.tristimulus(spectrum, xWeights, yWeights, zWeights)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| spectrum | `NumericArray` | none | reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers. | Nonempty finite numbers; all four arrays have equal length |
| xWeights | `NumericArray` | none | weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers. | Nonempty finite numbers; all four arrays have equal length |
| yWeights | `NumericArray` | none | the same for Y. | Nonempty finite numbers; all four arrays have equal length |
| zWeights | `NumericArray` | none | the same for Z. | Nonempty finite numbers; all four arrays have equal length |

**Result:** `Tristimulus`. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.tristimulus([0.2, 0.4, 0.3], [1, 2, 1], [1, 3, 1], [3, 1, 1])));
console.log(JSON.stringify(m.f32.tristimulus([0.2, 0.4, 0.3], [1, 2, 1], [1, 3, 1], [3, 1, 1])));
```

```text
[26,34,26]
[26,34,26]
```

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### tirPhaseShifts

**In plain words:** Tells you how total internal reflection changes the phase of S and P light. You need it to design a prism that changes polarization.

**Call:** `m.f64.tirPhaseShifts(incident, transmitted, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | Real refractive index of incident. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| transmitted | `number` | none | Real refractive index of transmitted. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `TirPhaseShifts`. Two numbers `[s, p]` in radians, the S and P reflection phases.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.tirPhaseShifts(1.5, 1, 0.9)));
console.log(JSON.stringify(m.f32.tirPhaseShifts(1.5, 1, 0.9)));
```

```text
[-1.1690391258045478,-1.9586010871416537]
[-1.1690391302108765,-1.9586009979248047]
```

**Method:** It takes the arguments of the S and P Fresnel reflection coefficients.

### tirPhaseDifference

**In plain words:** Tells you the phase difference between P and S light after total internal reflection. You need it to design a phase retarder.

**Call:** `m.f64.tirPhaseDifference(incident, transmitted, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | Real refractive index of incident. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| transmitted | `number` | none | Real refractive index of transmitted. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A number in radians: P phase minus S phase.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.tirPhaseDifference(1.5, 1, 0.9)));
console.log(JSON.stringify(m.f32.tirPhaseDifference(1.5, 1, 0.9)));
```

```text
-0.7895619613371059
-0.7895618677139282
```

**Method:** It subtracts the S reflection phase from the P reflection phase.

### penetrationDepth

**In plain words:** Tells you how far the light field reaches past a surface during total internal reflection. You need it to set the sensing depth of a surface sensor.

**Call:** `m.f64.penetrationDepth(incident, transmitted, angle, wavelength)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | `number` | none | Real refractive index of incident. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| transmitted | `number` | none | Real refractive index of transmitted. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |

**Result:** `number`. A length: the distance where the field amplitude falls to 1/e of its surface value.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The transmitted index is not less than the incident index, or the angle is not above the critical angle.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.penetrationDepth(1.5, 1, 0.9, 550)));
console.log(JSON.stringify(m.f32.penetrationDepth(1.5, 1, 0.9, 550)));
```

```text
141.88846313511613
141.88845825195312
```

**Method:** It divides the wavelength by 2 pi times the imaginary normal index.

### xyzFromCielab

**In plain words:** Tells you the XYZ colour values of a CIELAB colour. You need it to return a measured colour to XYZ.

**Call:** `m.f64.xyzFromCielab(lab, white)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |
| white | `Triple` | colour coordinates | [X, Y, Z]. Unit: colour coordinates. Limits: Three finite numbers; each > 0. | Three finite numbers; each > 0 |

**Result:** `Tristimulus`. Three numbers `[X, Y, Z]`, on the scale of the supplied white.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.xyzFromCielab([50, 20, -30], [95, 100, 109])));
console.log(JSON.stringify(m.f32.xyzFromCielab([50, 20, -30], [95, 100, 109])));
```

```text
[21.453675596375422,18.418651851244416,40.50892162962813]
[21.45367431640625,18.418649673461914,40.50892639160156]
```

**Method:** It applies the inverse CIE cube-root and linear formulas.

### cielch

**In plain words:** Tells you the lightness, chroma and hue of a CIELAB colour. You need it to describe a colour by its strength and hue.

**Call:** `m.f64.cielch(lab)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |

**Result:** `Cielch`. Three numbers `[L*, C*, h]`: lightness, chroma and hue; h is in radians from 0 to 2 pi.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.cielch([50, 20, -30])));
console.log(JSON.stringify(m.f32.cielch([50, 20, -30])));
```

```text
[50,36.05551275463989,5.3003915839322575]
[50,36.055511474609375,5.300391674041748]
```

**Method:** It uses the length and angle of the a* and b* coordinates.

### deltaE76

**In plain words:** Tells you the distance between two colours in CIELAB. You need it for a simple measure of colour difference.

**Call:** `m.f64.deltaE76(lab1, lab2)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab1 | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |
| lab2 | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |

**Result:** `number`. A number with no unit: the CIE 1976 colour difference.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.deltaE76([50, 20, -30], [51, 22, -28])));
console.log(JSON.stringify(m.f32.deltaE76([50, 20, -30], [51, 22, -28])));
```

```text
3
3
```

**Method:** It takes the Euclidean distance between the two CIELAB triples.

### deltaE2000

**In plain words:** Tells you the difference between two colours with the CIEDE2000 correction for the eye. You need it to compare small colour differences.

**Call:** `m.f64.deltaE2000(lab1, lab2)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab1 | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |
| lab2 | `Triple` | colour coordinates | [L*, a*, b*]. Unit: colour coordinates. Limits: Three finite numbers. | Three finite numbers |

**Result:** `number`. A number with no unit: the CIEDE2000 colour difference.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.deltaE2000([50, 20, -30], [51, 22, -28])));
console.log(JSON.stringify(m.f32.deltaE2000([50, 20, -30], [51, 22, -28])));
```

```text
2.393246447171783
2.393242835998535
```

**Method:** It uses CIEDE2000 with all three parametric factors set to 1.

### stackEllipsometricAngles

**In plain words:** Tells you the ellipsometer angles of a stack of layers. You need it to compare a coating design with a measurement.

**Call:** `m.f64.stackEllipsometricAngles(ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `EllipsometricAngles`. Two numbers `[psi, delta]` in radians; psi is from 0 to pi/2 and delta is from -pi to pi.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. Either reflection coefficient is zero.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackEllipsometricAngles(1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackEllipsometricAngles(1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
[0.649141166556353,-3.1048052809717537]
[0.6491411924362183,-3.1048052310943604]
```

**Method:** It converts the P and S stack reflection coefficients to ellipsometric angles.

### rhoFromAngles

**In plain words:** Tells you the complex ratio of P reflection to S reflection from ellipsometer angles. You need it to use measured angles in other formulas.

**Call:** `m.f64.rhoFromAngles(psi, delta)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | `number` | rad | Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2. | Finite; 0 <= psi < pi/2 |
| delta | `number` | rad | Ellipsometer phase difference. Unit: rad. Limits: Finite. | Finite |

**Result:** `Complex`. A complex number: the ratio rP/rS, with no unit. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.rhoFromAngles(0.4, 0.7)));
console.log(JSON.stringify(m.f32.rhoFromAngles(0.4, 0.7)));
```

```text
{"re":0.32337009018874485,"im":0.2723708695552778}
{"re":0.323370099067688,"im":0.272370845079422}
```

**Method:** It evaluates tan(psi) times exp(i delta).

### ellipsometricNsc

**In plain words:** Tells you three normalized values from ellipsometer angles. You need them to compare polarization measurements.

**Call:** `m.f64.ellipsometricNsc(psi, delta)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | `number` | rad | Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2. | Finite; 0 <= psi < pi/2 |
| delta | `number` | rad | Ellipsometer phase difference. Unit: rad. Limits: Finite. | Finite |

**Result:** `EllipsometricNsc`. Three numbers `[N, C, S]` with no unit; their squared values sum to 1.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.ellipsometricNsc(0.4, 0.7)));
console.log(JSON.stringify(m.f32.ellipsometricNsc(0.4, 0.7)));
```

```text
[0.6967067093471654,0.5486642016254414,0.4621334818051614]
[0.6967067122459412,0.5486642122268677,0.4621334671974182]
```

**Method:** It evaluates N = cos(2 psi), C = sin(2 psi) cos(delta) and S = sin(2 psi) sin(delta).

### pseudoDielectricFromAngles

**In plain words:** Tells you the apparent dielectric function from ellipsometer angles. You need it for a quick material check without a layer model.

**Call:** `m.f64.pseudoDielectricFromAngles(psi, delta, ambient, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | `number` | rad | Ellipsometer amplitude angle. Unit: rad. Limits: Finite; 0 <= psi < pi/2. | Finite; 0 <= psi < pi/2 |
| delta | `number` | rad | Ellipsometer phase difference. Unit: rad. Limits: Finite. | Finite |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 < angle < pi/2 |

**Result:** `Complex`. A complex number: the apparent dielectric function, with no unit. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The incidence angle is zero, or rho is -1.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.pseudoDielectricFromAngles(0.4, 0.7, 1, 0.5)));
console.log(JSON.stringify(m.f32.pseudoDielectricFromAngles(0.4, 0.7, 1, 0.5)));
```

```text
{"re":0.23762377125386133,"im":-0.018417962885609478}
{"re":0.23762378096580505,"im":-0.018417963758111}
```

**Method:** It converts the angles to rho and inverts the two-phase ellipsometry formula.

### filmPhaseThickness

**In plain words:** Tells you how much phase a light wave gains in one pass through a film. You need it to find an interference order.

**Call:** `m.f64.filmPhaseThickness(ambient, film, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| film | `Layer` | length for thickness; none for index | Layer index and thickness. Unit: length for thickness; none for index. Limits: index.re > 0, index.im >= 0, thickness >= 0; all finite. | index.re > 0, index.im >= 0, thickness >= 0; all finite |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `Complex`. A complex number in radians: its real part is phase and its imaginary part gives attenuation. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmPhaseThickness(1, {index: {re: 1.38, im: 0}, thickness: 100}, 550, 0.5)));
console.log(JSON.stringify(m.f32.filmPhaseThickness(1, {index: {re: 1.38, im: 0}, thickness: 100}, 550, 0.5)));
```

```text
{"re":1.4783129732197213,"im":0}
{"re":1.4783130884170532,"im":0}
```

**Method:** It evaluates beta = 2 pi times thickness times normal index divided by wavelength.

### filmExtremumWavelength

**In plain words:** Tells you the wavelength of a film interference maximum or minimum. You need it to place a fringe at a chosen wavelength.

**Call:** `m.f64.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| filmIndex | `number` | none | Real refractive index of filmIndex. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| thickness | `number` | length | Film thickness. Unit: length. Limits: Finite; >= 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| order | `number` | none | Interference order. Unit: none. Limits: Finite whole number; >= 1. | Finite whole number; >= 1; representable as a whole number in the selected precision |

**Result:** `number`. A wavelength in the thickness unit; odd and even orders give the two kinds of extrema.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The thickness is not positive. The film index is not greater than the ambient index times sin(angle).
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmExtremumWavelength(1, 1.5, 100, 0.5, 2)));
console.log(JSON.stringify(m.f32.filmExtremumWavelength(1, 1.5, 100, 0.5, 2)));
```

```text
284.2640429554234
284.2640380859375
```

**Method:** It evaluates wavelength = 4 times thickness times normal index divided by order.

### filmThicknessFromFringes

**In plain words:** Tells you a film thickness from two adjacent fringes of the same kind. You need it to measure a clear film from its spectrum.

**Call:** `m.f64.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| filmIndex | `number` | none | Real refractive index of filmIndex. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| wavelength1 | `number` | length | Vacuum wavelength | Finite; > 0; same unit as thickness |
| wavelength2 | `number` | length | Vacuum wavelength | Finite; > 0; same unit as thickness |

**Result:** `number`. A thickness in the wavelength unit, for constant index and orders that differ by 2.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The wavelengths are equal. The film index is not greater than the ambient index times sin(angle).
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.filmThicknessFromFringes(1, 1.5, 0.5, 600, 400)));
console.log(JSON.stringify(m.f32.filmThicknessFromFringes(1, 1.5, 0.5, 600, 400)));
```

```text
422.1427330463237
422.1427307128906
```

**Method:** It divides the product of the wavelengths by twice the normal index times their absolute difference.

### incoherentStackReflectance

**In plain words:** Tells you how much light a stack of thick layers reflects, with no fringes. You need it to calculate broad-band light through plates.

**Call:** `m.f64.incoherentStackReflectance(polarization, ambient, layers, exit, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| exit | `number` | none | Real refractive index of exit. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A power share with no unit.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.incoherentStackReflectance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
console.log(JSON.stringify(m.f32.incoherentStackReflectance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
```

```text
0.1765840565170613
0.17658406496047974
```

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### incoherentStackTransmittance

**In plain words:** Tells you how much light a stack of thick layers transmits, with no fringes. You need it to calculate broad-band light through plates.

**Call:** `m.f64.incoherentStackTransmittance(polarization, ambient, layers, exit, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| exit | `number` | none | Real refractive index of exit. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A power share with no unit.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.incoherentStackTransmittance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
console.log(JSON.stringify(m.f32.incoherentStackTransmittance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
```

```text
0.7138442271317195
0.7138442397117615
```

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### incoherentStackAbsorptance

**In plain words:** Tells you how much light a stack of thick layers absorbs, with no fringes. You need it to calculate broad-band light through plates.

**Call:** `m.f64.incoherentStackAbsorptance(polarization, ambient, layers, exit, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| exit | `number` | none | Real refractive index of exit. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `number`. A power share with no unit.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. An interface has no positive incident power, or the reflection series does not converge.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.incoherentStackAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
console.log(JSON.stringify(m.f32.incoherentStackAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], 1, 550, 0.5)));
```

```text
0.1095717163512192
0.10957169532775879
```

**Method:** It adds repeated reflections as powers from the exit side of the stack.

### idealArIndex

**In plain words:** Tells you the ideal index of a single layer that removes reflection. You need it to choose a material for a quarter-wave coating.

**Call:** `m.f64.idealArIndex(ambient, substrate)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| substrate | `number` | none | Real refractive index of substrate. Unit: none. Limits: Finite; > 0. | Finite; > 0 |

**Result:** `number`. A positive refractive index with no unit, for normal incidence.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.idealArIndex(1, 1.5)));
console.log(JSON.stringify(m.f32.idealArIndex(1, 1.5)));
```

```text
1.224744871391589
1.2247449159622192
```

**Method:** It takes the geometric mean of the ambient and substrate indices.

### quarterWaveArReflectance

**In plain words:** Tells you how much a quarter-wave antireflection film reflects. You need it to check a material at the design wavelength.

**Call:** `m.f64.quarterWaveArReflectance(ambient, film, substrate)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| film | `number` | none | Real refractive index of film. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| substrate | `number` | none | Real refractive index of substrate. Unit: none. Limits: Finite; > 0. | Finite; > 0 |

**Result:** `number`. A power share with no unit, for normal incidence.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.quarterWaveArReflectance(1, 1.38, 1.5)));
console.log(JSON.stringify(m.f32.quarterWaveArReflectance(1, 1.38, 1.5)));
```

```text
0.014110458641778432
0.014110449701547623
```

**Method:** It uses the quarter-wave single-film reflection formula.

### vCoatThicknesses

**In plain words:** Tells you the thicknesses of two layers that remove reflection at one wavelength. You need it to design a two-layer antireflection coating.

**Call:** `m.f64.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| outer | `number` | none | Real refractive index of outer. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| inner | `number` | none | Real refractive index of inner. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| substrate | `number` | none | Real refractive index of substrate. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |

**Result:** `CoatThicknesses`. Two lengths `[outer, inner]` in the wavelength unit, for normal incidence.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. No zero-reflection solution has both phases in (0, pi/2].
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.vCoatThicknesses(1, 2.2, 1.38, 4, 550)));
console.log(JSON.stringify(m.f32.vCoatThicknesses(1, 2.2, 1.38, 4, 550)));
```

```text
[38.355937833361644,22.042933613413886]
[38.355934143066406,22.042930603027344]
```

**Method:** It solves the two-layer zero-reflection equations for phases in (0, pi/2].

### stackLayerAbsorptance

**In plain words:** Tells you how much light one layer in a stack absorbs. You need it to find which layer heats up.

**Call:** `m.f64.stackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| layer | `number` | none | Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length. | Integer; 0 <= layer < layers.length |

**Result:** `number`. A power share with no unit for the selected layer.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The incident power is not positive.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackLayerAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0)));
console.log(JSON.stringify(m.f32.stackLayerAbsorptance(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0)));
```

```text
0.09296123115206634
0.09296119213104248
```

**Method:** It subtracts the flux at the bottom of the layer from the flux at its top.

### stackLayerAbsorptances

**In plain words:** Tells you how much light each layer in a stack absorbs. You need it to compare heat and loss across a coating.

**Call:** `m.f64.stackLayerAbsorptances(polarization, ambient, layers, substrate, wavelength, angle)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |

**Result:** `readonly number[]`. An array of power shares with no unit, one per layer in input order.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The incident power is not positive.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackLayerAbsorptances(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
console.log(JSON.stringify(m.f32.stackLayerAbsorptances(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5)));
```

```text
[0.09296123115206634]
[0.09296119213104248]
```

**Method:** It takes the difference of the top and bottom flux for each layer.

### stackFluxAt

**In plain words:** Tells you the net light power at a depth inside a layer. You need it to follow energy through a coating.

**Call:** `m.f64.stackFluxAt(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| layer | `number` | none | Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length. | Integer; 0 <= layer < layers.length |
| depth | `number` | length | Distance from the top of the selected layer. Unit: length. Limits: Finite; >= 0; <= layer thickness. | Finite; >= 0; <= layer thickness |

**Result:** `number`. A number with no unit: net power toward the substrate divided by incident power.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The incident power is not positive.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackFluxAt(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0, 50)));
console.log(JSON.stringify(m.f32.stackFluxAt(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0, 50)));
```

```text
0.8110358182589472
0.811035692691803
```

**Method:** It evaluates the normal Poynting flux from forward and backward waves.

### stackAbsorptionDensity

**In plain words:** Tells you how much light a small part of a layer absorbs per unit depth. You need it to locate heat inside a coating.

**Call:** `m.f64.stackAbsorptionDensity(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| ambient | `number` | none | Real refractive index of ambient. Unit: none. Limits: Finite; > 0. | Finite; > 0 |
| layers | `readonly Layer[]` | length for thickness; none for index | Layers from ambient to exit. Unit: length for thickness; none for index. Limits: Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed. | Each index.re > 0, index.im >= 0, thickness >= 0; all finite; [] allowed |
| substrate | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| angle | `number` | rad | Incidence angle from the normal. Unit: rad. Limits: Finite; 0 <= angle < pi/2. | Finite; 0 <= angle < pi/2 |
| layer | `number` | none | Zero-based layer index. Unit: none. Limits: Integer; 0 <= layer < layers.length. | Integer; 0 <= layer < layers.length |
| depth | `number` | length | Distance from the top of the selected layer. Unit: length. Limits: Finite; >= 0; <= layer thickness. | Finite; >= 0; <= layer thickness |

**Result:** `number`. A number in inverse length units: absorbed power per depth divided by incident power.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite. The incident power is not positive.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.stackAbsorptionDensity(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0, 50)));
console.log(JSON.stringify(m.f32.stackAbsorptionDensity(0, 1, [{index: {re: 1.8, im: 0.05}, thickness: 100}], {re: 1.5, im: 0}, 550, 0.5, 0, 50)));
```

```text
0.0008768162993885315
0.0008768161642365158
```

**Method:** It takes the negative depth derivative of the normalized normal flux.

### roughReflection

**In plain words:** Tells you how surface roughness changes the reflected at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Call:** `m.f64.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| incident | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0. | Finite; >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| roughness | `number` | length | Root mean square surface height. Unit: length. Limits: Finite; >= 0. | Finite; >= 0 |

**Result:** `Complex`. A complex amplitude coefficient with no unit. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.roughReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
console.log(JSON.stringify(m.f32.roughReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
```

```text
{"re":-0.19968702793702595,"im":0}
{"re":-0.19968703389167786,"im":0}
```

**Method:** It uses the Nevot-Croce reflection factor.

### debyeWallerReflection

**In plain words:** Tells you how surface roughness changes the reflected at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Call:** `m.f64.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| incident | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0. | Finite; >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| roughness | `number` | length | Root mean square surface height. Unit: length. Limits: Finite; >= 0. | Finite; >= 0 |

**Result:** `Complex`. A complex amplitude coefficient with no unit. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.debyeWallerReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
console.log(JSON.stringify(m.f32.debyeWallerReflection(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
```

```text
{"re":-0.19979129750262892,"im":0}
{"re":-0.1997912973165512,"im":0}
```

**Method:** It uses the Debye-Waller reflection factor.

### roughTransmission

**In plain words:** Tells you how surface roughness changes the transmitted at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Call:** `m.f64.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| incident | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0. | Finite; >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| roughness | `number` | length | Root mean square surface height. Unit: length. Limits: Finite; >= 0. | Finite; >= 0 |

**Result:** `Complex`. A complex amplitude coefficient with no unit. Fields: `re: number` is the real part; `im: number` is the imaginary part.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.roughTransmission(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
console.log(JSON.stringify(m.f32.roughTransmission(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
```

```text
{"re":0.8000522045695029,"im":0}
{"re":0.8000521659851074,"im":0}
```

**Method:** It uses the Nevot-Croce transmission factor.

### roughInterfaceReflectance

**In plain words:** Tells you how surface roughness changes the reflected power at one boundary. You need it to estimate the effect of a surface that is not smooth.

**Call:** `m.f64.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` or the same call on `m.f32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | `Polarization` | none | Direction in which the wave swings. Unit: none. Limits: 0 for s; 1 for p. | 0 for s; 1 for p |
| incident | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| transmitted | `Complex` | none | Complex refractive index; re = n, im = k. Unit: none. Limits: Finite re > 0; finite im >= 0. | Finite re > 0; finite im >= 0 |
| tangentialIndex | `number` | none | Ambient index times sine of incidence angle. Unit: none. Limits: Finite; >= 0. | Finite; >= 0 |
| wavelength | `number` | length | Vacuum wavelength. Unit: length. Limits: Finite; > 0; same unit as thickness. | Finite; > 0; same unit as thickness |
| roughness | `number` | length | Root mean square surface height. Unit: length. Limits: Finite; >= 0. | Finite; >= 0 |

**Result:** `number`. A power share with no unit.

**Errors:** `invalid_input` for a value outside the input limits. Correct the named input.
`no_value` for an undefined or nonfinite result. Conditions: An input is outside the limits above. A result is not finite.
Choose inputs that avoid these conditions. See [Errors](#errors) for malformed calls.

**Example:**

```js
import {load} from '@ricemath/thinfilm';
const m = await load();
console.log(JSON.stringify(m.f64.roughInterfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
console.log(JSON.stringify(m.f32.roughInterfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0, 550, 2)));
```

```text
0.03987490912632258
0.039874911308288574
```

**Method:** It uses the squared size of the Nevot-Croce reflection amplitude.

## Errors

The package exports `ThinfilmError` and the frozen `STATUS` object.
A rejected optical call throws `ThinfilmError`, which extends `Error`.
Its fields are `status: number`, `code: string`, `input: string` and `reason: string`.
`input` names the core argument, with underscores, such as `tangential_index`.
`reason` says why the call failed. Read these fields when you catch the error.

| Code | STATUS member and kind | Cause and correction |
|---|---|---|
| `invalid_input` | `INVALID_INPUT = 1` | A core input is outside its limits. Correct `input` as `reason` describes. |
| `no_value` | `NO_VALUE = 2` | The requested result is undefined or not finite. Change the physical inputs or their scale. |
| `null_pointer` | `NULL_POINTER = 3` | A low-level pointer is null. Use the named wrapper calls with the packaged module. |
| `panic` | `PANIC = 4` | A captured internal failure. Report the inputs and package version. |
| `unknown_error` | `UNKNOWN_ERROR = 5` | An unknown internal failure. Report the inputs and package version. |
| `bad_call` | `BAD_CALL = 100` | Wrong function name, shape, count or integer encoding. Use the declared call signature. |

`STATUS.OK` is 0. A successful call returns a value.
For `invalid_input`, `status` is 1 plus 256 times the one-based argument position.
For example, a negative incident index gives `status = 257` and `input = 'incident'`.
A module trap throws `WebAssembly.RuntimeError`. It is not a `ThinfilmError`.
Some invalid JavaScript shapes can throw `TypeError` before a module call.
Use the TypeScript types and the input tables to correct those shapes.

## Number types

All inputs and outputs use JavaScript `number`, a 64-bit floating-point value.
`m.f64` calculates with 64-bit values. `m.f32` rounds inputs and calculates with 32-bit values.
Its results are still JavaScript numbers. A finite JavaScript number can overflow when rounded to f32.
Counts and indices must be nonnegative integers in range. They are decoded before f32 rounding.
Use one length unit throughout a call. Angles use radians. Indices have no unit.
Use one module instance per thread. The same inputs give the same result bits on every platform.

## Accuracy

The original 30 functions were compared with independent 60-digit calculations from mpmath.
They were also compared with NumPy 64-bit formulas and checked with physical identities.
The largest recorded scaled error was 46.499 for f64 and 28.494 for f32, both for film transmittance.
A scaled error divides the absolute error by machine epsilon times the input-sensitive scale.
Machine epsilon is the spacing above 1: 2^-52 for f64 and 2^-23 for f32.
The scale includes the result size and its change with each input.
The respective allowed scaled errors for that function are 256 and 128.
These numbers are not percentages or a bound on relative error for every input.
The [accuracy report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) records these measurements.
The WebAssembly tests compare all 58 functions with the native library, including exact result bits and error fields, in both precisions.

## Release notes

### 0.1.1 — 2026-12-11

- `@ricemath/thinfilm` 0.1.1 is on npm.
- JavaScript and TypeScript can call every function through WebAssembly in f64 and f32.

Read the full [release notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

## Technical notes

The JavaScript wrapper computes no optical formulas.
Every numerical result comes from the packaged `thinfilm.wasm` file.
`load()` with no argument uses `new URL('thinfilm.wasm', import.meta.url)`.
Node reads the file with `node:fs/promises`. A browser uses `fetch`.
A bundler can move the binary. In that case, pass its bytes to `load()`.
Typed-array views keep their byte offset. A compiled `WebAssembly.Module` is also accepted.
The raw `call` layout and the build and replay commands are in the [WebAssembly reference](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/wasm.md).
The gate runs every JavaScript and TypeScript example above and compares its printed output.
It replays the browser asset request under Node with the same binary.
The package includes `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
