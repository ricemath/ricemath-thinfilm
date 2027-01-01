# @ricemath/thinfilm, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This package gives you the same functions in JavaScript and TypeScript. It runs the library as a WebAssembly module. The JavaScript wrapper computes nothing: every number comes from the packaged `thinfilm.wasm` file.

## Install

```sh
npm install @ricemath/thinfilm
```

- Version 0.1.1 is on npm (released 2026-12-11).
- Use Node 22 or later, or a browser that supports WebAssembly and ES modules.
- The package is an ES module only. It works on every platform that runs Node 22 or a modern browser. The numbers are the same on every platform.
- The package has its own TypeScript types in `thinfilm.d.ts`. You need no `@types` package.

Import line:

```js
import {load, ThinfilmError, STATUS} from '@ricemath/thinfilm';
```

## Quick start

`load()` reads the WebAssembly file and gives you the module object `m`.
It has `version`, `f64` (double precision), `f32` (single precision), `exports` and `functionNames`.

### Node

```js
import {load, ThinfilmError} from '@ricemath/thinfilm';

const m = await load();
console.log(m.version); // 0.1.2
console.log(m.f64.brewsterAngle(1, 1.5)); // 0.982793723247329
console.log(m.f64.interfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)); // 0.04000000000000001
try {
  m.f64.brewsterAngle(-1, 1.5);
} catch (e) {
  if (e instanceof ThinfilmError) console.log(e.code, e.input); // invalid_input incident
}
```

### Browser

`load()` with no argument reads `thinfilm.wasm` from the folder of `thinfilm.js`.
It uses `new URL('thinfilm.wasm', import.meta.url)`.
Node reads the file with `node:fs/promises`.
A browser uses `fetch`.
A bundler can move the `.wasm` file.
Then give the bytes to `load()`.
The bytes can be an `ArrayBuffer` or a typed-array view.
You can also give a compiled `WebAssembly.Module`.

```js
import {load} from '@ricemath/thinfilm';

const bytes = await (await fetch('/assets/thinfilm.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

All function sections below use `m` from `await load()`.
The objects `m.f64` and `m.f32` have the same members.
Arguments are positional, in the order of `thinfilm.d.ts`.
A complex number is `{re, im}`.
A layer is `{index: {re, im}, thickness}`.
`call(name, args)` is a raw call: it takes the snake_case function name and a flat array of numbers, and returns the result numbers.
The wrapper checks no input: the module does, and the error is a `ThinfilmError`.

Index of functions:

- [`normalIndex`](#normalindex)
- [`fresnelReflection`](#fresnelreflection)
- [`fresnelTransmission`](#fresneltransmission)
- [`interfaceReflectance`](#interfacereflectance)
- [`interfaceTransmittance`](#interfacetransmittance)
- [`brewsterAngle`](#brewsterangle)
- [`criticalAngle`](#criticalangle)
- [`refractionAngle`](#refractionangle)
- [`filmReflection`](#filmreflection)
- [`filmTransmission`](#filmtransmission)
- [`filmReflectance`](#filmreflectance)
- [`filmTransmittance`](#filmtransmittance)
- [`internalTransmittance`](#internaltransmittance)
- [`cascadeReflectance`](#cascadereflectance)
- [`cascadeTransmittance`](#cascadetransmittance)
- [`slabReflectance`](#slabreflectance)
- [`slabTransmittance`](#slabtransmittance)
- [`pseudoDielectric`](#pseudodielectric)
- [`quarterWaveThickness`](#quarterwavethickness)
- [`braggReflectance`](#braggreflectance)
- [`braggBandwidth`](#braggbandwidth)
- [`ellipsometricAngles`](#ellipsometricangles)
- [`chromaticity`](#chromaticity)
- [`cielab`](#cielab)
- [`stackReflection`](#stackreflection)
- [`stackTransmission`](#stacktransmission)
- [`stackReflectance`](#stackreflectance)
- [`stackTransmittance`](#stacktransmittance)
- [`stackAbsorptance`](#stackabsorptance)
- [`tristimulus`](#tristimulus)
- [`tirPhaseShifts`](#tirphaseshifts)
- [`tirPhaseDifference`](#tirphasedifference)
- [`penetrationDepth`](#penetrationdepth)
- [`xyzFromCielab`](#xyzfromcielab)
- [`cielch`](#cielch)
- [`deltaE76`](#deltae76)
- [`deltaE2000`](#deltae2000)
- [`stackEllipsometricAngles`](#stackellipsometricangles)
- [`rhoFromAngles`](#rhofromangles)
- [`ellipsometricNsc`](#ellipsometricnsc)
- [`pseudoDielectricFromAngles`](#pseudodielectricfromangles)
- [`filmPhaseThickness`](#filmphasethickness)
- [`filmExtremumWavelength`](#filmextremumwavelength)
- [`filmThicknessFromFringes`](#filmthicknessfromfringes)
- [`incoherentStackReflectance`](#incoherentstackreflectance)
- [`incoherentStackTransmittance`](#incoherentstacktransmittance)
- [`incoherentStackAbsorptance`](#incoherentstackabsorptance)
- [`idealArIndex`](#idealarindex)
- [`quarterWaveArReflectance`](#quarterwavearreflectance)
- [`vCoatThicknesses`](#vcoatthicknesses)
- [`stackLayerAbsorptance`](#stacklayerabsorptance)
- [`stackLayerAbsorptances`](#stacklayerabsorptances)
- [`stackFluxAt`](#stackfluxat)
- [`stackAbsorptionDensity`](#stackabsorptiondensity)
- [`roughReflection`](#roughreflection)
- [`debyeWallerReflection`](#debyewallerreflection)
- [`roughTransmission`](#roughtransmission)
- [`roughInterfaceReflectance`](#roughinterfacereflectance)

### `normalIndex`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `m.f64.normalIndex(index, tangentialIndex)`, or `m.f32.normalIndex(index, tangentialIndex)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `Complex` | none | Complex refractive index (n + i k). | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `Complex`. A complex number: the index of the wave along the normal.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The result is not finite.
- **Example:**

  ```js
  const n = {re: 1.5, im: 0.1};
  console.log(m.f64.normalIndex(n, 0.5));
  ```

  ```text
  { re: 1.4146529653586772, im: 0.10603307219023032 }
  ```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnelReflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `m.f64.fresnelReflection(polarization, incident, transmitted, tangentialIndex)`, or `m.f32.fresnelReflection(polarization, incident, transmitted, tangentialIndex)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `Complex`. A complex number: the Fresnel amplitude reflection coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.fresnelReflection(0, air, glass, 0));
  ```

  ```text
  { re: -0.2, im: 0 }
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnelTransmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `m.f64.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)`, or `m.f32.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `Complex`. A complex number: the Fresnel amplitude transmission coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.fresnelTransmission(0, air, glass, 0));
  ```

  ```text
  { re: 0.8, im: 0 }
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interfaceReflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `m.f64.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)`, or `m.f32.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.interfaceReflectance(0, air, glass, 0));
  ```

  ```text
  0.04000000000000001
  ```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interfaceTransmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `m.f64.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)`, or `m.f32.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.interfaceTransmittance(0, air, glass, 0));
  ```

  ```text
  0.9600000000000002
  ```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `brewsterAngle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `m.f64.brewsterAngle(incident, transmitted)`, or `m.f32.brewsterAngle(incident, transmitted)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. |

