# WebAssembly module and JavaScript wrapper
## Status
| Part | Content | Status |
|---|---|---|
| 1 | Crate, ABI, angles, color, interface, film: 29 calls | done |
| 2 | Incoherent, quarterwave, stack, ellipsometry: 29 calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate, types check, fixture replay | done |
| 5 | Documentation and example | done |
## Module ABI
Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm`. Imports: `[]`. Exported `memory` holds all buffers; addresses are unsigned wasm32 byte offsets. Exports below have prefix `rm_thinfilm_wasm_`.
Call `args(count: u32) -> u32`, reacquire `memory.buffer`, fill its f64 slots, then `call(function: u32) -> i32` or `call_f32(function: u32) -> i32`. On status zero, read f64 slots at `result_ptr() -> u32`, with count `result_len() -> u32`. Both precisions transport f64 slots; f32 rounds each float argument before calling the core. Polarization is 0 (s, including negative zero) or 1 (p); fixed arrays have no prefix; records expand in field order. Each slice preceding another slice has a numeric length prefix; the final slice consumes the remainder. Counts must be integers, at most 16777216 slots. Lengths use caller units; angles use radians. Integers wider than 53 bits travel via `f64::from_bits`; the future wrapper will expose BigInt.
`args` returns zero and sets status 100 on failure. Allocation and calls clear old results. Reacquire views after memory growth; do not retain result or detail views across calls. One thread-local state owns arguments, results, and details.
`error_ptr() -> u32` addresses the 208-byte C detail record: i32 code at 0, u32 set at 4, u64 expected/found/index at 8/16/24, f64 expected_value/found_value at 32/40, nul-terminated UTF-8 field[32] at 48 and reason[128] at 80. Success clears the record; failure clears results. Core status is `kind + 256 * argument_position` (one based for invalid inputs, zero otherwise). Kinds are 0 (success), 1 (invalid input), 2 (no value), 3 (null pointer), 4 (panic), and 5 (unknown error); malformed calls use 100 (`bad_call`); captured panics use 4.
`function_count() -> u32` returns 58. `function_name(function: u32) -> u32` returns a static nul-terminated name address, or zero for an unknown number. `status_name(status: i32) -> u32` returns a static kind-name address, and `version() -> u32` returns the core version string. C helper exports may also be present.
Numbers 0–29 retain C export order; appended functions follow root re-export module order and source order within each module. All 58 numbers are executable; their full ordered names are in `FUNCTION_NAMES`.
| Number | Function | Argument slots (in order) | Result slots | Part |
|---|---|---|---|---|
| 0 | `normal_index` | index(re, im), tangential_index | re, im | 1 |
| 1, 2 | `fresnel_reflection`, `fresnel_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index | re, im | 1 |
| 3, 4 | `interface_reflectance`, `interface_transmittance` | polarization, incident(re, im), transmitted(re, im), tangential_index | value | 1 |
| 5, 6 | `brewster_angle`, `critical_angle` | incident, transmitted | value | 1 |
| 7 | `refraction_angle` | incident, transmitted, angle | value | 1 |
| 8, 9 | `film_reflection`, `film_transmission` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | re, im | 1 |
| 10, 11 | `film_reflectance`, `film_transmittance` | polarization, ambient, film(re, im, thickness), substrate(re, im), wavelength, angle | value | 1 |
| 22 | `chromaticity` | xyz[3] | x, y | 1 |
| 23 | `cielab` | xyz[3], white[3] | L, a, b | 1 |
| 29 | `tristimulus` | spectrum_len, spectrum[], x_len, x_weights[], y_len, y_weights[], z_weights[] | X, Y, Z | 1 |
| 30 | `tir_phase_shifts` | incident, transmitted, angle | s, p | 1 |
| 31 | `tir_phase_difference` | incident, transmitted, angle | value | 1 |
| 32 | `penetration_depth` | incident, transmitted, angle, wavelength | value | 1 |
| 33 | `xyz_from_cielab` | lab[3], white[3] | X, Y, Z | 1 |
| 34 | `cielch` | lab[3] | L, C, h | 1 |
| 35, 36 | `delta_e76`, `delta_e2000` | lab1[3], lab2[3] | value | 1 |
| 41 | `film_phase_thickness` | ambient, film(re, im, thickness), wavelength, angle | re, im | 1 |
| 42 | `film_extremum_wavelength` | ambient, film_index, thickness, angle, order | value | 1 |
| 43 | `film_thickness_from_fringes` | ambient, film_index, angle, wavelength_1, wavelength_2 | value | 1 |
| 54, 55, 56 | `rough_reflection`, `debye_waller_reflection`, `rough_transmission` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | re, im | 1 |
| 57 | `rough_interface_reflectance` | polarization, incident(re, im), transmitted(re, im), tangential_index, wavelength, roughness | value | 1 |

