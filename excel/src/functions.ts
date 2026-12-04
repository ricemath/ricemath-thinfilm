import { ThinfilmError } from "../../wasm/js/thinfilm.js";
import type { Complex, Layer, Triple, Polarization } from "../../wasm/js/thinfilm.js";
import { call, engine } from "./engine.ts";

/**
 * Brewster angle of one interface.
 * @customfunction BREWSTER_ANGLE
 * @param incident Index of the incident medium, dimensionless, finite and greater than 0.
 * @param transmitted Index of the transmitted medium, dimensionless, finite and greater than 0.
 * @returns Angle from the normal in radians, in (0, pi/2).
 */
export function brewsterAngle(incident: number, transmitted: number): number {
  return call(() => engine().f64.brewsterAngle(incident, transmitted));
}

/**
 * Critical angle of total internal reflection.
 * @customfunction CRITICAL_ANGLE
 * @param incident Index of the incident medium, dimensionless, finite and greater than 0.
 * @param transmitted Index of the transmitted medium, greater than 0 and less than incident.
 * @returns Angle from the normal in radians, in (0, pi/2).
 */
export function criticalAngle(incident: number, transmitted: number): number {
  return call(() => engine().f64.criticalAngle(incident, transmitted));
}

/**
 * Angle of refraction of one interface (Snell's law).
 * @customfunction REFRACTION_ANGLE
 * @param incident Index of the incident medium, dimensionless, finite and greater than 0.
 * @param transmitted Index of the transmitted medium, dimensionless, finite and greater than 0.
 * @param angle Angle of incidence from the normal in radians, in [0, pi/2).
 * @returns Angle of refraction from the normal in radians.
 */
export function refractionAngle(incident: number, transmitted: number, angle: number): number {
  return call(() => engine().f64.refractionAngle(incident, transmitted, angle));
}

/**
 * Phase shifts of total internal reflection, as a one-row array in the order s, p.
 * @customfunction TIR_PHASE_SHIFTS
 * @param incident Index of the incident medium, dimensionless, greater than the transmitted index.
 * @param transmitted Index of the transmitted medium, dimensionless, greater than 0.
 * @param angle Angle of incidence from the normal in radians, above the critical angle, below pi/2.
 * @returns One row with the phase shift of s and of p, in radians.
 */
export function tirPhaseShifts(incident: number, transmitted: number, angle: number): number[][] {
  return call(() => [[...engine().f64.tirPhaseShifts(incident, transmitted, angle)]]);
}