- **Result:** `number`. The angle in radians, above 0 and below pi/2.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.brewsterAngle(1, 1.5));
  ```

  ```text
  0.982793723247329
  ```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `criticalAngle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `m.f64.criticalAngle(incident, transmitted)`, or `m.f32.criticalAngle(incident, transmitted)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. Less than `incident`. |

- **Result:** `number`. The angle in radians, above 0 and below pi/2.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.criticalAngle(1.5, 1));
  ```

  ```text
  0.7297276562269663
  ```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refractionAngle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `m.f64.refractionAngle(incident, transmitted, angle)`, or `m.f32.refractionAngle(incident, transmitted, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. The angle of the bent ray in radians, from the normal.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.refractionAngle(1, 1.5, 0.5));
  ```

  ```text
  0.32532528522279924
  ```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `filmReflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `m.f64.filmReflection(polarization, ambient, film, substrate, wavelength, angle)`, or `m.f32.filmReflection(polarization, ambient, film, substrate, wavelength, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer` | thickness in the length unit of `wavelength` | One layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the amplitude reflection coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const film = {index: {re: 1.38, im: 0}, thickness: 100};
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.filmReflection(0, 1, film, glass, 550, 0));
  ```

  ```text
  { re: -0.11225640758640039, im: 0.0005458124427366872 }
  ```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `filmTransmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `m.f64.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)`, or `m.f32.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer` | thickness in the length unit of `wavelength` | One layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the amplitude transmission coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const film = {index: {re: 1.38, im: 0}, thickness: 100};
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.filmTransmission(0, 1, film, glass, 550, 0));
  ```

  ```text
  { re: -0.0046752421576884105, im: 0.8059666381093913 }
  ```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `filmReflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `m.f64.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)`, or `m.f32.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer` | thickness in the length unit of `wavelength` | One layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const film = {index: {re: 1.38, im: 0}, thickness: 100};
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.filmReflectance(0, 1, film, glass, 550, 0));
  ```

  ```text
  0.012601798955426697
  ```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `filmTransmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `m.f64.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)`, or `m.f32.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer` | thickness in the length unit of `wavelength` | One layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that goes through.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.
- **Example:**

  ```js
  const film = {index: {re: 1.38, im: 0}, thickness: 100};
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.filmTransmittance(0, 1, film, glass, 550, 0));
  ```

  ```text
  0.9873982010445731
  ```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `internalTransmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `m.f64.internalTransmittance(layer, tangentialIndex, wavelength)`, or `m.f32.internalTransmittance(layer, tangentialIndex, wavelength)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layer` | `Layer` | thickness in the length unit of `wavelength` | The absorbing layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const layer = {index: {re: 1.5, im: 0.001}, thickness: 1000};
  console.log(m.f64.internalTransmittance(layer, 0, 550));
  ```

  ```text
  0.9774110911822652
  ```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `cascadeReflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `m.f64.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)`, or `m.f32.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frontReflectance` | `number` | none | Power reflectance of the front part, seen from the front. | 0 to 1. |
  | `frontTransmittance` | `number` | none | Power transmittance of the front part, seen from the front. | 0 to 1. |
  | `frontReflectanceBack` | `number` | none | Power reflectance of the front part, seen from the back. | 0 to 1. |
  | `frontTransmittanceBack` | `number` | none | Power transmittance of the front part, seen from the back. | 0 to 1. |
  | `backReflectance` | `number` | none | Power reflectance of the back part. | 0 to 1. |
  | `internal` | `number` | none | Internal transmittance of the layer between the parts. | 0 to 1. |