Layer lists use a nonnegative integer count followed by that many `(re, im, thickness)` triples. `pairs` is a u32 integer; `layer` is a zero-based integer index. Counts and indices are decoded from the original f64 slots for both precisions; fractional, nonfinite, negative and out-of-range encodings return 100. `stack_layer_absorptances` allocates its output internally and returns one value per layer, with no `out` argument slot. An empty layer list returns an empty result for this function.

| Number | Function | Argument slots (in order) | Result slots | Part |
|---|---|---|---|---|
| 12 | `internal_transmittance` | layer(re, im, thickness), tangential_index, wavelength | value | 2 |
| 13 | `cascade_reflectance` | front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal | value | 2 |
| 14 | `cascade_transmittance` | front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal | value | 2 |
| 15, 16 | `slab_reflectance`, `slab_transmittance` | polarization, ambient, slab(re, im, thickness), exit, wavelength, angle | value | 2 |
| 17 | `pseudo_dielectric` | r_p(re, im), r_s(re, im), ambient, angle | re, im | 2 |
| 18 | `quarter_wave_thickness` | index, wavelength, tangential_index | value | 2 |
| 19 | `bragg_reflectance` | high, low, pairs, ambient, substrate | value | 2 |
| 20 | `bragg_bandwidth` | high, low | value | 2 |
| 21 | `ellipsometric_angles` | r_p(re, im), r_s(re, im) | psi, delta | 2 |
| 24, 25 | `stack_reflection`, `stack_transmission` | polarization, ambient, layer_count, layers[], substrate(re, im), wavelength, angle | re, im | 2 |
| 26, 27, 28 | `stack_reflectance`, `stack_transmittance`, `stack_absorptance` | polarization, ambient, layer_count, layers[], substrate(re, im), wavelength, angle | value | 2 |
| 37 | `stack_ellipsometric_angles` | ambient, layer_count, layers[], substrate(re, im), wavelength, angle | psi, delta | 2 |
| 38 | `rho_from_angles` | psi, delta | re, im | 2 |
| 39 | `ellipsometric_nsc` | psi, delta | N, C, S | 2 |
| 40 | `pseudo_dielectric_from_angles` | psi, delta, ambient, angle | re, im | 2 |
| 44, 45, 46 | `incoherent_stack_reflectance`, `incoherent_stack_transmittance`, `incoherent_stack_absorptance` | polarization, ambient, layer_count, layers[], exit, wavelength, angle | value | 2 |
| 47 | `ideal_ar_index` | ambient, substrate | value | 2 |
| 48 | `quarter_wave_ar_reflectance` | ambient, film, substrate | value | 2 |
| 49 | `v_coat_thicknesses` | ambient, outer, inner, substrate, wavelength | outer, inner thickness | 2 |
| 50 | `stack_layer_absorptance` | polarization, ambient, layer_count, layers[], substrate(re, im), wavelength, angle, layer | value | 2 |
| 51 | `stack_layer_absorptances` | polarization, ambient, layer_count, layers[], substrate(re, im), wavelength, angle | absorptances[layer_count] | 2 |
| 52, 53 | `stack_flux_at`, `stack_absorption_density` | polarization, ambient, layer_count, layers[], substrate(re, im), wavelength, angle, layer, depth | value | 2 |

