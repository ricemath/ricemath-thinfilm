/** Thin-film optics through the numbered Wasm ABI. No optical arithmetic lives here.
 * @typedef {{re: number, im: number}} Complex
 * @typedef {{index: Complex, thickness: number}} Layer
 * @typedef {number | Complex | Layer | readonly number[] | readonly Layer[]} Argument
 * @typedef {number | Readonly<Complex> | readonly number[]} Result
 * @typedef {{call: (name: string, args: readonly number[]) => readonly number[]} & Record<string, (...args: any[]) => any>} Functions
 * @typedef {{memory: WebAssembly.Memory, [name: string]: any}} ModuleExports
 */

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
    const result = /** @type {Functions} */ ({call});
    for (const [member, name, arguments_, shape] of MEMBERS) {
      result[member] = (...args) => {
        const fields = arguments_.split(" ");
        if (args.length !== fields.length) return bad(`invalid arguments for ${name}`);
        const values = call(name, fields.flatMap((field, i) => encode(field.split(":")[1] || "", args[i])));
        if (shape === "scalar") return values[0];
        if (shape === "complex") return Object.freeze({re: values[0], im: values[1]});
        return values;
      };
    }
    return Object.freeze(result);
  };
  return {version, exports, functionNames, f64: functions("call"), f32: functions("call_f32")};
}