- **Result:** `number`. A number: the total reflectance.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is not finite or is outside 0 to 1. The result is not finite.
- **Example:**

  ```js
  console.log(m.f64.cascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9));
  ```

  ```text
  0.06989858857078775
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascadeTransmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `m.f64.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)`, or `m.f32.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frontTransmittance` | `number` | none | Power transmittance of the front part, seen from the front. | 0 to 1. |
  | `frontReflectanceBack` | `number` | none | Power reflectance of the front part, seen from the back. | 0 to 1. |
  | `backReflectance` | `number` | none | Power reflectance of the back part. | 0 to 1. |
  | `backTransmittance` | `number` | none | Power transmittance of the back part. | 0 to 1. |
  | `internal` | `number` | none | Internal transmittance of the layer between the parts. | 0 to 1. |

- **Result:** `number`. A number: the total transmittance.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is not finite or is outside 0 to 1. The result is not finite.
- **Example:**

  ```js
  console.log(m.f64.cascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9));
  ```

  ```text
  0.8305163491885483
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slabReflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `m.f64.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)`, or `m.f32.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `slab` | `Layer` | thickness in the length unit of `wavelength` | One thick layer: `{index, thickness}`. | Same limits as a film layer. |
  | `exit` | `number` | none | Refractive index of the medium after the last layer. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const slab = {index: {re: 1.5, im: 0}, thickness: 1000000};
  console.log(m.f64.slabReflectance(0, 1, slab, 1, 550, 0));
  ```

  ```text
  0.07692307692307696
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slabTransmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `m.f64.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)`, or `m.f32.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `slab` | `Layer` | thickness in the length unit of `wavelength` | One thick layer: `{index, thickness}`. | Same limits as a film layer. |
  | `exit` | `number` | none | Refractive index of the medium after the last layer. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const slab = {index: {re: 1.5, im: 0}, thickness: 1000000};
  console.log(m.f64.slabTransmittance(0, 1, slab, 1, 550, 0));
  ```

  ```text
  0.9230769230769234
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `pseudoDielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `m.f64.pseudoDielectric(rP, rS, ambient, angle)`, or `m.f32.pseudoDielectric(rP, rS, ambient, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rP` | `Complex` | none | Complex reflection coefficient for P light. | Finite parts. |
  | `rS` | `Complex` | none | Complex reflection coefficient for S light. | Finite parts. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of incidence. | Above 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the pseudo dielectric function.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: a part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.
- **Example:**

  ```js
  const rP = {re: 0.1, im: 0.05};
  const rS = {re: -0.3, im: 0.1};
  console.log(m.f64.pseudoDielectric(rP, rS, 1, 1));
  ```

  ```text
  { re: 2.9751013496279377, im: 3.847077701692261 }
  ```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `quarterWaveThickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `m.f64.quarterWaveThickness(index, wavelength, tangentialIndex)`, or `m.f32.quarterWaveThickness(index, wavelength, tangentialIndex)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index` | `number` | none | Complex refractive index (n + i k). | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |

- **Result:** `number`. The thickness, in the same length unit as the wavelength.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.quarterWaveThickness(1.38, 550, 0));
  ```

  ```text
  99.6376811594203
  ```

- **Method:** It divides the wavelength by four times the normal index.

### `braggReflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `m.f64.braggReflectance(high, low, pairs, ambient, substrate)`, or `m.f32.braggReflectance(high, low, pairs, ambient, substrate)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `number` | none | Real refractive index of the high-index layer. | Finite and above 0. |
  | `low` | `number` | none | Real refractive index of the low-index layer. | Finite and above 0. |
  | `pairs` | `number` | none | Number of high/low pairs. | A whole number, 0 or more. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `substrate` | `number` | none | Real refractive index of the substrate. | Finite and above 0. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.braggReflectance(2.35, 1.46, 5, 1, 1.52));
  ```

  ```text
  0.9777061888328861
  ```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `braggBandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `m.f64.braggBandwidth(high, low)`, or `m.f32.braggBandwidth(high, low)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `high` | `number` | none | Real refractive index of the high-index layer. | Finite and above 0. |
  | `low` | `number` | none | Real refractive index of the low-index layer. | Finite and above 0. |

- **Result:** `number`. The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.braggBandwidth(2.35, 1.46));
  ```

  ```text
  0.3001969882758364
  ```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### `ellipsometricAngles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `m.f64.ellipsometricAngles(rP, rS)`, or `m.f32.ellipsometricAngles(rP, rS)` for single precision. It returns `EllipsometricAngles`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rP` | `Complex` | none | Complex reflection coefficient for P light. | Finite parts. |
  | `rS` | `Complex` | none | Complex reflection coefficient for S light. | Finite parts. |

- **Result:** `EllipsometricAngles`. Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: a part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.
- **Example:**

  ```js
  const rP = {re: 0.1, im: 0.05};
  const rS = {re: -0.3, im: 0.1};
  console.log(m.f64.ellipsometricAngles(rP, rS));
  ```

  ```text
  [ 0.3398369094541219, -2.356194490192345 ]
  ```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `m.f64.chromaticity(xyz)`, or `m.f32.chromaticity(xyz)` for single precision. It returns `Chromaticity`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `Triple` | none | The colour values `[X, Y, Z]`. | Finite numbers. |

- **Result:** `Chromaticity`. Two numbers `[x, y]`.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: a value is not finite. X + Y + Z is 0. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.chromaticity([0.9, 1, 1.1]));
  ```

  ```text
  [ 0.3, 0.3333333333333333 ]
  ```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `m.f64.cielab(xyz, white)`, or `m.f32.cielab(xyz, white)` for single precision. It returns `Cielab`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xyz` | `Triple` | none | The colour values `[X, Y, Z]`. | Finite numbers. |
  | `white` | `Triple` | none | The white point `[Xn, Yn, Zn]` that you choose. | Finite numbers above 0. |

- **Result:** `Cielab`. Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.
- **Example:**

  ```js
  console.log(m.f64.cielab([0.4, 0.5, 0.3], [0.95, 1, 1.09]));
  ```

  ```text
  [ 76.06926101415557, -22.094086207734453, 28.644812887617356 ]
  ```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `stackReflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `m.f64.stackReflection(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackReflection(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the amplitude reflection coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0}, thickness: 60},
    {index: {re: 1.46, im: 0}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackReflection(0, 1, layers, glass, 550, 0));
  ```

  ```text
  { re: -0.5945167100369075, im: -0.012114459638421697 }
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stackTransmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `m.f64.stackTransmission(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackTransmission(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the amplitude transmission coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0}, thickness: 60},
    {index: {re: 1.46, im: 0}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackTransmission(0, 1, layers, glass, 550, 0));
  ```

  ```text
  { re: -0.6517133891167631, im: 0.023127253693775208 }
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stackReflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `m.f64.stackReflectance(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackReflectance(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0}, thickness: 60},
    {index: {re: 1.46, im: 0}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackReflectance(0, 1, layers, glass, 550, 0));
  ```

  ```text
  0.3535968786454393
  ```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stackTransmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `m.f64.stackTransmittance(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackTransmittance(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0}, thickness: 60},
    {index: {re: 1.46, im: 0}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackTransmittance(0, 1, layers, glass, 550, 0));
  ```

  ```text
  0.6464031213545601
  ```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stackAbsorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `m.f64.stackAbsorptance(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackAbsorptance(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: one minus the reflectance minus the transmittance.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: an input is outside the limits above. A result that is not a finite number.
- **Example:**

  ```js
  const layers = [{index: {re: 2.35, im: 0.05}, thickness: 60}];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackAbsorptance(0, 1, layers, glass, 550, 0));
  ```

  ```text
  0.04854017899694085
  ```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `m.f64.tristimulus(spectrum, xWeights, yWeights, zWeights)`, or `m.f32.tristimulus(spectrum, xWeights, yWeights, zWeights)` for single precision. It returns `Tristimulus`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `spectrum` | `NumericArray` | none | The spectrum samples. | Finite numbers; same length as the weight arrays. |
  | `xWeights` | `NumericArray` | none | Colour-matching weights for X, one per sample. | Finite numbers; same length as `spectrum`. |
  | `yWeights` | `NumericArray` | none | Colour-matching weights for Y, one per sample. | Finite numbers; same length as `spectrum`. |
  | `zWeights` | `NumericArray` | none | Colour-matching weights for Z, one per sample. | Finite numbers; same length as `spectrum`. |

- **Result:** `Tristimulus`. Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs. Cause in plain words: a list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.
- **Example:**

  ```js
  const spectrum = [0.5, 0.6, 0.7];
  console.log(m.f64.tristimulus(spectrum, [0.3, 0.2, 0.1], [0.1, 0.5, 0.2], [0.6, 0.1, 0.0]));
  ```

  ```text
  [ 42.5, 61.25, 45 ]
  ```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `tirPhaseShifts`

- **In plain words:** Tells you the phase jump of S light and of P light at total internal reflection.
- **Call:** `m.f64.tirPhaseShifts(incident, transmitted, angle)`, or `m.f32.tirPhaseShifts(incident, transmitted, angle)` for single precision. It returns `TirPhaseShifts`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of incidence. It must be above the critical angle for total internal reflection. | Finite; less than pi/2. |

- **Result:** `TirPhaseShifts`. Two numbers: the phase jumps of S and P light, in radians.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.tirPhaseShifts(1.5, 1, 1));
  ```

  ```text
  [ -1.5198385818500768, -2.2666589561089223 ]
  ```

