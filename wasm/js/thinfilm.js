/** Thin-film optics through the numbered Wasm ABI. No optical arithmetic lives here.
 * @typedef {{re: number, im: number}} Complex
 * @typedef {{index: Complex, thickness: number}} Layer
 * @typedef {number | Complex | Layer | readonly number[] | readonly Layer[]} Argument
 * @typedef {number | Readonly<Complex> | readonly number[]} Result
 * @typedef {{call: (name: string, args: readonly number[]) => readonly number[]} & Record<string, (...args: any[]) => any>} Functions
 * @typedef {{memory: WebAssembly.Memory, [name: string]: any}} ModuleExports
 */

import {FORMS} from "./forms.js";

/** C error kinds; argument positions remain encoded in the returned status. */
export const STATUS = Object.freeze({OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100});

/** A core error or malformed wrapper call. */
export class ThinfilmError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "ThinfilmError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// One table: member, module name, named arguments with wire encodings, result shape.
// c = complex, l = layer, v = triple, s = counted slice, z = remaining slice, ls = layers.
const MEMBERS = [
  ["normalIndex", "normal_index", "index:c tangentialIndex", "complex"],
  ["fresnelReflection", "fresnel_reflection", "polarization incident:c transmitted:c tangentialIndex", "complex"],
  ["fresnelTransmission", "fresnel_transmission", "polarization incident:c transmitted:c tangentialIndex", "complex"],
  ["interfaceReflectance", "interface_reflectance", "polarization incident:c transmitted:c tangentialIndex", "scalar"],
  ["interfaceTransmittance", "interface_transmittance", "polarization incident:c transmitted:c tangentialIndex", "scalar"],
  ["brewsterAngle", "brewster_angle", "incident transmitted", "scalar"],
  ["criticalAngle", "critical_angle", "incident transmitted", "scalar"],
  ["refractionAngle", "refraction_angle", "incident transmitted angle", "scalar"],
  ["filmReflection", "film_reflection", "polarization ambient film:l substrate:c wavelength angle", "complex"],
  ["filmTransmission", "film_transmission", "polarization ambient film:l substrate:c wavelength angle", "complex"],
  ["filmReflectance", "film_reflectance", "polarization ambient film:l substrate:c wavelength angle", "scalar"],
  ["filmTransmittance", "film_transmittance", "polarization ambient film:l substrate:c wavelength angle", "scalar"],
  ["internalTransmittance", "internal_transmittance", "layer:l tangentialIndex wavelength", "scalar"],
  ["cascadeReflectance", "cascade_reflectance", "frontReflectance frontTransmittance frontReflectanceBack frontTransmittanceBack backReflectance internal", "scalar"],
  ["cascadeTransmittance", "cascade_transmittance", "frontTransmittance frontReflectanceBack backReflectance backTransmittance internal", "scalar"],
  ["slabReflectance", "slab_reflectance", "polarization ambient slab:l exit wavelength angle", "scalar"],
  ["slabTransmittance", "slab_transmittance", "polarization ambient slab:l exit wavelength angle", "scalar"],
  ["pseudoDielectric", "pseudo_dielectric", "rP:c rS:c ambient angle", "complex"],
  ["quarterWaveThickness", "quarter_wave_thickness", "index wavelength tangentialIndex", "scalar"],
  ["braggReflectance", "bragg_reflectance", "high low pairs ambient substrate", "scalar"],
  ["braggBandwidth", "bragg_bandwidth", "high low", "scalar"],
  ["ellipsometricAngles", "ellipsometric_angles", "rP:c rS:c", "array"],
  ["chromaticity", "chromaticity", "xyz:v", "array"],
  ["cielab", "cielab", "xyz:v white:v", "array"],
  ["stackReflection", "stack_reflection", "polarization ambient layers:ls substrate:c wavelength angle", "complex"],
  ["stackTransmission", "stack_transmission", "polarization ambient layers:ls substrate:c wavelength angle", "complex"],
  ["stackReflectance", "stack_reflectance", "polarization ambient layers:ls substrate:c wavelength angle", "scalar"],
  ["stackTransmittance", "stack_transmittance", "polarization ambient layers:ls substrate:c wavelength angle", "scalar"],
  ["stackAbsorptance", "stack_absorptance", "polarization ambient layers:ls substrate:c wavelength angle", "scalar"],
  ["tristimulus", "tristimulus", "spectrum:s xWeights:s yWeights:s zWeights:z", "array"],
  ["tirPhaseShifts", "tir_phase_shifts", "incident transmitted angle", "array"],
  ["tirPhaseDifference", "tir_phase_difference", "incident transmitted angle", "scalar"],
  ["penetrationDepth", "penetration_depth", "incident transmitted angle wavelength", "scalar"],
  ["xyzFromCielab", "xyz_from_cielab", "lab:v white:v", "array"],
  ["cielch", "cielch", "lab:v", "array"],
  ["deltaE76", "delta_e76", "lab1:v lab2:v", "scalar"],
  ["deltaE2000", "delta_e2000", "lab1:v lab2:v", "scalar"],
  ["stackEllipsometricAngles", "stack_ellipsometric_angles", "ambient layers:ls substrate:c wavelength angle", "array"],
  ["rhoFromAngles", "rho_from_angles", "psi delta", "complex"],
  ["ellipsometricNsc", "ellipsometric_nsc", "psi delta", "array"],
  ["pseudoDielectricFromAngles", "pseudo_dielectric_from_angles", "psi delta ambient angle", "complex"],
  ["filmPhaseThickness", "film_phase_thickness", "ambient film:l wavelength angle", "complex"],
  ["filmExtremumWavelength", "film_extremum_wavelength", "ambient filmIndex thickness angle order", "scalar"],
  ["filmThicknessFromFringes", "film_thickness_from_fringes", "ambient filmIndex angle wavelength1 wavelength2", "scalar"],
  ["incoherentStackReflectance", "incoherent_stack_reflectance", "polarization ambient layers:ls exit wavelength angle", "scalar"],
  ["incoherentStackTransmittance", "incoherent_stack_transmittance", "polarization ambient layers:ls exit wavelength angle", "scalar"],
  ["incoherentStackAbsorptance", "incoherent_stack_absorptance", "polarization ambient layers:ls exit wavelength angle", "scalar"],
  ["idealArIndex", "ideal_ar_index", "ambient substrate", "scalar"],
  ["quarterWaveArReflectance", "quarter_wave_ar_reflectance", "ambient film substrate", "scalar"],
  ["vCoatThicknesses", "v_coat_thicknesses", "ambient outer inner substrate wavelength", "array"],
  ["stackLayerAbsorptance", "stack_layer_absorptance", "polarization ambient layers:ls substrate:c wavelength angle layer", "scalar"],
  ["stackLayerAbsorptances", "stack_layer_absorptances", "polarization ambient layers:ls substrate:c wavelength angle", "array"],
  ["stackFluxAt", "stack_flux_at", "polarization ambient layers:ls substrate:c wavelength angle layer depth", "scalar"],
  ["stackAbsorptionDensity", "stack_absorption_density", "polarization ambient layers:ls substrate:c wavelength angle layer depth", "scalar"],
  ["roughReflection", "rough_reflection", "polarization incident:c transmitted:c tangentialIndex wavelength roughness", "complex"],
  ["debyeWallerReflection", "debye_waller_reflection", "polarization incident:c transmitted:c tangentialIndex wavelength roughness", "complex"],
  ["roughTransmission", "rough_transmission", "polarization incident:c transmitted:c tangentialIndex wavelength roughness", "complex"],
  ["roughInterfaceReflectance", "rough_interface_reflectance", "polarization incident:c transmitted:c tangentialIndex wavelength roughness", "scalar"],
];