// Ranges are flattened in row order; small records have a fixed number of fields.
type Range = number[][];
function fields(range: Range, count: number): number[] {
  const values = range.flat();
  if (values.length !== count)
    throw new ThinfilmError(100, "bad_call", "", `expected ${String(count)} values`);
  return values;
}
function complex(range: Range): Complex {
  const [re, im] = fields(range, 2);
  return { re: re ?? Number.NaN, im: im ?? Number.NaN };
}
function asLayer(range: Range): Layer {
  const [re, im, thickness] = fields(range, 3);
  return {
    index: { re: re ?? Number.NaN, im: im ?? Number.NaN },
    thickness: thickness ?? Number.NaN,
  };
}
function triple(range: Range): Triple {
  return fields(range, 3) as unknown as Triple;
}
function asPolarization(value: number): Polarization {
  if (!Number.isInteger(value) || value < 0 || value > 1)
    throw new ThinfilmError(100, "bad_call", "", "polarization must be 0 (S) or 1 (P)");
  return value as Polarization;
}
function range(fn: () => Complex | readonly number[]): Range {
  return call(() => {
    const value = fn();
    return ["re" in value ? [value.re, value.im] : [...value]];
  });
}
type InterfaceCall<T> = (
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
) => T;
type RoughCall<T> = (
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
  wavelength: number,
  roughness: number,
) => T;
type FilmCall<T> = (
  polarization: number,
  ambient: number,
  film: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
) => T;
type InterfaceWire = [Polarization, Complex, Complex, number];
function interfaceArgs([p, i, t, xi]: [number, Range, Range, number, ...number[]]): InterfaceWire {
  return [asPolarization(p), complex(i), complex(t), xi];
}
type FilmWire = [Polarization, number, Layer, Complex, number, number];
function filmArgs([p, a, f, s, w, t]: Parameters<FilmCall<unknown>>): FilmWire {
  return [asPolarization(p), a, asLayer(f), complex(s), w, t];
}
/** Total-reflection p-minus-s phase difference. @customfunction TIR_PHASE_DIFFERENCE @param incident Finite dimensionless index > transmitted > 0. @param transmitted Dimensionless finite index > 0. @param angle Finite radians above critical angle and below pi/2. @returns Phase difference in radians. */
export function tirPhaseDifference(incident: number, transmitted: number, angle: number): number {
  return call(() => engine().f64.tirPhaseDifference(incident, transmitted, angle));
}
/** Evanescent field 1/e penetration depth. @customfunction PENETRATION_DEPTH @param incident Finite dimensionless index > transmitted > 0. @param transmitted Dimensionless finite index > 0. @param angle Finite radians above critical angle and below pi/2. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @returns Depth in the wavelength unit. */
export function penetrationDepth(
  incident: number,
  transmitted: number,
  angle: number,
  wavelength: number,
): number {
  return call(() => engine().f64.penetrationDepth(incident, transmitted, angle, wavelength));
}
/** Integrate a spectrum with caller weights. @customfunction TRISTIMULUS @param spectrum Nonempty finite dimensionless range, flattened row by row. @param x_weights Finite weights matching spectrum length; units cancel. @param y_weights Finite weights matching spectrum length; nonzero sum; units cancel. @param z_weights Finite weights matching spectrum length; units cancel. @returns One row X, Y, Z; perfect reflector Y = 100. */
export function tristimulus(
  spectrum: Range,
  x_weights: Range,
  y_weights: Range,
  z_weights: Range,
): Range {
  return range(() =>
    engine().f64.tristimulus(spectrum.flat(), x_weights.flat(), y_weights.flat(), z_weights.flat()),
  );
}
/** Normalize tristimulus values. @customfunction CHROMATICITY @param xyz Finite X, Y, Z range with nonzero sum; common scale. @returns One row x, y, dimensionless. */
export function chromaticity(xyz: Range): Range {
  return range(() => engine().f64.chromaticity(triple(xyz)));
}
/** Convert XYZ relative to a reference white. @customfunction CIELAB @param xyz Finite nonnegative X, Y, Z range on the white scale. @param white Finite positive Xn, Yn, Zn range on the XYZ scale. @returns One row L*, a*, b*, dimensionless. */
export function cielab(xyz: Range, white: Range): Range {
  return range(() => engine().f64.cielab(triple(xyz), triple(white)));
}
/** Convert CIELAB back to XYZ. @customfunction XYZ_FROM_CIELAB @param lab Finite dimensionless L*, a*, b* range. @param white Finite positive Xn, Yn, Zn range on the XYZ scale. @returns One row X, Y, Z on the white scale. */
export function xyzFromCielab(lab: Range, white: Range): Range {
  return range(() => engine().f64.xyzFromCielab(triple(lab), triple(white)));
}
/** Convert CIELAB to cylindrical coordinates. @customfunction CIELCH @param lab Finite dimensionless L*, a*, b* range. @returns One row L*, C* (dimensionless), h (radians in [0, 2 pi)). */
export function cielch(lab: Range): Range {
  return range(() => engine().f64.cielch(triple(lab)));
}
/** Colour difference with a common reference white. @customfunction DELTA_E76 @param lab1 Finite dimensionless L*, a*, b* range. @param lab2 Finite dimensionless L*, a*, b* range. @returns Dimensionless colour difference. */
export function deltaE76(lab1: Range, lab2: Range): number {
  return call(() => engine().f64.deltaE76(triple(lab1), triple(lab2)));
}
/** Colour difference with a common reference white. @customfunction DELTA_E2000 @param lab1 Finite dimensionless L*, a*, b* range. @param lab2 Finite dimensionless L*, a*, b* range. @returns Dimensionless colour difference. */
export function deltaE2000(lab1: Range, lab2: Range): number {
  return call(() => engine().f64.deltaE2000(triple(lab1), triple(lab2)));
}
/** Forward-wave normal index. @customfunction NORMAL_INDEX @param index Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns One row re, im, dimensionless. */
export function normalIndex(index: Range, tangential_index: number): Range {
  return range(() => engine().f64.normalIndex(complex(index), tangential_index));
}
/** Fresnel reflection. @customfunction FRESNEL_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns One row re, im, dimensionless amplitude. */
export const fresnelReflection: InterfaceCall<Range> = (...args) =>
  range(() => engine().f64.fresnelReflection(...interfaceArgs(args)));