- **Method:** It takes the phase of the Fresnel coefficients above the critical angle.

### `tirPhaseDifference`

- **In plain words:** Tells you the difference of the two phase jumps at total internal reflection.
- **Call:** `m.f64.tirPhaseDifference(incident, transmitted, angle)`, or `m.f32.tirPhaseDifference(incident, transmitted, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of incidence. It must be above the critical angle for total internal reflection. | Finite; less than pi/2. |

- **Result:** `number`. The difference of the P and S phase jumps, in radians.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.tirPhaseDifference(1.5, 1, 1));
  ```

  ```text
  -0.7468203742588455
  ```

- **Method:** It takes the difference of the two phase jumps of the function `tirPhaseShifts`.

### `penetrationDepth`

- **In plain words:** Tells you how deep the light wave reaches into the second medium at total internal reflection.
- **Call:** `m.f64.penetrationDepth(incident, transmitted, angle, wavelength)`, or `m.f32.penetrationDepth(incident, transmitted, angle, wavelength)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `incident` | `number` | none | Real refractive index of the first medium. | Finite and above 0. |
  | `transmitted` | `number` | none | Real refractive index of the second medium. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of incidence. It must be above the critical angle for total internal reflection. | Finite; less than pi/2. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |

- **Result:** `number`. The depth where the wave falls to 1/e of its size, in the length unit of `wavelength`.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.penetrationDepth(1.5, 1, 1, 550));
  ```

  ```text
  113.65668698329856
  ```

- **Method:** It uses the decay length of the evanescent wave.

### `xyzFromCielab`

- **In plain words:** Turns CIELAB colour values back into XYZ colour values for a given white point.
- **Call:** `m.f64.xyzFromCielab(lab, white)`, or `m.f32.xyzFromCielab(lab, white)` for single precision. It returns `Tristimulus`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `Triple` | none | CIELAB values `[L, a, b]`. | Finite numbers. |
  | `white` | `Triple` | none | The white point `[Xn, Yn, Zn]` that you choose. | Finite numbers above 0. |

- **Result:** `Tristimulus`. Three numbers `[X, Y, Z]`, no unit.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.xyzFromCielab([50, 20, -30], [0.95, 1, 1.09]));
  ```

  ```text
  [ 0.2145367559637542, 0.18418651851244416, 0.40508921629628125 ]
  ```

- **Method:** It inverts the CIELAB formula.

### `cielch`

- **In plain words:** Turns CIELAB values into lightness, chroma and hue angle (CIELCh).
- **Call:** `m.f64.cielch(lab)`, or `m.f32.cielch(lab)` for single precision. It returns `Cielch`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab` | `Triple` | none | CIELAB values `[L, a, b]`. | Finite numbers. |

- **Result:** `Cielch`. Three numbers `[L, C, h]`. The hue angle h is in radians, from 0 to 2 pi.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.cielch([50, 20, -30]));
  ```

  ```text
  [ 50, 36.05551275463989, 5.3003915839322575 ]
  ```

- **Method:** It converts a and b to chroma and hue angle.

### `deltaE76`

- **In plain words:** Tells you the size of the colour difference of two CIELAB colours (CIE 1976 formula).
- **Call:** `m.f64.deltaE76(lab1, lab2)`, or `m.f32.deltaE76(lab1, lab2)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `Triple` | none | First CIELAB colour `[L, a, b]`. | Finite numbers. |
  | `lab2` | `Triple` | none | Second CIELAB colour `[L, a, b]`. | Finite numbers. |

- **Result:** `number`. A number: the colour difference, 0 or more.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.deltaE76([50, 20, -30], [52, 18, -28]));
  ```

  ```text
  3.4641016151377544
  ```

- **Method:** It takes the distance of the two colours in CIELAB space.

### `deltaE2000`

- **In plain words:** Tells you the size of the colour difference of two CIELAB colours (CIEDE2000 formula).
- **Call:** `m.f64.deltaE2000(lab1, lab2)`, or `m.f32.deltaE2000(lab1, lab2)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lab1` | `Triple` | none | First CIELAB colour `[L, a, b]`. | Finite numbers. |
  | `lab2` | `Triple` | none | Second CIELAB colour `[L, a, b]`. | Finite numbers. |

- **Result:** `number`. A number: the colour difference, 0 or more.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.deltaE2000([50, 20, -30], [52, 18, -28]));
  ```

  ```text
  2.2605554741275844
  ```