/** Functions that have an uncertain form in the core. */
const UNCERTAIN = new Set(["brewster_angle", "critical_angle", "refraction_angle", "normal_index", "fresnel_reflection",
  "fresnel_transmission", "interface_reflectance", "interface_transmittance", "film_reflection", "film_transmission",
  "film_reflectance", "film_transmittance", "internal_transmittance", "cascade_reflectance", "cascade_transmittance",
  "slab_reflectance", "slab_transmittance", "pseudo_dielectric", "quarter_wave_thickness", "bragg_reflectance",
  "bragg_bandwidth", "ellipsometric_angles", "rough_reflection", "debye_waller_reflection", "rough_transmission",
  "rough_interface_reflectance", "film_phase_thickness", "film_extremum_wavelength", "film_thickness_from_fringes",
  "ideal_ar_index", "quarter_wave_ar_reflectance", "v_coat_thicknesses", "rho_from_angles", "ellipsometric_nsc",
  "pseudo_dielectric_from_angles", "tir_phase_shifts", "tir_phase_difference", "penetration_depth"]);
/** Arguments that stay exact numbers: they select a branch or a count. */
const LEADS = new Set(["polarization", "pairs", "order"]);
/** Output count of the functions whose result is an array. */
/** @type {Record<string, number>} */
const OUTPUTS = {ellipsometric_angles: 2, v_coat_thicknesses: 2, ellipsometric_nsc: 3, tir_phase_shifts: 2};


