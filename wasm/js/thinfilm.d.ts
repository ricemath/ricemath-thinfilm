/** Immutable complex result, also accepted as an input. */
export type Complex = Readonly<{re: number; im: number}>;
export type Layer = Readonly<{index: Complex; thickness: number}>;
export type Polarization = 0 | 1;
export type Pair = readonly [number, number];
export type Triple = readonly [number, number, number];
export type NumericArray = readonly number[] | Float32Array | Float64Array;
export type EllipsometricAngles = Pair;
export type Chromaticity = Pair;
export type TirPhaseShifts = Pair;
export type CoatThicknesses = Pair;
export type Tristimulus = Triple;
export type Cielab = Triple;
export type Cielch = Triple;
export type EllipsometricNsc = Triple;
export const STATUS: Readonly<{OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100}>;
export class ThinfilmError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}
/** Both precisions have these members; f32 inputs and outputs still use JS numbers. */
export interface Functions {
  call(name: string, args: NumericArray): readonly number[];
  normalIndex(index: Complex, tangentialIndex: number): Complex;
  fresnelReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number): Complex;
  fresnelTransmission(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number): Complex;
  interfaceReflectance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number): number;
  interfaceTransmittance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number): number;
  brewsterAngle(incident: number, transmitted: number): number;
  criticalAngle(incident: number, transmitted: number): number;
  refractionAngle(incident: number, transmitted: number, angle: number): number;
  filmReflection(polarization: Polarization, ambient: number, film: Layer, substrate: Complex, wavelength: number, angle: number): Complex;
  filmTransmission(polarization: Polarization, ambient: number, film: Layer, substrate: Complex, wavelength: number, angle: number): Complex;
  filmReflectance(polarization: Polarization, ambient: number, film: Layer, substrate: Complex, wavelength: number, angle: number): number;
  filmTransmittance(polarization: Polarization, ambient: number, film: Layer, substrate: Complex, wavelength: number, angle: number): number;
  internalTransmittance(layer: Layer, tangentialIndex: number, wavelength: number): number;
  cascadeReflectance(frontReflectance: number, frontTransmittance: number, frontReflectanceBack: number, frontTransmittanceBack: number, backReflectance: number, internal: number): number;
  cascadeTransmittance(frontTransmittance: number, frontReflectanceBack: number, backReflectance: number, backTransmittance: number, internal: number): number;
  slabReflectance(polarization: Polarization, ambient: number, slab: Layer, exit: number, wavelength: number, angle: number): number;
  slabTransmittance(polarization: Polarization, ambient: number, slab: Layer, exit: number, wavelength: number, angle: number): number;
  pseudoDielectric(rP: Complex, rS: Complex, ambient: number, angle: number): Complex;
  quarterWaveThickness(index: number, wavelength: number, tangentialIndex: number): number;
  braggReflectance(high: number, low: number, pairs: number, ambient: number, substrate: number): number;
  braggBandwidth(high: number, low: number): number;
  ellipsometricAngles(rP: Complex, rS: Complex): EllipsometricAngles;
  chromaticity(xyz: Triple): Chromaticity;
  cielab(xyz: Triple, white: Triple): Cielab;
  stackReflection(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): Complex;
  stackTransmission(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): Complex;
  stackReflectance(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): number;
  stackTransmittance(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): number;
  stackAbsorptance(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): number;
  tristimulus(spectrum: NumericArray, xWeights: NumericArray, yWeights: NumericArray, zWeights: NumericArray): Tristimulus;
  tirPhaseShifts(incident: number, transmitted: number, angle: number): TirPhaseShifts;
  tirPhaseDifference(incident: number, transmitted: number, angle: number): number;
  penetrationDepth(incident: number, transmitted: number, angle: number, wavelength: number): number;
  xyzFromCielab(lab: Triple, white: Triple): Tristimulus;
  cielch(lab: Triple): Cielch;
  deltaE76(lab1: Triple, lab2: Triple): number;
  deltaE2000(lab1: Triple, lab2: Triple): number;
  stackEllipsometricAngles(ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): EllipsometricAngles;
  rhoFromAngles(psi: number, delta: number): Complex;
  ellipsometricNsc(psi: number, delta: number): EllipsometricNsc;
  pseudoDielectricFromAngles(psi: number, delta: number, ambient: number, angle: number): Complex;
  filmPhaseThickness(ambient: number, film: Layer, wavelength: number, angle: number): Complex;
  filmExtremumWavelength(ambient: number, filmIndex: number, thickness: number, angle: number, order: number): number;
  filmThicknessFromFringes(ambient: number, filmIndex: number, angle: number, wavelength1: number, wavelength2: number): number;
  incoherentStackReflectance(polarization: Polarization, ambient: number, layers: readonly Layer[], exit: number, wavelength: number, angle: number): number;
  incoherentStackTransmittance(polarization: Polarization, ambient: number, layers: readonly Layer[], exit: number, wavelength: number, angle: number): number;
  incoherentStackAbsorptance(polarization: Polarization, ambient: number, layers: readonly Layer[], exit: number, wavelength: number, angle: number): number;
  idealArIndex(ambient: number, substrate: number): number;
  quarterWaveArReflectance(ambient: number, film: number, substrate: number): number;
  vCoatThicknesses(ambient: number, outer: number, inner: number, substrate: number, wavelength: number): CoatThicknesses;
  stackLayerAbsorptance(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number, layer: number): number;
  stackLayerAbsorptances(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number): readonly number[];
  stackFluxAt(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number, layer: number, depth: number): number;
  stackAbsorptionDensity(polarization: Polarization, ambient: number, layers: readonly Layer[], substrate: Complex, wavelength: number, angle: number, layer: number, depth: number): number;
  roughReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number, wavelength: number, roughness: number): Complex;
  debyeWallerReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number, wavelength: number, roughness: number): Complex;
  roughTransmission(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number, wavelength: number, roughness: number): Complex;
  roughInterfaceReflectance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: number, wavelength: number, roughness: number): number;
}
export interface ThinfilmModule {
  version: string;
  exports: WebAssembly.Exports & {memory: WebAssembly.Memory};
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the thinfilm.wasm file packaged next to thinfilm.js. */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ThinfilmModule>;