- **Method:** It applies the CIEDE2000 formula.

### `stackEllipsometricAngles`

- **In plain words:** Tells you psi and delta that an ellipsometer would measure on a stack of layers. You need it to compare a design with a measurement.
- **Call:** `m.f64.stackEllipsometricAngles(ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackEllipsometricAngles(ambient, layers, substrate, wavelength, angle)` for single precision. It returns `EllipsometricAngles`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `EllipsometricAngles`. Two numbers `[psi, delta]`, in radians.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0}, thickness: 60},
    {index: {re: 1.46, im: 0}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackEllipsometricAngles(1, layers, glass, 550, 1));
  ```

  ```text
  [ 0.3934968228706184, 3.088440482684253 ]
  ```

- **Method:** It takes the P and S reflection coefficients of the stack and finds psi and delta from their ratio.

### `rhoFromAngles`

- **In plain words:** Turns the two ellipsometer angles psi and delta into the complex ratio rho of the P and S reflection.
- **Call:** `m.f64.rhoFromAngles(psi, delta)`, or `m.f32.rhoFromAngles(psi, delta)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `number` | radians | The ellipsometer angle psi. | Finite; 0 to pi/2. |
  | `delta` | `number` | radians | The ellipsometer angle delta. | Finite. |

- **Result:** `Complex`. A complex number: the ratio rho, no unit.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.rhoFromAngles(0.5, 1));
  ```

  ```text
  { re: 0.295168494964106, im: 0.45969769413186023 }
  ```

- **Method:** It computes rho = tan(psi) * exp(i delta).

### `ellipsometricNsc`

- **In plain words:** Gives the three numbers N, S and C that come from psi and delta. Some ellipsometer reports use them.
- **Call:** `m.f64.ellipsometricNsc(psi, delta)`, or `m.f32.ellipsometricNsc(psi, delta)` for single precision. It returns `EllipsometricNsc`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `number` | radians | The ellipsometer angle psi. | Finite; 0 to pi/2. |
  | `delta` | `number` | radians | The ellipsometer angle delta. | Finite. |

- **Result:** `EllipsometricNsc`. Three numbers `[N, C, S]`, no unit.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.ellipsometricNsc(0.5, 1));
  ```

  ```text
  [ 0.5403023058681398, 0.4546487134128409, 0.7080734182735712 ]
  ```

- **Method:** It computes N = cos(2 psi), C = sin(2 psi) cos(delta) and S = sin(2 psi) sin(delta).

### `pseudoDielectricFromAngles`

- **In plain words:** Tells you the pseudo dielectric function from the measured angles psi and delta. You need it for a quick check of a measurement.
- **Call:** `m.f64.pseudoDielectricFromAngles(psi, delta, ambient, angle)`, or `m.f32.pseudoDielectricFromAngles(psi, delta, ambient, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `number` | radians | The ellipsometer angle psi. | Finite; 0 to pi/2. |
  | `delta` | `number` | radians | The ellipsometer angle delta. | Finite. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of incidence. | Above 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the pseudo dielectric function.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.pseudoDielectricFromAngles(0.5, 1, 1, 1));
  ```

  ```text
  { re: 0.5380811439509082, im: -0.6210288744351348 }
  ```

- **Method:** It finds rho from psi and delta, then inverts the two-phase ellipsometry formula.

### `filmPhaseThickness`

- **In plain words:** Tells you the phase that the light gains when it crosses one film. You need it to see if the waves add up or cancel out.
- **Call:** `m.f64.filmPhaseThickness(ambient, film, wavelength, angle)`, or `m.f32.filmPhaseThickness(ambient, film, wavelength, angle)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer` | thickness in the length unit of `wavelength` | One layer: `{index, thickness}`. | n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `Complex`. A complex number: the phase thickness of the film, in radians.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const film = {index: {re: 1.38, im: 0}, thickness: 100};
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.filmPhaseThickness(1, film, 550, 0));
  ```

  ```text
  { re: 1.576508313437787, im: 0 }
  ```

- **Method:** It computes 2 pi times the film index times the thickness times the cosine of the refraction angle, over the wavelength.

### `filmExtremumWavelength`

- **In plain words:** Tells you the wavelength of a peak or a dip in the reflection of one film. You need it to predict the colour of fringes.
- **Call:** `m.f64.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)`, or `m.f32.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `filmIndex` | `number` | none | Real refractive index of the film. | Finite and above 0. |
  | `thickness` | `number` | length (for example nm) | Thickness of the film. | Finite and 0 or more. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |
  | `order` | `number` | none | The order of the extremum. | Finite and above 0. |

- **Result:** `number`. The wavelength of the extremum, in the length unit of `thickness`.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.filmExtremumWavelength(1, 1.38, 100, 0, 1));
  ```

  ```text
  552
  ```

- **Method:** It solves the interference condition of the film for the wavelength of the given order.

### `filmThicknessFromFringes`

- **In plain words:** Tells you the thickness of a film from the wavelengths of two neighbouring fringe extrema. You need it to measure a film from a spectrum.
- **Call:** `m.f64.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)`, or `m.f32.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `filmIndex` | `number` | none | Real refractive index of the film. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |
  | `wavelength1` | `number` | length (for example nm) | Wavelength of one fringe extremum. | Finite and above 0. |
  | `wavelength2` | `number` | length (for example nm) | Wavelength of the next fringe extremum. | Finite and above 0; not equal to `wavelength1`. |

