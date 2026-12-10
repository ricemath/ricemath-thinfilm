# @ricemath/thinfilm

This package calculates thin-film optics: Fresnel coefficients, film and stack reflectance, ellipsometry and CIE colour values.
The JavaScript wrapper computes nothing.
Every number comes from the packaged `thinfilm.wasm` file.

## Install

```sh
npm install @ricemath/thinfilm
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import {load, ThinfilmError} from '@ricemath/thinfilm';

const m = await load();
console.log(m.version); // 0.1.1
console.log(m.f64.brewsterAngle(1, 1.5)); // 0.982793723247329
console.log(m.f64.interfaceReflectance(0, {re: 1, im: 0}, {re: 1.5, im: 0}, 0)); // 0.04000000000000001
try {
  m.f64.brewsterAngle(-1, 1.5);
} catch (e) {
  if (e instanceof ThinfilmError) console.log(e.code, e.input); // invalid_input incident
}
```

## Example (browser)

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

`load()` resolves to an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
Arguments are positional, in the order of `thinfilm.d.ts`.
A complex number is `{re, im}`.
A layer is `{index: {re, im}, thickness}`.

| Function or group | Use |
|---|---|
| `call(name, args)` | Raw call with flat numbers; returns the result numbers. |
| `normalIndex` | Normal component of a complex index. |
| `fresnelReflection`, `fresnelTransmission` | Complex Fresnel coefficients of one interface. |
| `interfaceReflectance`, `interfaceTransmittance` | Power reflectance and transmittance of one interface. |
| `brewsterAngle`, `criticalAngle`, `refractionAngle` | Angles at an interface. |
| `filmReflection`, `filmTransmission`, `filmReflectance`, `filmTransmittance` | One film on a substrate. |
| `filmPhaseThickness`, `filmExtremumWavelength`, `filmThicknessFromFringes` | Film phase, extrema and fringes. |
| `internalTransmittance`, `cascadeReflectance`, `cascadeTransmittance` | Absorbing layer and cascade of parts. |
| `slabReflectance`, `slabTransmittance` | One slab. |
| `stackReflection`, `stackTransmission`, `stackReflectance`, `stackTransmittance`, `stackAbsorptance` | Coherent multilayer stack. |
| `stackLayerAbsorptance`, `stackLayerAbsorptances`, `stackFluxAt`, `stackAbsorptionDensity` | Absorption inside a stack. |
| `incoherentStackReflectance`, `incoherentStackTransmittance`, `incoherentStackAbsorptance` | Incoherent stack. |
| `quarterWaveThickness`, `braggReflectance`, `braggBandwidth` | Quarter-wave and Bragg designs. |
| `idealArIndex`, `quarterWaveArReflectance`, `vCoatThicknesses` | Antireflection designs. |
| `pseudoDielectric`, `pseudoDielectricFromAngles` | Pseudo-dielectric function. |
| `ellipsometricAngles`, `stackEllipsometricAngles`, `rhoFromAngles`, `ellipsometricNsc` | Ellipsometry. |
| `tirPhaseShifts`, `tirPhaseDifference`, `penetrationDepth` | Total internal reflection. |
| `roughReflection`, `debyeWallerReflection`, `roughTransmission`, `roughInterfaceReflectance` | Rough interfaces. |
| `chromaticity`, `cielab`, `xyzFromCielab`, `cielch`, `tristimulus`, `deltaE76`, `deltaE2000` | CIE colour values. |

## Errors

The package exports `ThinfilmError` and `STATUS`.
A call that the module rejects throws `ThinfilmError`.
It has the members `status`, `code`, `input` and `reason`.
The codes are `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` and `bad_call`.
`STATUS` gives the numbers: OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5, BAD_CALL 100.
For an invalid input, `status` is 1 plus 256 times the position of the argument.
`input` names the argument and `reason` says why it is wrong.
A panic in the module is a `WebAssembly.RuntimeError`, not a `ThinfilmError`.

## Numbers and accuracy

All numbers are JavaScript numbers (64-bit floats).
Lengths use the unit of the caller, for example nanometres.
Angles are in radians.
Polarization is 0 for s and 1 for p.
`f32` members round each float in the module, but the inputs and outputs are still JavaScript numbers.
Use one module instance for each thread.
The same inputs give the same bits on every platform.

## Documentation

Read the full description at https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
