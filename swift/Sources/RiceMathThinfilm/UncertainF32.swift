// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathThinfilm

public func normalIndex(index: MeasuredComplexF32, tangentialIndex: MeasuredF32) throws -> UncertainComplexF32 {
    var c_index = index.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_normal_index_f32_u(&c_index, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func fresnelReflection(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32) throws -> UncertainComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_reflection_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func fresnelTransmission(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32) throws -> UncertainComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_transmission_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func interfaceReflectance(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32) throws -> UncertainResultF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_reflectance_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func interfaceTransmittance(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32) throws -> UncertainResultF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_transmittance_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func brewsterAngle(incident: MeasuredF32, transmitted: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_brewster_angle_f32_u(incident.c, transmitted.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func criticalAngle(incident: MeasuredF32, transmitted: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_critical_angle_f32_u(incident.c, transmitted.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func refractionAngle(incident: MeasuredF32, transmitted: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_refraction_angle_f32_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func filmReflection(polarization: Polarization, ambient: MeasuredF32, film: MeasuredLayerF32, substrate: MeasuredComplexF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainComplexF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflection_f32_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func filmTransmission(polarization: Polarization, ambient: MeasuredF32, film: MeasuredLayerF32, substrate: MeasuredComplexF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainComplexF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmission_f32_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func filmReflectance(polarization: Polarization, ambient: MeasuredF32, film: MeasuredLayerF32, substrate: MeasuredComplexF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflectance_f32_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func filmTransmittance(polarization: Polarization, ambient: MeasuredF32, film: MeasuredLayerF32, substrate: MeasuredComplexF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmittance_f32_u(polarization.rawValue, ambient.c, &c_film, &c_substrate, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func internalTransmittance(layer: MeasuredLayerF32, tangentialIndex: MeasuredF32, wavelength: MeasuredF32) throws -> UncertainResultF32 {
    var c_layer = layer.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_internal_transmittance_f32_u(&c_layer, tangentialIndex.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func cascadeReflectance(frontReflectance: MeasuredF32, frontTransmittance: MeasuredF32, frontReflectanceBack: MeasuredF32, frontTransmittanceBack: MeasuredF32, backReflectance: MeasuredF32, internalValue: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_reflectance_f32_u(frontReflectance.c, frontTransmittance.c, frontReflectanceBack.c, frontTransmittanceBack.c, backReflectance.c, internalValue.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func cascadeTransmittance(frontTransmittance: MeasuredF32, frontReflectanceBack: MeasuredF32, backReflectance: MeasuredF32, backTransmittance: MeasuredF32, internalValue: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_transmittance_f32_u(frontTransmittance.c, frontReflectanceBack.c, backReflectance.c, backTransmittance.c, internalValue.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func slabReflectance(polarization: Polarization, ambient: MeasuredF32, slab: MeasuredLayerF32, exit: MeasuredF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var c_slab = slab.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_reflectance_f32_u(polarization.rawValue, ambient.c, &c_slab, exit.c, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func slabTransmittance(polarization: Polarization, ambient: MeasuredF32, slab: MeasuredLayerF32, exit: MeasuredF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var c_slab = slab.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_transmittance_f32_u(polarization.rawValue, ambient.c, &c_slab, exit.c, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func pseudoDielectric(rP: MeasuredComplexF32, rS: MeasuredComplexF32, ambient: MeasuredF32, angle: MeasuredF32) throws -> UncertainComplexF32 {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_f32_u(&c_r_p, &c_r_s, ambient.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func quarterWaveThickness(index: MeasuredF32, wavelength: MeasuredF32, tangentialIndex: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_thickness_f32_u(index.c, wavelength.c, tangentialIndex.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func braggReflectance(high: MeasuredF32, low: MeasuredF32, pairs: UInt32, ambient: MeasuredF32, substrate: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_reflectance_f32_u(high.c, low.c, pairs, ambient.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func braggBandwidth(high: MeasuredF32, low: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_bandwidth_f32_u(high.c, low.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func ellipsometricAngles(rP: MeasuredComplexF32, rS: MeasuredComplexF32) throws -> [UncertainResultF32] {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = [rm_thinfilm_measured_f32](repeating: rm_thinfilm_measured_f32(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_angles_f32_u(&c_r_p, &c_r_s, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResultF32(out[$0], note[$0]) }
}
public func idealArIndex(ambient: MeasuredF32, substrate: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ideal_ar_index_f32_u(ambient.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func quarterWaveArReflectance(ambient: MeasuredF32, film: MeasuredF32, substrate: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_ar_reflectance_f32_u(ambient.c, film.c, substrate.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func vCoatThicknesses(ambient: MeasuredF32, outer: MeasuredF32, inner: MeasuredF32, substrate: MeasuredF32, wavelength: MeasuredF32) throws -> [UncertainResultF32] {
    var out = [rm_thinfilm_measured_f32](repeating: rm_thinfilm_measured_f32(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_v_coat_thicknesses_f32_u(ambient.c, outer.c, inner.c, substrate.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResultF32(out[$0], note[$0]) }
}
public func rhoFromAngles(psi: MeasuredF32, delta: MeasuredF32) throws -> UncertainComplexF32 {
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rho_from_angles_f32_u(psi.c, delta.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func ellipsometricNsc(psi: MeasuredF32, delta: MeasuredF32) throws -> [UncertainResultF32] {
    var out = [rm_thinfilm_measured_f32](repeating: rm_thinfilm_measured_f32(), count: 3)
    var note = [Int32](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_nsc_f32_u(psi.c, delta.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<3).map { UncertainResultF32(out[$0], note[$0]) }
}
public func pseudoDielectricFromAngles(psi: MeasuredF32, delta: MeasuredF32, ambient: MeasuredF32, angle: MeasuredF32) throws -> UncertainComplexF32 {
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_from_angles_f32_u(psi.c, delta.c, ambient.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func tirPhaseShifts(incident: MeasuredF32, transmitted: MeasuredF32, angle: MeasuredF32) throws -> [UncertainResultF32] {
    var out = [rm_thinfilm_measured_f32](repeating: rm_thinfilm_measured_f32(), count: 2)
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_shifts_f32_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return (0..<2).map { UncertainResultF32(out[$0], note[$0]) }
}
public func tirPhaseDifference(incident: MeasuredF32, transmitted: MeasuredF32, angle: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_difference_f32_u(incident.c, transmitted.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func penetrationDepth(incident: MeasuredF32, transmitted: MeasuredF32, angle: MeasuredF32, wavelength: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_penetration_depth_f32_u(incident.c, transmitted.c, angle.c, wavelength.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func roughReflection(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32, wavelength: MeasuredF32, roughness: MeasuredF32) throws -> UncertainComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_reflection_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func debyeWallerReflection(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32, wavelength: MeasuredF32, roughness: MeasuredF32) throws -> UncertainComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_debye_waller_reflection_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func roughTransmission(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32, wavelength: MeasuredF32, roughness: MeasuredF32) throws -> UncertainComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_transmission_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func roughInterfaceReflectance(polarization: Polarization, incident: MeasuredComplexF32, transmitted: MeasuredComplexF32, tangentialIndex: MeasuredF32, wavelength: MeasuredF32, roughness: MeasuredF32) throws -> UncertainResultF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_interface_reflectance_f32_u(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex.c, wavelength.c, roughness.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func filmPhaseThickness(ambient: MeasuredF32, film: MeasuredLayerF32, wavelength: MeasuredF32, angle: MeasuredF32) throws -> UncertainComplexF32 {
    var c_film = film.c
    var out = rm_thinfilm_measured_complex_f32()
    var note = [Int32](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_phase_thickness_f32_u(ambient.c, &c_film, wavelength.c, angle.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainComplexF32(out, note)
}
public func filmExtremumWavelength(ambient: MeasuredF32, filmIndex: MeasuredF32, thickness: MeasuredF32, angle: MeasuredF32, order: Float) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_extremum_wavelength_f32_u(ambient.c, filmIndex.c, thickness.c, angle.c, order, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
public func filmThicknessFromFringes(ambient: MeasuredF32, filmIndex: MeasuredF32, angle: MeasuredF32, wavelength1: MeasuredF32, wavelength2: MeasuredF32) throws -> UncertainResultF32 {
    var out = rm_thinfilm_measured_f32()
    var note: [Int32] = [0]
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_thickness_from_fringes_f32_u(ambient.c, filmIndex.c, angle.c, wavelength1.c, wavelength2.c, &out, &note, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return UncertainResultF32(out, note[0])
}