- **Result:** `number`. The film thickness, in the length unit of the wavelengths.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.filmThicknessFromFringes(1, 1.38, 0, 500, 600));
  ```

  ```text
  1086.9565217391305
  ```

- **Method:** It uses the interference condition at two neighbouring extrema and solves for the thickness.

### `incoherentStackReflectance`

- **In plain words:** Tells you how much light a stack of thick layers reflects when you add the light power and not the waves. You need it for thick plates, such as window glass.
- **Call:** `m.f64.incoherentStackReflectance(polarization, ambient, layers, exit, wavelength, angle)`, or `m.f32.incoherentStackReflectance(polarization, ambient, layers, exit, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `exit` | `number` | none | Refractive index of the medium after the last layer. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 1.5, im: 0}, thickness: 1000000}];
  console.log(m.f64.incoherentStackReflectance(0, 1, layers, 1, 550, 0));
  ```

  ```text
  0.07692307692307696
  ```

- **Method:** It adds the power of the light that bounces between the layers, not its phase.

### `incoherentStackTransmittance`

- **In plain words:** Tells you how much light a stack of thick layers lets through when you add the light power and not the waves.
- **Call:** `m.f64.incoherentStackTransmittance(polarization, ambient, layers, exit, wavelength, angle)`, or `m.f32.incoherentStackTransmittance(polarization, ambient, layers, exit, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `exit` | `number` | none | Refractive index of the medium after the last layer. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that goes through.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 1.5, im: 0}, thickness: 1000000}];
  console.log(m.f64.incoherentStackTransmittance(0, 1, layers, 1, 550, 0));
  ```

  ```text
  0.9230769230769234
  ```

- **Method:** It adds the power of the light that bounces between the layers, not its phase.

### `incoherentStackAbsorptance`

- **In plain words:** Tells you how much light a stack of thick layers takes in when you add the light power and not the waves.
- **Call:** `m.f64.incoherentStackAbsorptance(polarization, ambient, layers, exit, wavelength, angle)`, or `m.f32.incoherentStackAbsorptance(polarization, ambient, layers, exit, wavelength, angle)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `exit` | `number` | none | Refractive index of the medium after the last layer. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that is taken in.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 1.5, im: 0.0001}, thickness: 1000000}];
  console.log(m.f64.incoherentStackAbsorptance(0, 1, layers, 1, 550, 0));
  ```

  ```text
  0.8658022061601035
  ```

- **Method:** It adds the power of the light that bounces between the layers, not its phase.

### `idealArIndex`

- **In plain words:** Tells you the refractive index that a single anti-reflection film needs. You need it to choose a coating material.
- **Call:** `m.f64.idealArIndex(ambient, substrate)`, or `m.f32.idealArIndex(ambient, substrate)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `substrate` | `number` | none | Real refractive index of the substrate. | Finite and above 0. |

- **Result:** `number`. The ideal refractive index of the film, no unit.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.idealArIndex(1, 1.52));
  ```

  ```text
  1.2328828005937953
  ```

- **Method:** It takes the square root of the product of the ambient index and the substrate index.

### `quarterWaveArReflectance`

- **In plain words:** Tells you the light that a quarter-wave anti-reflection film still reflects at its design wavelength.
- **Call:** `m.f64.quarterWaveArReflectance(ambient, film, substrate)`, or `m.f32.quarterWaveArReflectance(ambient, film, substrate)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `number` | none | Real refractive index of the film. | Finite and above 0. |
  | `substrate` | `number` | none | Real refractive index of the substrate. | Finite and above 0. |

- **Result:** `number`. A number from 0 to 1: the reflectance at the design wavelength.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.quarterWaveArReflectance(1, 1.38, 1.52));
  ```

  ```text
  0.01260079021463029
  ```

- **Method:** It uses the closed formula for a quarter-wave film at normal incidence.

### `vCoatThicknesses`

- **In plain words:** Tells you the two thicknesses of a two-layer anti-reflection coating (a V coat) for one wavelength.
- **Call:** `m.f64.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)`, or `m.f32.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)` for single precision. It returns `CoatThicknesses`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `outer` | `number` | none | Real refractive index of the outer layer. | Finite and above 0. |
  | `inner` | `number` | none | Real refractive index of the inner layer. | Finite and above 0. |
  | `substrate` | `number` | none | Real refractive index of the substrate. | Finite and above 0. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |

- **Result:** `CoatThicknesses`. Two numbers `[outer, inner]`: the thicknesses, in the length unit of `wavelength`.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  console.log(m.f64.vCoatThicknesses(1, 1.38, 2.0, 3.5, 550));
  ```

  ```text
  [ 40.74310828137505, 56.43648002707687 ]
  ```

- **Method:** It solves the zero-reflection condition of two layers at one wavelength.

### `stackLayerAbsorptance`

- **In plain words:** Tells you how much light one chosen layer of a stack takes in.
- **Call:** `m.f64.stackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)`, or `m.f32.stackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |
  | `layer` | `number` | none | Position of the layer in `layers`, counted from 0 at the ambient side. | A whole number below the length of `layers`. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that layer `layer` takes in.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 2.35, im: 0.05}, thickness: 60}];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackLayerAbsorptance(0, 1, layers, glass, 550, 0, 0));
  ```

  ```text
  0.048540178996940964
  ```

- **Method:** It takes the difference of the power flow at the two faces of the layer.

### `stackLayerAbsorptances`

- **In plain words:** Tells you how much light each layer of a stack takes in, as a list.
- **Call:** `m.f64.stackLayerAbsorptances(polarization, ambient, layers, substrate, wavelength, angle)`, or `m.f32.stackLayerAbsorptances(polarization, ambient, layers, substrate, wavelength, angle)` for single precision. It returns `readonly number[]`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |

