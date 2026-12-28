// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathThinfilm

public func normalIndex(index: ComplexF32, tangentialIndex: Float) throws -> ComplexF32 {
    var c_index = index.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_normal_index_f32(&c_index, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func fresnelReflection(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float) throws -> ComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_reflection_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func fresnelTransmission(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float) throws -> ComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_transmission_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func interfaceReflectance(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float) throws -> Float {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_reflectance_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func interfaceTransmittance(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float) throws -> Float {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_transmittance_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func brewsterAngle(incident: Float, transmitted: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_brewster_angle_f32(incident, transmitted, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func criticalAngle(incident: Float, transmitted: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_critical_angle_f32(incident, transmitted, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func refractionAngle(incident: Float, transmitted: Float, angle: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_refraction_angle_f32(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmReflection(polarization: Polarization, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float) throws -> ComplexF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflection_f32(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func filmTransmission(polarization: Polarization, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float) throws -> ComplexF32 {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmission_f32(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func filmReflectance(polarization: Polarization, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflectance_f32(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmTransmittance(polarization: Polarization, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmittance_f32(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func internalTransmittance(layer: LayerF32, tangentialIndex: Float, wavelength: Float) throws -> Float {
    var c_layer = layer.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_internal_transmittance_f32(&c_layer, tangentialIndex, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cascadeReflectance(frontReflectance: Float, frontTransmittance: Float, frontReflectanceBack: Float, frontTransmittanceBack: Float, backReflectance: Float, internalValue: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_reflectance_f32(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internalValue, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cascadeTransmittance(frontTransmittance: Float, frontReflectanceBack: Float, backReflectance: Float, backTransmittance: Float, internalValue: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_transmittance_f32(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internalValue, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func slabReflectance(polarization: Polarization, ambient: Float, slab: LayerF32, exit: Float, wavelength: Float, angle: Float) throws -> Float {
    var c_slab = slab.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_reflectance_f32(polarization.rawValue, ambient, &c_slab, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func slabTransmittance(polarization: Polarization, ambient: Float, slab: LayerF32, exit: Float, wavelength: Float, angle: Float) throws -> Float {
    var c_slab = slab.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_transmittance_f32(polarization.rawValue, ambient, &c_slab, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func pseudoDielectric(rP: ComplexF32, rS: ComplexF32, ambient: Float, angle: Float) throws -> ComplexF32 {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_f32(&c_r_p, &c_r_s, ambient, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func quarterWaveThickness(index: Float, wavelength: Float, tangentialIndex: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_thickness_f32(index, wavelength, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func braggReflectance(high: Float, low: Float, pairs: UInt32, ambient: Float, substrate: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_reflectance_f32(high, low, pairs, ambient, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func braggBandwidth(high: Float, low: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_bandwidth_f32(high, low, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func ellipsometricAngles(rP: ComplexF32, rS: ComplexF32) throws -> [Float] {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_angles_f32(&c_r_p, &c_r_s, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func chromaticity(xyz: [Float]) throws -> [Float] {
    try requireCount(xyz, 3, "xyz")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_chromaticity_f32(xyz, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cielab(xyz: [Float], white: [Float]) throws -> [Float] {
    try requireCount(xyz, 3, "xyz")
    try requireCount(white, 3, "white")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cielab_f32(xyz, white, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackReflection(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> ComplexF32 {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_reflection_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func stackTransmission(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> ComplexF32 {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_transmission_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func stackReflectance(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_reflectance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackTransmittance(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_transmittance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackAbsorptance(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_absorptance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tristimulus(spectrum: [Float], xWeights: [Float], yWeights: [Float], zWeights: [Float]) throws -> [Float] {
    try requireSame([spectrum.count, xWeights.count, yWeights.count, zWeights.count], "spectrum")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tristimulus_f32(spectrum, xWeights, yWeights, zWeights, zWeights.count, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func idealArIndex(ambient: Float, substrate: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ideal_ar_index_f32(ambient, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func quarterWaveArReflectance(ambient: Float, film: Float, substrate: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_ar_reflectance_f32(ambient, film, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func vCoatThicknesses(ambient: Float, outer: Float, inner: Float, substrate: Float, wavelength: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_v_coat_thicknesses_f32(ambient, outer, inner, substrate, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func rhoFromAngles(psi: Float, delta: Float) throws -> ComplexF32 {
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rho_from_angles_f32(psi, delta, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func ellipsometricNsc(psi: Float, delta: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_nsc_f32(psi, delta, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func pseudoDielectricFromAngles(psi: Float, delta: Float, ambient: Float, angle: Float) throws -> ComplexF32 {
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_from_angles_f32(psi, delta, ambient, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func incoherentStackReflectance(polarization: Polarization, ambient: Float, layers: [LayerF32], exit: Float, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_reflectance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func incoherentStackTransmittance(polarization: Polarization, ambient: Float, layers: [LayerF32], exit: Float, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_transmittance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func incoherentStackAbsorptance(polarization: Polarization, ambient: Float, layers: [LayerF32], exit: Float, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_absorptance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackLayerAbsorptance(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float, layer: Int) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_layer_absorptance_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackFluxAt(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float, layer: Int, depth: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_flux_at_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), depth, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackAbsorptionDensity(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float, layer: Int, depth: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_absorption_density_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), depth, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackLayerAbsorptances(polarization: Polarization, ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_layer_absorptances_f32(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackEllipsometricAngles(ambient: Float, layers: [LayerF32], substrate: ComplexF32, wavelength: Float, angle: Float) throws -> Float {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_ellipsometric_angles_f32(ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tirPhaseShifts(incident: Float, transmitted: Float, angle: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_shifts_f32(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tirPhaseDifference(incident: Float, transmitted: Float, angle: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_difference_f32(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func penetrationDepth(incident: Float, transmitted: Float, angle: Float, wavelength: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_penetration_depth_f32(incident, transmitted, angle, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func xyzFromCielab(lab: [Float], white: [Float]) throws -> [Float] {
    try requireCount(lab, 3, "lab")
    try requireCount(white, 3, "white")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_xyz_from_cielab_f32(lab, white, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cielch(lab: [Float]) throws -> [Float] {
    try requireCount(lab, 3, "lab")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cielch_f32(lab, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func deltaE76(lab1: [Float], lab2: [Float]) throws -> Float {
    try requireCount(lab1, 3, "lab1")
    try requireCount(lab2, 3, "lab2")
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_delta_e76_f32(lab1, lab2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func deltaE2000(lab1: [Float], lab2: [Float]) throws -> Float {
    try requireCount(lab1, 3, "lab1")
    try requireCount(lab2, 3, "lab2")
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_delta_e2000_f32(lab1, lab2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func roughReflection(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float) throws -> ComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_reflection_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func debyeWallerReflection(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float) throws -> ComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_debye_waller_reflection_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func roughTransmission(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float) throws -> ComplexF32 {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_transmission_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func roughInterfaceReflectance(polarization: Polarization, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float) throws -> Float {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_interface_reflectance_f32(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmPhaseThickness(ambient: Float, film: LayerF32, wavelength: Float, angle: Float) throws -> ComplexF32 {
    var c_film = film.c
    var out = rm_thinfilm_complex_f32()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_phase_thickness_f32(ambient, &c_film, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return ComplexF32(out)
}
public func filmExtremumWavelength(ambient: Float, filmIndex: Float, thickness: Float, angle: Float, order: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_extremum_wavelength_f32(ambient, filmIndex, thickness, angle, order, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmThicknessFromFringes(ambient: Float, filmIndex: Float, angle: Float, wavelength1: Float, wavelength2: Float) throws -> Float {
    var out = Float(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_thickness_from_fringes_f32(ambient, filmIndex, angle, wavelength1, wavelength2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