/** Fresnel transmission. @customfunction FRESNEL_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns One row re, im, dimensionless amplitude. */
export const fresnelTransmission: InterfaceCall<Range> = (...args) =>
  range(() => engine().f64.fresnelTransmission(...interfaceArgs(args)));
/** Interface reflectance. @customfunction INTERFACE_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns Dimensionless flux fraction. */
export const interfaceReflectance: InterfaceCall<number> = (...args) =>
  call(() => engine().f64.interfaceReflectance(...interfaceArgs(args)));
/** Interface transmittance. @customfunction INTERFACE_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns Dimensionless flux fraction. */
export const interfaceTransmittance: InterfaceCall<number> = (...args) =>
  call(() => engine().f64.interfaceTransmittance(...interfaceArgs(args)));
/** Rough reflection. @customfunction ROUGH_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export const roughReflection: RoughCall<Range> = (...args) =>
  range(() => engine().f64.roughReflection(...interfaceArgs(args), args[4], args[5]));
/** Debye waller reflection. @customfunction DEBYE_WALLER_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export const debyeWallerReflection: RoughCall<Range> = (...args) =>
  range(() => engine().f64.debyeWallerReflection(...interfaceArgs(args), args[4], args[5]));
/** Rough transmission. @customfunction ROUGH_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export const roughTransmission: RoughCall<Range> = (...args) =>
  range(() => engine().f64.roughTransmission(...interfaceArgs(args), args[4], args[5]));
/** Rough interface reflectance. @customfunction ROUGH_INTERFACE_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns Dimensionless flux fraction. */
export const roughInterfaceReflectance: RoughCall<number> = (...args) =>
  call(() => engine().f64.roughInterfaceReflectance(...interfaceArgs(args), args[4], args[5]));
/** Coherent single-film reflection. @customfunction FILM_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, dimensionless amplitude. */
export const filmReflection: FilmCall<Range> = (...args) =>
  range(() => engine().f64.filmReflection(...filmArgs(args)));
/** Coherent single-film transmission. @customfunction FILM_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, dimensionless amplitude. */
export const filmTransmission: FilmCall<Range> = (...args) =>
  range(() => engine().f64.filmTransmission(...filmArgs(args)));
/** Coherent single-film reflectance. @customfunction FILM_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns Dimensionless flux fraction. */
export const filmReflectance: FilmCall<number> = (...args) =>
  call(() => engine().f64.filmReflectance(...filmArgs(args)));
/** Coherent single-film transmittance. @customfunction FILM_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns Dimensionless flux fraction. */
export const filmTransmittance: FilmCall<number> = (...args) =>
  call(() => engine().f64.filmTransmittance(...filmArgs(args)));