- **Result:** `readonly number[]`. An array with one number from 0 to 1 for each layer.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [
    {index: {re: 2.35, im: 0.05}, thickness: 60},
    {index: {re: 1.46, im: 0.01}, thickness: 90},
  ];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackLayerAbsorptances(0, 1, layers, glass, 550, 0));
  ```

  ```text
  [ 0.04845248732935892, 0.012382648445952604 ]
  ```

- **Method:** It takes the difference of the power flow at the two faces of each layer.

### `stackFluxAt`

- **In plain words:** Tells you the flow of light power at a depth inside one layer of a stack.
- **Call:** `m.f64.stackFluxAt(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`, or `m.f32.stackFluxAt(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |
  | `layer` | `number` | none | Position of the layer in `layers`, counted from 0 at the ambient side. | A whole number below the length of `layers`. |
  | `depth` | `number` | length (same unit as the thicknesses) | Depth inside the chosen layer, from its ambient-side face. | Finite; 0 up to the layer thickness. |

- **Result:** `number`. A number: the power flow at `depth`, as a share of the incident power.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 2.35, im: 0.05}, thickness: 60}];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackFluxAt(0, 1, layers, glass, 550, 0, 0, 30));
  ```

  ```text
  0.6698970699459683
  ```

- **Method:** It uses the Airy recursion to follow the light through the layers down to the depth.

### `stackAbsorptionDensity`

- **In plain words:** Tells you how fast the light power is taken in at a depth inside one layer of a stack.
- **Call:** `m.f64.stackAbsorptionDensity(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`, or `m.f32.stackAbsorptionDensity(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `ambient` | `number` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `readonly Layer[]` | thickness in the length unit of `wavelength` | The layers, from the ambient side to the substrate side. An empty array is a bare surface. | Each layer: n finite and above 0; k finite and 0 or more; thickness finite and 0 or more. |
  | `substrate` | `Complex` | none | Complex refractive index (n + i k) of the material under the layers. | n finite and above 0; k finite and 0 or more. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `angle` | `number` | radians | Angle of the light from the normal. | At least 0 and less than pi/2. |
  | `layer` | `number` | none | Position of the layer in `layers`, counted from 0 at the ambient side. | A whole number below the length of `layers`. |
  | `depth` | `number` | length (same unit as the thicknesses) | Depth inside the chosen layer, from its ambient-side face. | Finite; 0 up to the layer thickness. |

- **Result:** `number`. A number: the absorbed power for each unit of length at `depth`, as a share of the incident power. Its unit is 1 over the length unit.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const layers = [{index: {re: 2.35, im: 0.05}, thickness: 60}];
  const glass = {re: 1.52, im: 0};
  console.log(m.f64.stackAbsorptionDensity(0, 1, layers, glass, 550, 0, 0, 30));
  ```

  ```text
  0.0007979570651853099
  ```

- **Method:** It uses the Airy recursion to follow the light through the layers down to the depth.

### `roughReflection`

- **In plain words:** Tells you the reflection coefficient of a rough boundary, from the roughness height.
- **Call:** `m.f64.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)`, or `m.f32.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `number` | length (same unit as `wavelength`) | Root-mean-square height of the roughness. | Finite and 0 or more. |

- **Result:** `Complex`. A complex number: the reflection coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.roughReflection(0, air, glass, 0, 550, 2));
  ```

  ```text
  { re: -0.19968702793702595, im: 0 }
  ```

- **Method:** It multiplies the smooth reflection coefficient by a roughness factor.

### `debyeWallerReflection`

- **In plain words:** Tells you the reflection coefficient of a rough boundary with the Debye-Waller factor.
- **Call:** `m.f64.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)`, or `m.f32.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `number` | length (same unit as `wavelength`) | Root-mean-square height of the roughness. | Finite and 0 or more. |

- **Result:** `Complex`. A complex number: the reflection coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.debyeWallerReflection(0, air, glass, 0, 550, 2));
  ```

  ```text
  { re: -0.19979129750262892, im: 0 }
  ```

- **Method:** It multiplies the smooth reflection coefficient by the Debye-Waller factor.

### `roughTransmission`

- **In plain words:** Tells you the transmission coefficient of a rough boundary, from the roughness height.
- **Call:** `m.f64.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)`, or `m.f32.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` for single precision. It returns `Complex`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `number` | length (same unit as `wavelength`) | Root-mean-square height of the roughness. | Finite and 0 or more. |

- **Result:** `Complex`. A complex number: the transmission coefficient.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.roughTransmission(0, air, glass, 0, 550, 2));
  ```

  ```text
  { re: 0.8000522045695029, im: 0 }
  ```

- **Method:** It multiplies the smooth transmission coefficient by a roughness factor.

### `roughInterfaceReflectance`

