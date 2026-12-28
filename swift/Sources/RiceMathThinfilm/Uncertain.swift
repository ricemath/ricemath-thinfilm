// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathThinfilm

public func normalIndex(index: MeasuredComplex, tangentialIndex: Measured) throws -> UncertainComplex {
    var c_index = index.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_normal_index_u(&c_index, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func fresnelReflection(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured) throws -> UncertainComplex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_reflection_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func fresnelTransmission(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured) throws -> UncertainComplex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_transmission_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func interfaceReflectance(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured) throws -> UncertainResult {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_reflectance_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func interfaceTransmittance(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured) throws -> UncertainResult {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_transmittance_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func brewsterAngle(incident: Measured, transmitted: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_brewster_angle_u(incident.c, transmitted.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func criticalAngle(incident: Measured, transmitted: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_critical_angle_u(incident.c, transmitted.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func refractionAngle(incident: Measured, transmitted: Measured, angle: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_refraction_angle_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func filmReflection(polarization: Polarization, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured) throws -> UncertainComplex {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflection_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func filmTransmission(polarization: Polarization, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured) throws -> UncertainComplex {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmission_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func filmReflectance(polarization: Polarization, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured) throws -> UncertainResult {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflectance_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func filmTransmittance(polarization: Polarization, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured) throws -> UncertainResult {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmittance_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func internalTransmittance(layer: MeasuredLayer, tangentialIndex: Measured, wavelength: Measured) throws -> UncertainResult {
    var c_layer = layer.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_internal_transmittance_u(&c_layer, tangentialIndex.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func cascadeReflectance(frontReflectance: Measured, frontTransmittance: Measured, frontReflectanceBack: Measured, frontTransmittanceBack: Measured, backReflectance: Measured, internalValue: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_reflectance_u(frontReflectance.c, frontTransmittance.c, frontReflectanceBack.c, frontTransmittanceBack.c, backReflectance.c, internalValue.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func cascadeTransmittance(frontTransmittance: Measured, frontReflectanceBack: Measured, backReflectance: Measured, backTransmittance: Measured, internalValue: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_transmittance_u(frontTransmittance.c, frontReflectanceBack.c, backReflectance.c, backTransmittance.c, internalValue.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func slabReflectance(polarization: Polarization, ambient: Measured, slab: MeasuredLayer, exit: Measured, wavelength: Measured, angle: Measured) throws -> UncertainResult {
    var c_slab = slab.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_reflectance_u(polarization.rawValue, ambient.c, &c_slab, exit.c, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func slabTransmittance(polarization: Polarization, ambient: Measured, slab: MeasuredLayer, exit: Measured, wavelength: Measured, angle: Measured) throws -> UncertainResult {
    var c_slab = slab.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_transmittance_u(polarization.rawValue, ambient.c, &c_slab, exit.c, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func pseudoDielectric(rP: MeasuredComplex, rS: MeasuredComplex, ambient: Measured, angle: Measured) throws -> UncertainComplex {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_u(&c_r_p, &c_r_s, ambient.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func quarterWaveThickness(index: Measured, wavelength: Measured, tangentialIndex: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_thickness_u(index.c, wavelength.c, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func braggReflectance(high: Measured, low: Measured, pairs: UInt32, ambient: Measured, substrate: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_reflectance_u(high.c, low.c, pairs, ambient.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func braggBandwidth(high: Measured, low: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_bandwidth_u(high.c, low.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func ellipsometricAngles(rP: MeasuredComplex, rS: MeasuredComplex) throws -> [UncertainResult] {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = [rm_thinfilm_measured](repeating: rm_thinfilm_measured(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_angles_u(&c_r_p, &c_r_s, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResult(out[$0], note[$0]) }
}
public func idealArIndex(ambient: Measured, substrate: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ideal_ar_index_u(ambient.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func quarterWaveArReflectance(ambient: Measured, film: Measured, substrate: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_ar_reflectance_u(ambient.c, film.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func vCoatThicknesses(ambient: Measured, outer: Measured, inner: Measured, substrate: Measured, wavelength: Measured) throws -> [UncertainResult] {
    var out = [rm_thinfilm_measured](repeating: rm_thinfilm_measured(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_v_coat_thicknesses_u(ambient.c, outer.c, inner.c, substrate.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResult(out[$0], note[$0]) }
}
public func rhoFromAngles(psi: Measured, delta: Measured) throws -> UncertainComplex {
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rho_from_angles_u(psi.c, delta.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func ellipsometricNsc(psi: Measured, delta: Measured) throws -> [UncertainResult] {
    var out = [rm_thinfilm_measured](repeating: rm_thinfilm_measured(), count: 3)
    var note = [Int32](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_nsc_u(psi.c, delta.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<3).map { UncertainResult(out[$0], note[$0]) }
}
public func pseudoDielectricFromAngles(psi: Measured, delta: Measured, ambient: Measured, angle: Measured) throws -> UncertainComplex {
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_from_angles_u(psi.c, delta.c, ambient.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func tirPhaseShifts(incident: Measured, transmitted: Measured, angle: Measured) throws -> [UncertainResult] {
    var out = [rm_thinfilm_measured](repeating: rm_thinfilm_measured(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_shifts_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResult(out[$0], note[$0]) }
}
public func tirPhaseDifference(incident: Measured, transmitted: Measured, angle: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_difference_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func penetrationDepth(incident: Measured, transmitted: Measured, angle: Measured, wavelength: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_penetration_depth_u(incident.c, transmitted.c, angle.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func roughReflection(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured) throws -> UncertainComplex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_reflection_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func debyeWallerReflection(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured) throws -> UncertainComplex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_debye_waller_reflection_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func roughTransmission(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured) throws -> UncertainComplex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_transmission_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func roughInterfaceReflectance(polarization: Polarization, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured) throws -> UncertainResult {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_interface_reflectance_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func filmPhaseThickness(ambient: Measured, film: MeasuredLayer, wavelength: Measured, angle: Measured) throws -> UncertainComplex {
    var c_film = film.c
    var out = rm_thinfilm_measured_complex()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_phase_thickness_u(ambient.c, &c_film, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplex(out, note)
}
public func filmExtremumWavelength(ambient: Measured, filmIndex: Measured, thickness: Measured, angle: Measured, order: Double) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_extremum_wavelength_u(ambient.c, filmIndex.c, thickness.c, angle.c, order, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
public func filmThicknessFromFringes(ambient: Measured, filmIndex: Measured, angle: Measured, wavelength1: Measured, wavelength2: Measured) throws -> UncertainResult {
    var out = rm_thinfilm_measured()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_thickness_from_fringes_u(ambient.c, filmIndex.c, angle.c, wavelength1.c, wavelength2.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResult(out, note[0])
}