/** Complex phase thickness of one film. @customfunction FILM_PHASE_THICKNESS @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, in radians. */
export function filmPhaseThickness(
  ambient: number,
  film: Range,
  wavelength: number,
  angle: number,
): Range {
  return range(() => engine().f64.filmPhaseThickness(ambient, asLayer(film), wavelength, angle));
}
/** Wavelength of a nondispersive film extremum. @customfunction FILM_EXTREMUM_WAVELENGTH @param ambient Dimensionless finite lossless index > 0. @param film_index Dimensionless finite lossless index > 0. @param thickness Finite thickness > 0, in the wavelength unit. @param angle Finite incidence angle in [0, pi/2) radians. @param order Finite whole interference order >= 1. @returns Vacuum wavelength in the thickness unit. */
export function filmExtremumWavelength(
  ambient: number,
  film_index: number,
  thickness: number,
  angle: number,
  order: number,
): number {
  return call(() => {
    if (!Number.isInteger(order) || order < 1)
      throw new ThinfilmError(1281, "invalid_input", "order", "must be a finite whole number >= 1");
    return engine().f64.filmExtremumWavelength(ambient, film_index, thickness, angle, order);
  });
}
/** Thickness from adjacent extrema of the same kind. @customfunction FILM_THICKNESS_FROM_FRINGES @param ambient Dimensionless finite lossless index > 0. @param film_index Dimensionless finite lossless index > 0. @param angle Finite incidence angle in [0, pi/2) radians. @param wavelength_1 Finite vacuum wavelength > 0, in the thickness unit. @param wavelength_2 Finite vacuum wavelength > 0, different from wavelength_1. @returns Thickness in the wavelength unit. */
export function filmThicknessFromFringes(
  ambient: number,
  film_index: number,
  angle: number,
  wavelength_1: number,
  wavelength_2: number,
): number {
  return call(() =>
    engine().f64.filmThicknessFromFringes(ambient, film_index, angle, wavelength_1, wavelength_2),
  );
}
/** Flux surviving one layer crossing. @customfunction INTERNAL_TRANSMITTANCE @param layer Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @returns Dimensionless flux fraction. */
export function internalTransmittance(
  layer: Range,
  tangential_index: number,
  wavelength: number,
): number {
  return call(() =>
    engine().f64.internalTransmittance(asLayer(layer), tangential_index, wavelength),
  );
}
/** Sum incoherent front and back surface reflections. @customfunction CASCADE_REFLECTANCE @param front_reflectance Dimensionless finite energy-flux fraction in [0, 1]. @param front_transmittance Dimensionless finite energy-flux fraction in [0, 1]. @param front_reflectance_back Dimensionless finite energy-flux fraction in [0, 1]. @param front_transmittance_back Dimensionless finite energy-flux fraction in [0, 1]. @param back_reflectance Dimensionless finite energy-flux fraction in [0, 1]. @param internal Dimensionless finite energy-flux fraction in [0, 1]. @returns Dimensionless reflected flux fraction. */
export function cascadeReflectance(
  front_reflectance: number,
  front_transmittance: number,
  front_reflectance_back: number,
  front_transmittance_back: number,
  back_reflectance: number,
  internal: number,
): number {
  return call(() =>
    engine().f64.cascadeReflectance(
      front_reflectance,
      front_transmittance,
      front_reflectance_back,
      front_transmittance_back,
      back_reflectance,
      internal,
    ),
  );
}