- **In plain words:** Tells you the share of light power that a rough boundary reflects.
- **Call:** `m.f64.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)`, or `m.f32.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)` for single precision. It returns `number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `polarization` | `Polarization` | none | The way the light wave swings: 0 for S, 1 for P. | Only 0 or 1. |
  | `incident` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light comes from. | n finite and above 0; k finite and 0 or more. |
  | `transmitted` | `Complex` | none | Complex refractive index (n + i k) of the medium that the light goes into. | n finite and above 0; k finite and 0 or more. |
  | `tangentialIndex` | `number` | none | The tangential index: the index of the first medium times the sine of the angle. It stays the same across all layers (Snell's law). | Finite. Use 0 for light along the normal. |
  | `wavelength` | `number` | length (for example nm) | Wavelength of the light in vacuum. Use the same length unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `number` | length (same unit as `wavelength`) | Root-mean-square height of the roughness. | Finite and 0 or more. |

- **Result:** `number`. A number from 0 to 1: the share of the light power that is reflected.
- **Errors:** It throws `ThinfilmError` with code `invalid_input` when an input is outside the limits above; `input` names the argument to correct. It throws code `no_value` when the result is not a finite number; change the inputs.
- **Example:**

  ```js
  const air = {re: 1, im: 0};
  const glass = {re: 1.5, im: 0};
  console.log(m.f64.roughInterfaceReflectance(0, air, glass, 0, 550, 2));
  ```

  ```text
  0.03987490912632258
  ```

- **Method:** It takes the square of the size of the rough reflection coefficient.

## Errors

The package exports `ThinfilmError` and `STATUS`.
A call that the module rejects throws `ThinfilmError`. It is a subclass of `Error`.
It has these members:

- `status`: a number. For an invalid input, it is 1 plus 256 times the position of the argument.
- `code`: a string that names the kind of error.
- `input`: the name of the argument that is wrong.
- `reason`: a sentence that says why it is wrong.

| `code` | `STATUS` | When it is thrown | What to correct |
|---|---|---|---|
| `invalid_input` | `INVALID_INPUT` 1 | An argument is outside its limits, for example a negative index. | Read `input` and `reason`, then change that argument. |
| `no_value` | `NO_VALUE` 2 | The inputs are valid but the result is not a finite number. | Change the inputs. |
| `null_pointer` | `NULL_POINTER` 3 | The module got an empty address. | Report it on the issues page. |
| `panic` | `PANIC` 4 | The module found an internal fault. | Report it on the issues page. |
| `unknown_error` | `UNKNOWN_ERROR` 5 | The module gave an error that this package does not know. | Report it on the issues page. |
| `bad_call` | `BAD_CALL` 100 | The call itself is wrong, for example an unknown name in `call()`. | Check the function name and the argument count. |

`STATUS.OK` is 0.
A panic in the module can also show as a `WebAssembly.RuntimeError`, not a `ThinfilmError`.

## Number types

- All inputs and results are JavaScript numbers (64-bit floats).
- `m.f64` calculates in double precision.
- `m.f32` rounds each float in the module to single precision, but the inputs and outputs are still JavaScript numbers.
- A complex number is `{re, im}`. A layer is `{index, thickness}`. A colour triple is an array of three numbers.
- Lengths use the unit of the caller, for example nanometres. Use one length unit in a call.
- Angles are in radians.
- Polarization is the number 0 for S light and 1 for P light.
- TypeScript names the types `Complex`, `Layer`, `Polarization`, `Triple` and `NumericArray`.
- Use one module instance for each thread.
- The same inputs give the same bits on every platform.

Other number forms (the list is docs/number-forms.tsv):

- `nameF32` rounds each number to single precision with `Math.fround`, calls the function and gives a single-precision number. Example: `m.f64.brewsterAngleF32(1, 1.5)` gives the same number as `m.f32.brewsterAngle(1, 1.5)`.
- `nameRatio` takes a `bigint` or `{ num, den }` (both `bigint`) for each real input, also mixed. Example: `m.f64.brewsterAngleRatio(1n, {num: 3n, den: 2n})` gives the same number as `m.f64.brewsterAngle(1, 1.5)`. A function with an exact formula gives `{ num, den }`: `m.f64.quarterWaveArReflectanceRatio(1n, 3n, 4n)` gives `{ num: 25n, den: 169n }` for the reduced ratio.
- A `bigint` outside the range of a 64-bit integer, a denominator of 0, and a number that a 64-bit float cannot hold exactly (for example 2^53 + 1) are errors. A value above the range of single precision is an error in the `F32` form.
- A whole number is a `bigint` in the `Ratio` form: there is no separate integer form.
- The functions with a list or an array as input (the layers of a stack, a spectrum) have the `F32` form but no `Ratio` form: a `Ratio` form would copy the list into numbers. The functions with no form in the list (for example `cielab`) have none here.

## Uncertainty

Plain calls do not change. A call with plain numbers has the same signature, the same return type, the same bits and the same error messages as before. This section is for the case where your inputs come from measurements and you want to know how far the result can be off.

To add an uncertainty, give an input as a record `{ value, stdDev }`. You can mix records and plain numbers in one call. A plain number counts as an exact input (`stdDev` 0). `stdDev` has the unit of its input: for a temperature, it is a difference.

```js
// plain call: a number
m.f64.brewsterAngle(1.0, 1.5);
// 0.982793723247329

// uncertain call: the same function, with records
const r = m.f64.brewsterAngle({ value: 1.0, stdDev: 0.001 }, { value: 1.5, stdDev: 0.001 });
// r.value    0.982793723247329 (the same bits as the plain call)
// r.stdDev   0.0005547001962252292
// r.gradient [-0.46153846153846156, 0.3076923076923077]
```

The result has `value`, `stdDev`, `gradient`, `warnings`, `unavailable` and `inputs`. The `gradient` holds the derivative of each output with respect to each input, in the order of `inputs`. A complex output gives `value`, `stdDev` and `gradient` as `{ re, im }`; a function with several outputs gives arrays.

The inputs count as independent. If two inputs are not independent, the `stdDev` of the result is not right. Use the gradient to correct it: for a covariance matrix `C` of the inputs (the squares of the `stdDev` values on its diagonal), the variance of output `k` is the sum over `i` and `j` of `g[k][i] * g[k][j] * C[i][j]`, with `g = gradient`.

```js
// two inputs with a correlation of 0.4
const g = r.gradient, u = [0.001, 0.001], rho = 0.4;
const variance = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + 2 * g[0] * g[1] * u[0] * u[1] * rho;
const stdDev = Math.sqrt(variance);
```

- `warnings` is an array. When an input is within two standard deviations of the end of its range, or of a place where the formula changes, the result is complete and has a `near_limit` warning that names the input. Each warning also goes to `console.warn`.
- When a jump makes one output meaningless, that output is `null` and `unavailable` maps its name to the reason. The other outputs are normal. When no output is left, the call throws a `ThinfilmError`.
- A `stdDev` that is negative, infinite or NaN throws an error that names `stdDev`. A nominal value outside its range is an error, as in the plain call.
- An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost. Pass `{ value, stdDev }` records.

## Accuracy

We compared each function with a high-precision reference.
The reference uses the Python library mpmath at 60 digits.
We also checked properties, for example that reflectance and transmittance add up to 1 for clear media.
A replay test then runs the same cases through this package and checks that the bits are equal to the native library.
The error limit is abs(y - reference) <= k * eps * scale. Here eps is 2^-52 for `f64` and 2^-23 for `f32`.
The largest error of `f64` is 46.499 units of eps * scale (`filmTransmittance`, limit 256).
The largest error of `f32` is 28.494 units (`filmTransmittance`, limit 128).
The numbers are rounded measurements. They are not a limit for every input.
The full table is in the [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-11 on npm)

- Package `@ricemath/thinfilm` 0.1.1 on npm. It wraps a WebAssembly module.
- Every function is in `f64` and `f32`.
- Errors are `ThinfilmError` values with `status`, `code`, `input` and `reason`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

## Technical notes

- The wrapper computes nothing. Every number comes from the packaged `thinfilm.wasm` file.
- The module has no imports. It exports `memory`. The wrapper fills argument slots in that memory, calls the module and reads the result slots. Both precisions use f64 slots; `f32` rounds each float in the module.
- Do not keep views of `memory.buffer` across calls: the memory can grow.
- The full ABI (exports, argument slots, error record) is in [docs/wasm.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/wasm.md).
- The package needs Node 22 or later (`engines`) and ships `thinfilm.js`, `thinfilm.d.ts` and `thinfilm.wasm`.
- The gate builds the module, checks the types, replays the native fixture results through the wrapper and runs the examples of this page (`wasm/tests/readme.mjs`).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
