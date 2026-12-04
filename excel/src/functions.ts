import {
  ThinfilmError,
  type Complex,
  type Layer,
  type Triple,
  type Polarization,
} from "../../wasm/js/thinfilm.js";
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
    throw new ThinfilmError(100, "bad_call", "", `expected ${count} values`);
  return values;
}
function complex(range: Range): Complex {
  const [re, im] = fields(range, 2);
  return { re: re ?? Number.NaN, im: im ?? Number.NaN };
}
function layer(range: Range): Layer {
  const [re, im, thickness] = fields(range, 3);
  return {
    index: { re: re ?? Number.NaN, im: im ?? Number.NaN },
    thickness: thickness ?? Number.NaN,
  };
}
function triple(range: Range): Triple {
  return fields(range, 3) as unknown as Triple;
}
function polarization(value: number): Polarization {
  if (!Number.isInteger(value) || value < 0 || value > 1)
    throw new ThinfilmError(100, "bad_call", "", "polarization must be 0 (S) or 1 (P)");
  return value as Polarization;
}
function row(value: Complex): Range {
  return [[value.re, value.im]];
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
  return call(() => [
    [
      ...engine().f64.tristimulus(
        spectrum.flat(),
        x_weights.flat(),
        y_weights.flat(),
        z_weights.flat(),
      ),
    ],
  ]);
}

/** Normalize tristimulus values. @customfunction CHROMATICITY @param xyz Finite X, Y, Z range with nonzero sum; common scale. @returns One row x, y, dimensionless. */
export function chromaticity(xyz: Range): Range {
  return call(() => [[...engine().f64.chromaticity(triple(xyz))]]);
}

/** Convert XYZ relative to a reference white. @customfunction CIELAB @param xyz Finite nonnegative X, Y, Z range on the white scale. @param white Finite positive Xn, Yn, Zn range on the XYZ scale. @returns One row L*, a*, b*, dimensionless. */
export function cielab(xyz: Range, white: Range): Range {
  return call(() => [[...engine().f64.cielab(triple(xyz), triple(white))]]);
}

/** Convert CIELAB back to XYZ. @customfunction XYZ_FROM_CIELAB @param lab Finite dimensionless L*, a*, b* range. @param white Finite positive Xn, Yn, Zn range on the XYZ scale. @returns One row X, Y, Z on the white scale. */
export function xyzFromCielab(lab: Range, white: Range): Range {
  return call(() => [[...engine().f64.xyzFromCielab(triple(lab), triple(white))]]);
}

/** Convert CIELAB to cylindrical coordinates. @customfunction CIELCH @param lab Finite dimensionless L*, a*, b* range. @returns One row L*, C* (dimensionless), h (radians in [0, 2 pi)). */
export function cielch(lab: Range): Range {
  return call(() => [[...engine().f64.cielch(triple(lab))]]);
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
  return call(() => row(engine().f64.normalIndex(complex(index), tangential_index)));
}

/** Fresnel reflection. @customfunction FRESNEL_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns One row re, im, dimensionless amplitude. */
export function fresnelReflection(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
): Range {
  return call(() =>
    row(
      engine().f64.fresnelReflection(
        polarization(polarization),
        complex(incident),
        complex(transmitted),
        tangential_index,
      ),
    ),
  );
}

/** Fresnel transmission. @customfunction FRESNEL_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns One row re, im, dimensionless amplitude. */
export function fresnelTransmission(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
): Range {
  return call(() =>
    row(
      engine().f64.fresnelTransmission(
        polarization(polarization),
        complex(incident),
        complex(transmitted),
        tangential_index,
      ),
    ),
  );
}

/** Interface reflectance. @customfunction INTERFACE_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns Dimensionless flux fraction. */
export function interfaceReflectance(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
): number {
  return call(() =>
    engine().f64.interfaceReflectance(
      polarization(polarization),
      complex(incident),
      complex(transmitted),
      tangential_index,
    ),
  );
}

/** Interface transmittance. @customfunction INTERFACE_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @returns Dimensionless flux fraction. */
export function interfaceTransmittance(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
): number {
  return call(() =>
    engine().f64.interfaceTransmittance(
      polarization(polarization),
      complex(incident),
      complex(transmitted),
      tangential_index,
    ),
  );
}