## JavaScript wrapper
`wasm/js/thinfilm.js` is an ES module for Node 22 and browsers. It exports `STATUS`,
`ThinfilmError`, and `load(source)`. It has no static imports. `load()` with no argument
reads `thinfilm.wasm` next to `thinfilm.js` (`new URL('thinfilm.wasm', import.meta.url)`):
with `node:fs/promises` in Node, with `fetch` in a browser. Otherwise `load` accepts an `ArrayBuffer`, a typed-array view (including its byte offset), or a
compiled `WebAssembly.Module`. It resolves to exactly `version`, `exports` (raw module
exports), `functionNames` (frozen names in module order), `f64`, and `f32`.
Both precision objects have the members below plus `call(name, args)`. The raw call takes
flat ABI slots from the tables above and returns a frozen array of result slots. Function
numbers are discovered from `functionNames`; the wrapper contains no numerical dispatch table.
Named members take positional arguments in the order below. A complex input is `{re, im}`;
a layer is `{index: {re, im}, thickness}`; `layers` is an array of layers. Triples are
three-element arrays; spectrum and weight inputs accept numeric arrays or float typed arrays.
Polarization is `0` (s) or `1` (p). All other scalar inputs are numbers in the core's units.
Scalar results are numbers. Complex results are frozen `{re, im}` objects with the Rust
struct's field names. Array results are frozen arrays in the ABI order above. Neither
results nor error strings retain Wasm views. Views are recreated after export calls so
memory growth is safe; f32 also passes f64 slots and lets the module round the values.
`ThinfilmError` extends `Error`: `status` is the full C status (kind plus argument position),
`code` is the module's kind name, `input` is the detail field, and `reason` is its reason.
For example, a negative incident index produces status `257`, code `invalid_input`, and
input `incident`. Unknown raw function names throw status `STATUS.BAD_CALL` (`100`),
code `bad_call`, and empty input before calling any module export. Malformed wrapper
arguments also throw status 100. `STATUS` is frozen and lists the C kinds plus `BAD_CALL`.
```js
import {load} from './wasm/js/thinfilm.js';
// Supply bytes from the caller's own file or fetch operation.
const m = await load(bytes);
console.log(m.f64.brewsterAngle(1, 1.5));
console.log(m.f32.normalIndex({re: 1.5, im: 0}, 0));
```
The handwritten `thinfilm.d.ts` declares all members and type-only result exports.
The package `@ricemath/thinfilm` (`wasm/js/package.json`) has no dependencies or scripts.
`wasm/build-npm.sh` builds the module and copies it and the licence files into `wasm/js/`
(git-ignored); `wasm/tests/package.mjs` packs, installs offline and loads the tarball.
`.github/workflows/npm.yml` publishes on tags `npm-v*` through npm trusted publishing (OIDC).