function integer(value: number, name: string, maximum: number): number {
  if (!Number.isInteger(value) || value < 0 || value > maximum)
    throw new ThinfilmError(1, "invalid_input", name, "must be a finite whole number in range");
  return value;
}
function asLayers(values: Range): Layer[] {
  const flat = values.flat();
  if (flat.length % 3 !== 0)
    throw new ThinfilmError(100, "bad_call", "layers", "expected n, k, thickness triples");
  return Array.from({ length: flat.length / 3 }, (_, i): Layer =>
    asLayer([flat.slice(i * 3, i * 3 + 3)]),
  );
}
type StackCall<T> = FilmCall<T>;
type SlabCall = (
  polarization: number,
  ambient: number,
  slab: Range,
  exit: number,
  wavelength: number,
  angle: number,
) => number;
type IncCall = (
  polarization: number,
  ambient: number,
  layers: Range,
  exit: number,
  wavelength: number,
  angle: number,
) => number;
function stackArgs([p, a, l, s, w, t]: Parameters<StackCall<unknown>>): [
  Polarization,
  number,
  Layer[],
  Complex,
  number,
  number,
] {
  return [asPolarization(p), a, asLayers(l), complex(s), w, t];
}
/** Sum incoherent transmitted flux; requires front_reflectance_back * back_reflectance * internal^2 < 1. @customfunction CASCADE_TRANSMITTANCE @param front_transmittance Dimensionless finite flux fraction in [0, 1]. @param front_reflectance_back Dimensionless finite flux fraction in [0, 1]. @param back_reflectance Dimensionless finite flux fraction in [0, 1]. @param back_transmittance Dimensionless finite flux fraction in [0, 1]. @param internal Dimensionless finite flux fraction in [0, 1]. @returns Dimensionless flux fraction. */
export function cascadeTransmittance(
  front_transmittance: number,
  front_reflectance_back: number,
  back_reflectance: number,
  back_transmittance: number,
  internal: number,
): number {
  return call(() =>
    engine().f64.cascadeTransmittance(
      front_transmittance,
      front_reflectance_back,
      back_reflectance,
      back_transmittance,
      internal,
    ),
  );
}
/** Bare slab flux with interference averaged out. @customfunction SLAB_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param slab Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit. @param exit Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const slabReflectance: SlabCall = (p, a, slab, exit, w, t) =>
  call(() => engine().f64.slabReflectance(asPolarization(p), a, asLayer(slab), exit, w, t));
/** Bare slab flux with interference averaged out. @customfunction SLAB_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param slab Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit. @param exit Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const slabTransmittance: SlabCall = (p, a, slab, exit, w, t) =>
  call(() => engine().f64.slabTransmittance(asPolarization(p), a, asLayer(slab), exit, w, t));
/** Incoherent stack flux with interference averaged out. @customfunction INCOHERENT_STACK_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param exit Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const incoherentStackReflectance: IncCall = (p, a, ls, exit, w, t) =>
  call(() =>
    engine().f64.incoherentStackReflectance(asPolarization(p), a, asLayers(ls), exit, w, t),
  );
/** Incoherent stack flux with interference averaged out. @customfunction INCOHERENT_STACK_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param exit Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const incoherentStackTransmittance: IncCall = (p, a, ls, exit, w, t) =>
  call(() =>
    engine().f64.incoherentStackTransmittance(asPolarization(p), a, asLayers(ls), exit, w, t),
  );
/** Incoherent stack flux with interference averaged out. @customfunction INCOHERENT_STACK_ABSORPTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param exit Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const incoherentStackAbsorptance: IncCall = (p, a, ls, exit, w, t) =>
  call(() =>
    engine().f64.incoherentStackAbsorptance(asPolarization(p), a, asLayers(ls), exit, w, t),
  );
/** Quarter-wave layer thickness. @customfunction QUARTER_WAVE_THICKNESS @param index Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param tangential_index Dimensionless finite tangential index >= 0 and < index. @returns Thickness in the wavelength length unit. */
export function quarterWaveThickness(
  index: number,
  wavelength: number,
  tangential_index: number,
): number {
  return call(() => engine().f64.quarterWaveThickness(index, wavelength, tangential_index));
}
/** Lossless Bragg mirror reflectance at normal incidence and design wavelength. @customfunction BRAGG_REFLECTANCE @param high Dimensionless finite lossless index > 0. @param low Dimensionless finite lossless index > 0. @param pairs Dimensionless whole pair count in [0, 4294967295]. @param ambient Dimensionless finite lossless index > 0. @param substrate Dimensionless finite lossless index > 0. @returns Dimensionless reflected flux fraction. */
export function braggReflectance(
  high: number,
  low: number,
  pairs: number,
  ambient: number,
  substrate: number,
): number {
  return call(() =>
    engine().f64.braggReflectance(
      high,
      low,
      integer(pairs, "pairs", 0xffffffff),
      ambient,
      substrate,
    ),
  );
}
/** Ideal quarter-wave AR film index at normal incidence. @customfunction IDEAL_AR_INDEX @param ambient Dimensionless finite lossless index > 0. @param substrate Dimensionless finite lossless index > 0. @returns Dimensionless index. */
export function idealArIndex(ambient: number, substrate: number): number {
  return call(() => engine().f64.idealArIndex(ambient, substrate));
}
/** Quarter-wave AR reflectance at normal incidence. @customfunction QUARTER_WAVE_AR_REFLECTANCE @param ambient Dimensionless finite lossless index > 0. @param film Dimensionless finite lossless index > 0. @param substrate Dimensionless finite lossless index > 0. @returns Dimensionless reflected flux fraction. */
export function quarterWaveArReflectance(ambient: number, film: number, substrate: number): number {
  return call(() => engine().f64.quarterWaveArReflectance(ambient, film, substrate));
}
/** Design two lossless layers at normal incidence. @customfunction V_COAT_THICKNESSES @param ambient Dimensionless finite lossless index > 0. @param outer Dimensionless finite lossless index > 0. @param inner Dimensionless finite lossless index > 0. @param substrate Dimensionless finite lossless index > 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @returns One row outer, inner thickness in the wavelength length unit. */
export function vCoatThicknesses(
  ambient: number,
  outer: number,
  inner: number,
  substrate: number,
  wavelength: number,
): Range {
  return range(() => engine().f64.vCoatThicknesses(ambient, outer, inner, substrate, wavelength));
}
/** Full relative Bragg band width at normal incidence. @customfunction BRAGG_BANDWIDTH @param high Dimensionless finite lossless index > 0. @param low Dimensionless finite lossless index > 0. @returns Dimensionless width in g = lambda0 / lambda. */
export function braggBandwidth(high: number, low: number): number {
  return call(() => engine().f64.braggBandwidth(high, low));
}
/** Coherent stack response. @customfunction STACK_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns One row re, im, dimensionless amplitude. */
export const stackReflection: StackCall<Range> = (...args) =>
  range(() => engine().f64.stackReflection(...stackArgs(args)));