/** Rough reflection. @customfunction ROUGH_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export function roughReflection(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
  wavelength: number,
  roughness: number,
): Range {
  return call(() =>
    row(
      engine().f64.roughReflection(
        polarization(polarization),
        complex(incident),
        complex(transmitted),
        tangential_index,
        wavelength,
        roughness,
      ),
    ),
  );
}

/** Debye waller reflection. @customfunction DEBYE_WALLER_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export function debyeWallerReflection(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
  wavelength: number,
  roughness: number,
): Range {
  return call(() =>
    row(
      engine().f64.debyeWallerReflection(
        polarization(polarization),
        complex(incident),
        complex(transmitted),
        tangential_index,
        wavelength,
        roughness,
      ),
    ),
  );
}

/** Rough transmission. @customfunction ROUGH_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns One row re, im, dimensionless amplitude. */
export function roughTransmission(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
  wavelength: number,
  roughness: number,
): Range {
  return call(() =>
    row(
      engine().f64.roughTransmission(
        polarization(polarization),
        complex(incident),
        complex(transmitted),
        tangential_index,
        wavelength,
        roughness,
      ),
    ),
  );
}

/** Rough interface reflectance. @customfunction ROUGH_INTERFACE_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param incident Dimensionless n, k range, finite n > 0 and k >= 0. @param transmitted Dimensionless n, k range, finite n > 0 and k >= 0. @param tangential_index Dimensionless finite tangential index >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param roughness Finite RMS roughness >= 0, in the wavelength unit. @returns Dimensionless flux fraction. */
export function roughInterfaceReflectance(
  polarization: number,
  incident: Range,
  transmitted: Range,
  tangential_index: number,
  wavelength: number,
  roughness: number,
): number {
  return call(() =>
    engine().f64.roughInterfaceReflectance(
      polarization(polarization),
      complex(incident),
      complex(transmitted),
      tangential_index,
      wavelength,
      roughness,
    ),
  );
}

/** Coherent single-film reflection. @customfunction FILM_REFLECTION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, dimensionless amplitude. */
export function filmReflection(
  polarization: number,
  ambient: number,
  film: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
): Range {
  return call(() =>
    row(
      engine().f64.filmReflection(
        polarization(polarization),
        ambient,
        layer(film),
        complex(substrate),
        wavelength,
        angle,
      ),
    ),
  );
}

/** Coherent single-film transmission. @customfunction FILM_TRANSMISSION @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, dimensionless amplitude. */
export function filmTransmission(
  polarization: number,
  ambient: number,
  film: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
): Range {
  return call(() =>
    row(
      engine().f64.filmTransmission(
        polarization(polarization),
        ambient,
        layer(film),
        complex(substrate),
        wavelength,
        angle,
      ),
    ),
  );
}

/** Coherent single-film reflectance. @customfunction FILM_REFLECTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns Dimensionless flux fraction. */
export function filmReflectance(
  polarization: number,
  ambient: number,
  film: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
): number {
  return call(() =>
    engine().f64.filmReflectance(
      polarization(polarization),
      ambient,
      layer(film),
      complex(substrate),
      wavelength,
      angle,
    ),
  );
}

/** Coherent single-film transmittance. @customfunction FILM_TRANSMITTANCE @param polarization Dimensionless enum integer: 0 = S, 1 = P. @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param substrate Dimensionless n, k range, finite n > 0 and k >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns Dimensionless flux fraction. */
export function filmTransmittance(
  polarization: number,
  ambient: number,
  film: Range,
  substrate: Range,
  wavelength: number,
  angle: number,
): number {
  return call(() =>
    engine().f64.filmTransmittance(
      polarization(polarization),
      ambient,
      layer(film),
      complex(substrate),
      wavelength,
      angle,
    ),
  );
}

/** Complex phase thickness of one film. @customfunction FILM_PHASE_THICKNESS @param ambient Dimensionless finite lossless index > 0. @param film Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. @param wavelength Finite vacuum wavelength > 0, in the thickness unit. @param angle Finite incidence angle in [0, pi/2) radians. @returns One row re, im, in radians. */
export function filmPhaseThickness(
  ambient: number,
  film: Range,
  wavelength: number,
  angle: number,
): Range {
  return call(() => row(engine().f64.filmPhaseThickness(ambient, layer(film), wavelength, angle)));
}

/** Wavelength of a nondispersive film extremum. @customfunction FILM_EXTREMUM_WAVELENGTH @param ambient Dimensionless finite lossless index > 0. @param film_index Dimensionless finite lossless index > 0. @param thickness Finite thickness > 0, in the wavelength unit. @param angle Finite incidence angle in [0, pi/2) radians. @param order Finite whole interference order >= 1. @returns Vacuum wavelength in the thickness unit. */
export function filmExtremumWavelength(
  ambient: number,
  film_index: number,
  thickness: number,
  angle: number,
  order: number,
): number {
  return call(() =>
    engine().f64.filmExtremumWavelength(ambient, film_index, thickness, angle, order),
  );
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
  return call(() => engine().f64.internalTransmittance(layer(layer), tangential_index, wavelength));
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