| Member | Module name | Positional arguments | Result |
|---|---|---|---|
| `normalIndex` | `normal_index` | index, tangentialIndex | complex |
| `fresnelReflection` | `fresnel_reflection` | polarization, incident, transmitted, tangentialIndex | complex |
| `fresnelTransmission` | `fresnel_transmission` | polarization, incident, transmitted, tangentialIndex | complex |
| `interfaceReflectance` | `interface_reflectance` | polarization, incident, transmitted, tangentialIndex | scalar |
| `interfaceTransmittance` | `interface_transmittance` | polarization, incident, transmitted, tangentialIndex | scalar |
| `brewsterAngle` | `brewster_angle` | incident, transmitted | scalar |
| `criticalAngle` | `critical_angle` | incident, transmitted | scalar |
| `refractionAngle` | `refraction_angle` | incident, transmitted, angle | scalar |
| `filmReflection` | `film_reflection` | polarization, ambient, film, substrate, wavelength, angle | complex |
| `filmTransmission` | `film_transmission` | polarization, ambient, film, substrate, wavelength, angle | complex |
| `filmReflectance` | `film_reflectance` | polarization, ambient, film, substrate, wavelength, angle | scalar |
| `filmTransmittance` | `film_transmittance` | polarization, ambient, film, substrate, wavelength, angle | scalar |
| `internalTransmittance` | `internal_transmittance` | layer, tangentialIndex, wavelength | scalar |
| `cascadeReflectance` | `cascade_reflectance` | frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal | scalar |
| `cascadeTransmittance` | `cascade_transmittance` | frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal | scalar |
| `slabReflectance` | `slab_reflectance` | polarization, ambient, slab, exit, wavelength, angle | scalar |
| `slabTransmittance` | `slab_transmittance` | polarization, ambient, slab, exit, wavelength, angle | scalar |
| `pseudoDielectric` | `pseudo_dielectric` | rP, rS, ambient, angle | complex |
| `quarterWaveThickness` | `quarter_wave_thickness` | index, wavelength, tangentialIndex | scalar |
| `braggReflectance` | `bragg_reflectance` | high, low, pairs, ambient, substrate | scalar |
| `braggBandwidth` | `bragg_bandwidth` | high, low | scalar |
| `ellipsometricAngles` | `ellipsometric_angles` | rP, rS | array |
| `chromaticity` | `chromaticity` | xyz | array |
| `cielab` | `cielab` | xyz, white | array |
| `stackReflection` | `stack_reflection` | polarization, ambient, layers, substrate, wavelength, angle | complex |
| `stackTransmission` | `stack_transmission` | polarization, ambient, layers, substrate, wavelength, angle | complex |
| `stackReflectance` | `stack_reflectance` | polarization, ambient, layers, substrate, wavelength, angle | scalar |
| `stackTransmittance` | `stack_transmittance` | polarization, ambient, layers, substrate, wavelength, angle | scalar |
| `stackAbsorptance` | `stack_absorptance` | polarization, ambient, layers, substrate, wavelength, angle | scalar |
| `tristimulus` | `tristimulus` | spectrum, xWeights, yWeights, zWeights | array |
| `tirPhaseShifts` | `tir_phase_shifts` | incident, transmitted, angle | array |
| `tirPhaseDifference` | `tir_phase_difference` | incident, transmitted, angle | scalar |
| `penetrationDepth` | `penetration_depth` | incident, transmitted, angle, wavelength | scalar |
| `xyzFromCielab` | `xyz_from_cielab` | lab, white | array |
| `cielch` | `cielch` | lab | array |
| `deltaE76` | `delta_e76` | lab1, lab2 | scalar |
| `deltaE2000` | `delta_e2000` | lab1, lab2 | scalar |
| `stackEllipsometricAngles` | `stack_ellipsometric_angles` | ambient, layers, substrate, wavelength, angle | array |
| `rhoFromAngles` | `rho_from_angles` | psi, delta | complex |
| `ellipsometricNsc` | `ellipsometric_nsc` | psi, delta | array |
| `pseudoDielectricFromAngles` | `pseudo_dielectric_from_angles` | psi, delta, ambient, angle | complex |
| `filmPhaseThickness` | `film_phase_thickness` | ambient, film, wavelength, angle | complex |
| `filmExtremumWavelength` | `film_extremum_wavelength` | ambient, filmIndex, thickness, angle, order | scalar |
| `filmThicknessFromFringes` | `film_thickness_from_fringes` | ambient, filmIndex, angle, wavelength1, wavelength2 | scalar |
| `incoherentStackReflectance` | `incoherent_stack_reflectance` | polarization, ambient, layers, exit, wavelength, angle | scalar |
| `incoherentStackTransmittance` | `incoherent_stack_transmittance` | polarization, ambient, layers, exit, wavelength, angle | scalar |
| `incoherentStackAbsorptance` | `incoherent_stack_absorptance` | polarization, ambient, layers, exit, wavelength, angle | scalar |
| `idealArIndex` | `ideal_ar_index` | ambient, substrate | scalar |
| `quarterWaveArReflectance` | `quarter_wave_ar_reflectance` | ambient, film, substrate | scalar |
| `vCoatThicknesses` | `v_coat_thicknesses` | ambient, outer, inner, substrate, wavelength | array |
| `stackLayerAbsorptance` | `stack_layer_absorptance` | polarization, ambient, layers, substrate, wavelength, angle, layer | scalar |
| `stackLayerAbsorptances` | `stack_layer_absorptances` | polarization, ambient, layers, substrate, wavelength, angle | array |
| `stackFluxAt` | `stack_flux_at` | polarization, ambient, layers, substrate, wavelength, angle, layer, depth | scalar |
| `stackAbsorptionDensity` | `stack_absorption_density` | polarization, ambient, layers, substrate, wavelength, angle, layer, depth | scalar |
| `roughReflection` | `rough_reflection` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | complex |
| `debyeWallerReflection` | `debye_waller_reflection` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | complex |
| `roughTransmission` | `rough_transmission` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | complex |
| `roughInterfaceReflectance` | `rough_interface_reflectance` | polarization, incident, transmitted, tangentialIndex, wavelength, roughness | scalar |

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh` from the checkout. With Node and the
`wasm32-unknown-unknown` target installed, its WebAssembly step builds the release
module, copies it to `target/wasm/thinfilm.wasm`, checks declarations, and replays
the native results. Missing Node or target prints `SKIPPED:`; other gate checks
still run. No package installation or additional dependency is needed.

`wasm/examples/fixture_results.rs` includes all 20 generated fixture files:
`tests/fixtures/values{,_f32}.tsv` and the nine pairs in `tests/data/`.
Each of the 10,644 rows calls the native numbered ABI, checking success or the
fixture's error kind and field before emitting results. A malformed ABI call
fails the example. The gate writes its output to `target/wasm/fixture_results.tsv`.
Each tab-separated record has eight columns: `R`, precision (`f64` or `f32`),
function number, case (`file:row:variant`), arguments, results, status, and detail
field. Arguments and results are semicolon-separated 16-digit hexadecimal f64
bits (f32 results are widened by the ABI); `-` means an empty list or field.
The final line is `END <count>`. Case row numbers are one-based data-row numbers.
No oracle value is rewritten or used as a substitute for the native result.

`node wasm/tests/check-types.mjs` checks source and runtime value exports against
declarations, both precision objects against `Functions`, and private dependency-free
package metadata. `node wasm/tests/replay.mjs` rejects module imports, compares
every row's status, exact result bits (including NaNs), and detail field, checks
the final count and coverage of all 58 function numbers in both precisions, then
compares scalar, complex, and array named members with `call`.
Both scripts accept a module path as their first argument; replay accepts the
native TSV path as its second. They print `types check:` and `wasm replay:` on
success. Replay prints at most 20 differences and exits 1 on any mismatch.

### Wrapper acceptance checks
After the module build above, run these Node 22 commands from the repository root.
They prove core values, both error paths, and declaration/runtime member equality without a compiler.
```sh
node --input-type=module -e 'import{readFileSync as read}from"node:fs";import{load}from"./wasm/js/thinfilm.js";const m=await load(read("target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm"));console.log(m.version,m.f64.brewsterAngle(1,1.5),m.f64.normalIndex({re:1.5,im:0},0));'
node --input-type=module -e 'import{readFileSync as read}from"node:fs";import assert from"node:assert/strict";import{load,ThinfilmError}from"./wasm/js/thinfilm.js";const m=await load(read("target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm"));for(const f of[m.f64,m.f32]){assert.throws(()=>f.brewsterAngle(-1,1.5),e=>e instanceof ThinfilmError&&e.status===257&&e.code==="invalid_input"&&e.input==="incident"&&e.reason.length>0);const p=m.exports.rm_thinfilm_wasm_result_ptr();assert.throws(()=>f.call("unknown",[]),e=>e instanceof ThinfilmError&&e.status===100);assert.equal(m.exports.rm_thinfilm_wasm_result_ptr(),p);}console.log("errors: PASS");'
node --input-type=module -e 'import{readFileSync as read}from"node:fs";import assert from"node:assert/strict";import{load}from"./wasm/js/thinfilm.js";const m=await load(read("target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm"));const body=read("wasm/js/thinfilm.d.ts","utf8").split("export interface Functions {")[1].split("\n}")[0];assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(x=>x[1]).sort(),Object.keys(m.f64).sort());console.log("Functions: 59 members, PASS");'
```
The first command prints `0.1.2 0.982793723247329 { re: 1.5, im: 0 }`.
The remaining commands print `errors: PASS` and `Functions: 59 members, PASS`.

## Install from npm
```sh
npm install @ricemath/thinfilm
```
Use Node 22 or later. The package is an ES module. Its page is https://www.npmjs.com/package/@ricemath/thinfilm
The repository is https://github.com/ricemath/ricemath-thinfilm

## Build from source
The owner installs the target once: `rustup target add wasm32-unknown-unknown`.
Then build from the repository root:
```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm
```
The module is `target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm`.

## Use from Node
Read the `.wasm` file, pass the bytes to `load`, and call members of `m.f64` or `m.f32`
as in the wrapper section above. `load` resolves to the module object; errors are `ThinfilmError`.

## Rules
- Use one module instance per thread. Each instance has one state for arguments, results and details.
- The module has no imports: the import list is `[]`.
- `f32` members round each float in the module; the slots stay f64.
- Counts and indices must be nonnegative integers in range; other values are rejected.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `ThinfilmError`.
- The package is `@ricemath/thinfilm` on npm.

## Example
`node wasm/js/example.mjs target/wasm/thinfilm.wasm` prints the lines below. The gate runs it and compares.
<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
brewsterAngle 0.982793723247329
normalIndex {"re":1.5,"im":0}
interfaceReflectance 0.04000000000000001
quarterWaveThickness 99.6376811594203
cielch [50,36.055511474609375,5.300391674041748]
error 257 invalid_input incident must be greater than 0
```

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

The module has the extra exports `rm_thinfilm_wasm_propagate`, `rm_thinfilm_wasm_propagate_f32` and `rm_thinfilm_wasm_note_text`. A propagate call takes the exact lead argument (polarization, pair count or order, only for functions that have one), the nominal values, then the standard deviations. The result slots hold the values, the standard deviations, the notes and the gradient row by row. They forward to the `_propagate` exports of the C library.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