const INT64_MIN = -(2n ** 63n), INT64_MAX = 2n ** 63n - 1n;
/** @param {bigint} a @param {bigint} b @returns {bigint} */
function gcd(a, b) { a = a < 0n ? -a : a; b = b < 0n ? -b : b; while (b) [a, b] = [b, a % b]; return a; }
/** @param {bigint} n @param {bigint} d @returns {{num: bigint, den: bigint}} */
function fraction(n, d) {
  if (d === 0n) throw new ThinfilmError(STATUS.INVALID_INPUT, "division_by_zero", "", "a denominator is 0");
  const g = gcd(n, d) || 1n, s = d < 0n ? -1n : 1n;
  return {num: s * n / g, den: s * d / g};
}
/** Exact fractions for the formulas of the generated list. */
const q = {
  int: (/** @type {bigint | number} */ n) => fraction(BigInt(n), 1n),
  add: (/** @type {any} */ a, /** @type {any} */ b) => fraction(a.num * b.den + b.num * a.den, a.den * b.den),
  sub: (/** @type {any} */ a, /** @type {any} */ b) => fraction(a.num * b.den - b.num * a.den, a.den * b.den),
  mul: (/** @type {any} */ a, /** @type {any} */ b) => fraction(a.num * b.num, a.den * b.den),
  div: (/** @type {any} */ a, /** @type {any} */ b) => fraction(a.num * b.den, a.den * b.num),
  pow: (/** @type {any} */ a, /** @type {number} */ n) => fraction(a.num ** BigInt(n), a.den ** BigInt(n)),
};
/** A bigint or { num, den } as an exact fraction in the range of 64-bit integers.
 * @param {any} v @param {string} label @returns {{num: bigint, den: bigint}} */
function toFraction(v, label) {
  const ok = (/** @type {any} */ x) => typeof x === "bigint" && x >= INT64_MIN && x <= INT64_MAX;
  const part = typeof v === "bigint" ? {num: v, den: 1n} : v;
  if (part === null || typeof part !== "object" || !ok(part.num) || !ok(part.den)) {
    throw new ThinfilmError(STATUS.INVALID_INPUT, "bad_ratio", label, `${label} must be a bigint or { num, den } in the range of a 64-bit integer`);
  }
  if (part.den === 0n) throw new ThinfilmError(STATUS.INVALID_INPUT, "bad_ratio", label, `the denominator of ${label} is 0`);
  return fraction(part.num, part.den);
}
/** The nearest number of a fraction; an error when a part is not exact in a 64-bit float.
 * @param {{num: bigint, den: bigint}} f @param {string} label @returns {number} */
function toNumber(f, label) {
  const n = Number(f.num), d = Number(f.den);
  if (BigInt(n) !== f.num || BigInt(d) !== f.den) {
    throw new ThinfilmError(STATUS.INVALID_INPUT, "bad_ratio", label, `${label} has a part that a 64-bit float cannot hold exactly`);
  }
  return n / d;
}
/** @param {any} v @returns {any} */
function roundSingle(v) {
  if (typeof v === "number") return Math.fround(v);
  if (Array.isArray(v) || ArrayBuffer.isView(v)) return Array.from(/** @type {ArrayLike<any>} */ (v), roundSingle);
  if (v !== null && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, roundSingle(x)]));
  return v;
}

/** @param {any} v @returns {v is {value: any, stdDev?: any}} */
function isRecord(v) {
  return v !== null && typeof v === "object" && !Array.isArray(v) && "value" in v;
}
/** An Uncertain object of the RiceMath uncertain library, alone or inside a complex or a layer.
 * @param {any} v @param {number} [depth] @returns {boolean} */
function containsUncertain(v, depth = 0) {
  if (v === null || typeof v !== "object" || depth > 3) return false;
  if (v.constructor?.name === "Uncertain" || v[Symbol.for("ricemath.uncertain")] === true) return true;
  return containsUncertain(v.index, depth + 1) || containsUncertain(v.re, depth + 1) || containsUncertain(v.im, depth + 1)
    || containsUncertain(v.thickness, depth + 1);
}
/** @param {string} reason @returns {never} */
function bad(reason) { throw new ThinfilmError(STATUS.BAD_CALL, "bad_call", "", reason); }

