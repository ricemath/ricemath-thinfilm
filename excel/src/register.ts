import { load } from "../../wasm/js/thinfilm.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import { uncertainAssociations } from "./uncertain_ids.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const associations = {
  BREWSTER_ANGLE: functions.brewsterAngle,
  CRITICAL_ANGLE: functions.criticalAngle,
  REFRACTION_ANGLE: functions.refractionAngle,
  TIR_PHASE_SHIFTS: functions.tirPhaseShifts,
  TIR_PHASE_DIFFERENCE: functions.tirPhaseDifference,
  PENETRATION_DEPTH: functions.penetrationDepth,
  TRISTIMULUS: functions.tristimulus,
  CHROMATICITY: functions.chromaticity,
  CIELAB: functions.cielab,
  XYZ_FROM_CIELAB: functions.xyzFromCielab,
  CIELCH: functions.cielch,
  DELTA_E76: functions.deltaE76,
  DELTA_E2000: functions.deltaE2000,
  NORMAL_INDEX: functions.normalIndex,
  FRESNEL_REFLECTION: functions.fresnelReflection,
  FRESNEL_TRANSMISSION: functions.fresnelTransmission,
  INTERFACE_REFLECTANCE: functions.interfaceReflectance,
  INTERFACE_TRANSMITTANCE: functions.interfaceTransmittance,
  ROUGH_REFLECTION: functions.roughReflection,
  DEBYE_WALLER_REFLECTION: functions.debyeWallerReflection,
  ROUGH_TRANSMISSION: functions.roughTransmission,
  ROUGH_INTERFACE_REFLECTANCE: functions.roughInterfaceReflectance,
  FILM_REFLECTION: functions.filmReflection,
  FILM_TRANSMISSION: functions.filmTransmission,
  FILM_REFLECTANCE: functions.filmReflectance,
  FILM_TRANSMITTANCE: functions.filmTransmittance,
  FILM_PHASE_THICKNESS: functions.filmPhaseThickness,
  FILM_EXTREMUM_WAVELENGTH: functions.filmExtremumWavelength,
  FILM_THICKNESS_FROM_FRINGES: functions.filmThicknessFromFringes,
  INTERNAL_TRANSMITTANCE: functions.internalTransmittance,
  CASCADE_REFLECTANCE: functions.cascadeReflectance,
  CASCADE_TRANSMITTANCE: functions.cascadeTransmittance,
  SLAB_REFLECTANCE: functions.slabReflectance,
  SLAB_TRANSMITTANCE: functions.slabTransmittance,
  INCOHERENT_STACK_REFLECTANCE: functions.incoherentStackReflectance,
  INCOHERENT_STACK_TRANSMITTANCE: functions.incoherentStackTransmittance,
  INCOHERENT_STACK_ABSORPTANCE: functions.incoherentStackAbsorptance,
  QUARTER_WAVE_THICKNESS: functions.quarterWaveThickness,
  BRAGG_REFLECTANCE: functions.braggReflectance,
  IDEAL_AR_INDEX: functions.idealArIndex,
  QUARTER_WAVE_AR_REFLECTANCE: functions.quarterWaveArReflectance,
  V_COAT_THICKNESSES: functions.vCoatThicknesses,
  BRAGG_BANDWIDTH: functions.braggBandwidth,
  STACK_REFLECTION: functions.stackReflection,
  STACK_TRANSMISSION: functions.stackTransmission,
  STACK_REFLECTANCE: functions.stackReflectance,
  STACK_TRANSMITTANCE: functions.stackTransmittance,
  STACK_ABSORPTANCE: functions.stackAbsorptance,
  STACK_LAYER_ABSORPTANCES: functions.stackLayerAbsorptances,
  STACK_LAYER_ABSORPTANCE: functions.stackLayerAbsorptance,
  STACK_FLUX_AT: functions.stackFluxAt,
  STACK_ABSORPTION_DENSITY: functions.stackAbsorptionDensity,
  ELLIPSOMETRIC_ANGLES: functions.ellipsometricAngles,
  PSEUDO_DIELECTRIC: functions.pseudoDielectric,
  STACK_ELLIPSOMETRIC_ANGLES: functions.stackEllipsometricAngles,
  RHO_FROM_ANGLES: functions.rhoFromAngles,
  ELLIPSOMETRIC_NSC: functions.ellipsometricNsc,
  PSEUDO_DIELECTRIC_FROM_ANGLES: functions.pseudoDielectricFromAngles,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./thinfilm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load thinfilm.wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory(
    (code, message): Error =>
      new CustomFunctions.Error(
        { "#NUM!": codes.invalidNumber, "#N/A": codes.notAvailable, "#VALUE!": codes.invalidValue }[
          code
        ],
        message,
      ),
  );
  for (const [id, fn] of Object.entries({ ...associations, ...uncertainAssociations }))
    CustomFunctions.associate(id, fn);
});
