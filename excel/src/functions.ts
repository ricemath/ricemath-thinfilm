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