/** Coherent stack response. @customfunction STACK_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns One row re, im, dimensionless amplitude. */
export const stackTransmission: StackCall<Range> = (...args) =>
  range(() => engine().f64.stackTransmission(...stackArgs(args)));
/** Coherent stack response. @customfunction STACK_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const stackReflectance: StackCall<number> = (...args) =>
  call(() => engine().f64.stackReflectance(...stackArgs(args)));
/** Coherent stack response. @customfunction STACK_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const stackTransmittance: StackCall<number> = (...args) =>
  call(() => engine().f64.stackTransmittance(...stackArgs(args)));
/** Coherent stack response. @customfunction STACK_ABSORPTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Dimensionless flux fraction. */
export const stackAbsorptance: StackCall<number> = (...args) =>
  call(() => engine().f64.stackAbsorptance(...stackArgs(args)));
/** Coherent stack response. @customfunction STACK_LAYER_ABSORPTANCES @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns Column of dimensionless layer absorptances, ambient to substrate. */
export const stackLayerAbsorptances: StackCall<Range> = (...args) =>
  call(() =>
    engine()
      .f64.stackLayerAbsorptances(...stackArgs(args))
      .map((v): number[] => [v]),
  );
type LayerCall = (...args: [...Parameters<StackCall<number>>, layer: number]) => number;
type ProfileCall = (
  ...args: [...Parameters<StackCall<number>>, layer: number, depth: number]
) => number;
/** Absorbed flux fraction in one coherent layer. @customfunction STACK_LAYER_ABSORPTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @param layer Zero-based dimensionless whole layer index in [0, layer count). @returns Dimensionless flux fraction. */
export const stackLayerAbsorptance: LayerCall = (p, a, ls, sub, w, t, layer) =>
  call(() =>
    engine().f64.stackLayerAbsorptance(
      ...stackArgs([p, a, ls, sub, w, t]),
      integer(layer, "layer", asLayers(ls).length - 1),
    ),
  );
/** Coherent stack layer flux fraction. @customfunction STACK_FLUX_AT @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @param layer Zero-based dimensionless whole layer index in [0, layer count). @param depth Finite depth from layer top in the thickness unit, in [0, thickness]. @returns Dimensionless flux fraction. */
export const stackFluxAt: ProfileCall = (p, a, ls, sub, w, t, layer, depth) =>
  call(() =>
    engine().f64.stackFluxAt(
      ...stackArgs([p, a, ls, sub, w, t]),
      integer(layer, "layer", asLayers(ls).length - 1),
      depth,
    ),
  );