/** @param {string} encoding @param {any} value @returns {number[]} */
function encode(encoding, value) {
  switch (encoding) {
    case "c": return [value?.re, value?.im];
    case "l": return encode("c", value?.index).concat([value?.thickness]);
    case "ls":
      if (!Array.isArray(value)) return bad("expected a layer array");
      return [value.length].concat(value.flatMap(item => encode("l", item)));
    case "v": case "s": case "z": {
      // The length check excludes views such as DataView before array conversion.
      const array = /** @type {ArrayLike<number>} */ (value);
      if ((!Array.isArray(value) && !ArrayBuffer.isView(value)) || typeof array.length !== "number") return bad("expected a numeric array");
      if (encoding === "v" && array.length !== 3) return bad("expected three values");
      return encoding === "s" ? [array.length].concat(Array.from(array)) : Array.from(array);
    }
    default: return [value];
  }
}

/** File name of the module packaged next to this file. */
const PACKAGED = "thinfilm.wasm";

/** Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === "file:") {
    // Non-literal specifiers: the wrapper needs no Node type declarations.
    const fsName = "node:fs/promises", urlName = "node:url";
    const {readFile} = await import(fsName);
    const {fileURLToPath} = await import(urlName);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes or a compiled module without imports. With no argument, read the
 * module packaged next to this file (thinfilm.wasm).
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: ModuleExports, functionNames: readonly string[], f64: Functions, f32: Functions}>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module, {});
  const exports = /** @type {ModuleExports} */ (instance.exports);
  const memory = exports.memory;
  /** @param {number} ptr @returns {string} */
  const text = ptr => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  /** @param {string} name @param {number[]} args @returns {number} */
  const abi = (name, ...args) => exports[`rm_thinfilm_wasm_${name}`](...args) >>> 0;
  const functionNames = Object.freeze(Array.from({length: abi("function_count")},
    (_, i) => text(abi("function_name", i))));
  const version = text(abi("version"));
  /** @param {number} status @returns {never} */
  const fail = status => {
    const ptr = abi("error_ptr");
    const input = text(ptr + 48);
    const reason = text(ptr + 80);
    throw new ThinfilmError(status, text(abi("status_name", status)), input, reason);
  };
  /** @param {string} precision @returns {Functions} */
  const functions = precision => {
    /** @param {string} name @param {readonly number[]} args @returns {readonly number[]} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) return bad(`unknown function: ${name}`);
      // Copy first: callers may supply a view of this module's growing memory.
      const values = Array.from(args);
      if (values.length > 16777216 || values.some(v => typeof v !== "number")) return bad("invalid arguments");
      const ptr = abi("args", values.length);
      if (ptr === 0) return fail(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, ptr, values.length).set(values);
      const status = abi(precision, number);
      if (status !== STATUS.OK) return fail(status);
      const resultPtr = abi("result_ptr");
      const length = abi("result_len");
      return Object.freeze(Array.from(new Float64Array(memory.buffer, resultPtr, length)));
    };
    /** Uncertain call: the lead value (if any), the nominal values, then the standard deviations.
     * @param {string} name @param {number[]} args @returns {{values: number[], notes: number[], rest: number[]}} */
    const propagate = (name, args) => {
      const number = functionNames.indexOf(name);
      const ptr = abi("args", args.length);
      if (ptr === 0) return fail(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, ptr, args.length).set(args);
      const status = abi(precision === "call" ? "propagate" : "propagate_f32", number);
      if (status !== STATUS.OK) return fail(status);
      const out = Array.from(new Float64Array(memory.buffer, abi("result_ptr"), abi("result_len")));
      return {values: out, notes: [], rest: []};
    };
    /** @param {number} note @returns {string} */
    const noteText = note => text(abi("note_text", note));
    const result = /** @type {Functions} */ ({call});
    for (const [member, name, arguments_, shape] of MEMBERS) {
      const fields = arguments_.split(" ");
      result[member] = (...args) => {
        if (args.length !== fields.length) return bad(`invalid arguments for ${name}`);
        const parts = fields.map((field, i) => encode(field.split(":")[1] || "", args[i]));
        const flat = parts.flat();
        let plain = true;
        for (const v of flat) if (typeof v !== "number") { plain = false; break; }
        if (!plain && UNCERTAIN.has(name)) {
          const done = uncertainCall(member, name, fields, args, parts, shape);
          if (done) return done;
        }
        const values = call(name, flat);
        if (shape === "scalar") return values[0];
        if (shape === "complex") return Object.freeze({re: values[0], im: values[1]});
        return values;
      };
    }
    for (const [member, form] of Object.entries(/** @type {Record<string, any>} */ (FORMS))) {
      const plainForm = result[member];
      const fields = MEMBERS.find(m => m[0] === member)?.[2].split(" ") ?? [];
      if (form.f32) {
        result[`${member}F32`] = (...args) => roundSingle(plainForm(...roundSingle(args)));
      }
      if (form.real) {
        result[`${member}Ratio`] = (...args) => {
          if (args.length !== fields.length) return bad(`invalid arguments for ${member}Ratio`);
          const converted = args.map((a, i) => {
            if (!form.real.includes(i)) return a;
            const f = toFraction(a, fields[i]);
            return form.exact ? 0 : toNumber(f, fields[i]);
          });
          if (!form.exact) return plainForm(...converted);
          const r = form.exact(q, ...args.map((a, i) => toFraction(a, fields[i])));
          if (r.num < INT64_MIN || r.num > INT64_MAX || r.den > INT64_MAX) {
            throw new ThinfilmError(STATUS.INVALID_INPUT, "bad_ratio", "", "the exact result is outside the range of a 64-bit integer");
          }
          return Object.freeze(r);
        };
      }
    }
    /** Run the uncertain form when an argument is a record; undefined when none is.
     * @param {string} member @param {string} name @param {string[]} fields @param {readonly any[]} args
     * @param {number[][]} parts @param {string} shape */
    function uncertainCall(member, name, fields, args, parts, shape) {
      if (args.some(containsUncertain)) {
        return bad(`${member}: an Uncertain object of the RiceMath uncertain library is not accepted, because its correlations would be lost; pass { value, stdDev } records`);
      }
      if (!parts.some(part => part.some(isRecord))) return undefined;
      const lead = fields.findIndex(f => LEADS.has(f.split(":")[0]));
      /** @type {number[]} */ const values = [];
      /** @type {number[]} */ const devs = [];
      /** @type {string[]} */ const inputs = [];
      /** @type {number[]} */ const lead_ = [];
      fields.forEach((field, i) => {
        const [label, encoding] = field.split(":");
        const names = encoding === "c" ? [`${label}.re`, `${label}.im`]
          : encoding === "l" ? [`${label}.index.re`, `${label}.index.im`, `${label}.thickness`] : [label];
        parts[i].forEach((v, k) => {
          const record = isRecord(v);
          const nominal = record ? v.value : v;
          const dev = record ? v.stdDev : 0;
          if (typeof nominal !== "number") return bad(`${member}: ${names[k]} must be a number or a { value, stdDev } record`);
          if (record && (typeof dev !== "number" || !(dev >= 0) || dev === Infinity)) {
            throw new ThinfilmError(STATUS.INVALID_INPUT, "bad_std_dev", names[k], `stdDev of ${names[k]} is negative, infinite or NaN`);
          }
          if (i === lead) {
            if (record) return bad(`${member}: ${label} must be a plain number`);
            lead_.push(nominal);
          } else {
            values.push(nominal); devs.push(dev); inputs.push(names[k]);
          }
        });
      });
      const out = propagate(name, lead_.concat(values, devs)).values;
      const m = shape === "scalar" ? 1 : shape === "complex" ? 2 : OUTPUTS[name];
      const n = inputs.length;
      const notes = out.slice(2 * m, 3 * m);
      const labels = shape === "scalar" ? ["value"] : shape === "complex" ? ["re", "im"] : Array.from({length: m}, (_, i) => String(i));
      /** @type {{kind: string, input: string, output: string, message: string}[]} */ const warnings = [];
      /** @type {Record<string, string>} */ const unavailable = {};
      const rows = [];
      const nums = [], devsOut = [];
      for (let o = 0; o < m; o++) {
        const note = notes[o];
        const kind = note & 255;
        const input = inputs[(note >> 8) - 1] ?? "";
        if (kind === 2) {
          unavailable[labels[o]] = `${noteText(note)}${input ? ` (near ${input})` : ""}`;
          nums.push(null); devsOut.push(null); rows.push(null);
          continue;
        }
        if (kind === 1) warnings.push({kind: "near_limit", input, output: labels[o], message: `${input}: ${noteText(note)}`});
        nums.push(out[o]); devsOut.push(out[m + o]); rows.push(out.slice(3 * m + o * n, 3 * m + (o + 1) * n));
      }
      for (const w of warnings) console.warn(w.message);
      const base = {warnings, unavailable, inputs};
      if (shape === "scalar") return {value: nums[0], stdDev: devsOut[0], gradient: rows[0], ...base};
      if (shape === "complex") {
        return {value: {re: nums[0], im: nums[1]}, stdDev: {re: devsOut[0], im: devsOut[1]},
          gradient: {re: rows[0], im: rows[1]}, ...base};
      }
      return {value: nums, stdDev: devsOut, gradient: rows, ...base};
    }
    return Object.freeze(result);
  };
  return {version, exports, functionNames, f64: functions("call"), f32: functions("call_f32")};
}