/** Coherent stack layer absorption density. @customfunction STACK_ABSORPTION_DENSITY @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @param layer Zero-based dimensionless whole layer index in [0, layer count). @param depth Finite depth from layer top in the thickness unit, in [0, thickness]. @returns Absorbed fraction per thickness length unit. */
export const stackAbsorptionDensity: ProfileCall = (p, a, ls, sub, w, t, layer, depth) =>
  call(() =>
    engine().f64.stackAbsorptionDensity(
      ...stackArgs([p, a, ls, sub, w, t]),
      integer(layer, "layer", asLayers(ls).length - 1),
      depth,
    ),
  );
/** Angles of complex reflection amplitudes. @customfunction ELLIPSOMETRIC_ANGLES @param r_p Range re, im, dimensionless finite parts and nonzero modulus. @param r_s Range re, im, dimensionless finite parts. Nonzero modulus. @returns One row psi in [0, pi/2], delta in [-pi, pi], radians. */
export function ellipsometricAngles(r_p: Range, r_s: Range): Range {
  return range(() => engine().f64.ellipsometricAngles(complex(r_p), complex(r_s)));
}
/** Two-phase pseudo dielectric function of reflection amplitudes. @customfunction PSEUDO_DIELECTRIC @param r_p Range re, im, dimensionless finite parts. @param r_s Range re, im, dimensionless finite parts. Nonzero modulus. @param ambient Dimensionless finite lossless index > 0. @param angle Finite incidence angle in radians, in (0, pi/2). @returns One row re, im, dimensionless. */
export function pseudoDielectric(r_p: Range, r_s: Range, ambient: number, angle: number): Range {
  return range(() => engine().f64.pseudoDielectric(complex(r_p), complex(r_s), ambient, angle));
}
/** Ellipsometric angles of a coherent stack. @customfunction STACK_ELLIPSOMETRIC_ANGLES @param ambient Dimensionless finite lossless index > 0. @param layers Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. @param substrate Range n, k; dimensionless finite n > 0, k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness length unit. @param angle Finite incidence angle in radians, in [0, pi/2). @returns One row psi in [0, pi/2], delta in [-pi, pi], radians. */
export function stackEllipsometricAngles(
  ambient: number,
  layers: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
): Range {
  return range(() =>
    engine().f64.stackEllipsometricAngles(
      ambient,
      asLayers(layers),
      complex(substrate),
      wavelength,
      angle,
    ),
  );
}
/** Complex reflection ratio from measured angles. @customfunction RHO_FROM_ANGLES @param psi Finite psi in radians, in [0, pi/2). @param delta Finite delta in radians. @returns One row re, im, dimensionless. */
export function rhoFromAngles(psi: number, delta: number): Range {
  return range(() => engine().f64.rhoFromAngles(psi, delta));
}
/** Normalized ellipsometric N, C, S values. @customfunction ELLIPSOMETRIC_NSC @param psi Finite psi in radians, in [0, pi/2). @param delta Finite delta in radians. @returns One row N, C, S, dimensionless. */
export function ellipsometricNsc(psi: number, delta: number): Range {
  return range(() => engine().f64.ellipsometricNsc(psi, delta));
}
/** Two-phase pseudo dielectric function from measured angles. @customfunction PSEUDO_DIELECTRIC_FROM_ANGLES @param psi Finite psi in radians, in [0, pi/2). @param delta Finite delta in radians. @param ambient Dimensionless finite lossless index > 0. @param angle Finite incidence angle in radians, in (0, pi/2). @returns One row re, im, dimensionless. */
export function pseudoDielectricFromAngles(
  psi: number,
  delta: number,
  ambient: number,
  angle: number,
): Range {
  return range(() => engine().f64.pseudoDielectricFromAngles(psi, delta, ambient, angle));
}
