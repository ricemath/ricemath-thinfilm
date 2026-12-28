// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathThinfilm

public func normalIndex(index: Complex, tangentialIndex: Double) throws -> Complex {
    var c_index = index.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_normal_index(&c_index, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func fresnelReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double) throws -> Complex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_reflection(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func fresnelTransmission(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double) throws -> Complex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_fresnel_transmission(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func interfaceReflectance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double) throws -> Double {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_reflectance(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func interfaceTransmittance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double) throws -> Double {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_interface_transmittance(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func brewsterAngle(incident: Double, transmitted: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_brewster_angle(incident, transmitted, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func criticalAngle(incident: Double, transmitted: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_critical_angle(incident, transmitted, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func refractionAngle(incident: Double, transmitted: Double, angle: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_refraction_angle(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmReflection(polarization: Polarization, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double) throws -> Complex {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflection(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func filmTransmission(polarization: Polarization, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double) throws -> Complex {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmission(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func filmReflectance(polarization: Polarization, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_reflectance(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmTransmittance(polarization: Polarization, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    var c_film = film.c
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_transmittance(polarization.rawValue, ambient, &c_film, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func internalTransmittance(layer: Layer, tangentialIndex: Double, wavelength: Double) throws -> Double {
    var c_layer = layer.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_internal_transmittance(&c_layer, tangentialIndex, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cascadeReflectance(frontReflectance: Double, frontTransmittance: Double, frontReflectanceBack: Double, frontTransmittanceBack: Double, backReflectance: Double, internalValue: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_reflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internalValue, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cascadeTransmittance(frontTransmittance: Double, frontReflectanceBack: Double, backReflectance: Double, backTransmittance: Double, internalValue: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cascade_transmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internalValue, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func slabReflectance(polarization: Polarization, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double) throws -> Double {
    var c_slab = slab.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_reflectance(polarization.rawValue, ambient, &c_slab, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func slabTransmittance(polarization: Polarization, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double) throws -> Double {
    var c_slab = slab.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_slab_transmittance(polarization.rawValue, ambient, &c_slab, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func pseudoDielectric(rP: Complex, rS: Complex, ambient: Double, angle: Double) throws -> Complex {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric(&c_r_p, &c_r_s, ambient, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func quarterWaveThickness(index: Double, wavelength: Double, tangentialIndex: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_thickness(index, wavelength, tangentialIndex, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func braggReflectance(high: Double, low: Double, pairs: UInt32, ambient: Double, substrate: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_reflectance(high, low, pairs, ambient, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func braggBandwidth(high: Double, low: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_bragg_bandwidth(high, low, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func ellipsometricAngles(rP: Complex, rS: Complex) throws -> [Double] {
    var c_r_p = rP.c
    var c_r_s = rS.c
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_angles(&c_r_p, &c_r_s, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func chromaticity(xyz: [Double]) throws -> [Double] {
    try requireCount(xyz, 3, "xyz")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_chromaticity(xyz, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cielab(xyz: [Double], white: [Double]) throws -> [Double] {
    try requireCount(xyz, 3, "xyz")
    try requireCount(white, 3, "white")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cielab(xyz, white, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackReflection(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Complex {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_reflection(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func stackTransmission(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Complex {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_transmission(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func stackReflectance(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_reflectance(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackTransmittance(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_transmittance(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackAbsorptance(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_absorptance(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tristimulus(spectrum: [Double], xWeights: [Double], yWeights: [Double], zWeights: [Double]) throws -> [Double] {
    try requireSame([spectrum.count, xWeights.count, yWeights.count, zWeights.count], "spectrum")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tristimulus(spectrum, xWeights, yWeights, zWeights, zWeights.count, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func idealArIndex(ambient: Double, substrate: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ideal_ar_index(ambient, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func quarterWaveArReflectance(ambient: Double, film: Double, substrate: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_quarter_wave_ar_reflectance(ambient, film, substrate, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func vCoatThicknesses(ambient: Double, outer: Double, inner: Double, substrate: Double, wavelength: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_v_coat_thicknesses(ambient, outer, inner, substrate, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func rhoFromAngles(psi: Double, delta: Double) throws -> Complex {
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rho_from_angles(psi, delta, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func ellipsometricNsc(psi: Double, delta: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_ellipsometric_nsc(psi, delta, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func pseudoDielectricFromAngles(psi: Double, delta: Double, ambient: Double, angle: Double) throws -> Complex {
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_pseudo_dielectric_from_angles(psi, delta, ambient, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func incoherentStackReflectance(polarization: Polarization, ambient: Double, layers: [Layer], exit: Double, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_reflectance(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func incoherentStackTransmittance(polarization: Polarization, ambient: Double, layers: [Layer], exit: Double, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_transmittance(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func incoherentStackAbsorptance(polarization: Polarization, ambient: Double, layers: [Layer], exit: Double, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_incoherent_stack_absorptance(polarization.rawValue, ambient, c_layers, c_layers.count, exit, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackLayerAbsorptance(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double, layer: Int) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_layer_absorptance(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackFluxAt(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double, layer: Int, depth: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_flux_at(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), depth, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackAbsorptionDensity(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double, layer: Int, depth: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_absorption_density(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, size_t(truncatingIfNeeded: layer), depth, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackLayerAbsorptances(polarization: Polarization, ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_layer_absorptances(polarization.rawValue, ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func stackEllipsometricAngles(ambient: Double, layers: [Layer], substrate: Complex, wavelength: Double, angle: Double) throws -> Double {
    let c_layers = layers.map { $0.c }
    var c_substrate = substrate.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_stack_ellipsometric_angles(ambient, c_layers, c_layers.count, &c_substrate, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tirPhaseShifts(incident: Double, transmitted: Double, angle: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_shifts(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func tirPhaseDifference(incident: Double, transmitted: Double, angle: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_tir_phase_difference(incident, transmitted, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func penetrationDepth(incident: Double, transmitted: Double, angle: Double, wavelength: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_penetration_depth(incident, transmitted, angle, wavelength, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func xyzFromCielab(lab: [Double], white: [Double]) throws -> [Double] {
    try requireCount(lab, 3, "lab")
    try requireCount(white, 3, "white")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_xyz_from_cielab(lab, white, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func cielch(lab: [Double]) throws -> [Double] {
    try requireCount(lab, 3, "lab")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_cielch(lab, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func deltaE76(lab1: [Double], lab2: [Double]) throws -> Double {
    try requireCount(lab1, 3, "lab1")
    try requireCount(lab2, 3, "lab2")
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_delta_e76(lab1, lab2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func deltaE2000(lab1: [Double], lab2: [Double]) throws -> Double {
    try requireCount(lab1, 3, "lab1")
    try requireCount(lab2, 3, "lab2")
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_delta_e2000(lab1, lab2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func roughReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double) throws -> Complex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_reflection(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func debyeWallerReflection(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double) throws -> Complex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_debye_waller_reflection(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func roughTransmission(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double) throws -> Complex {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_transmission(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func roughInterfaceReflectance(polarization: Polarization, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double) throws -> Double {
    var c_incident = incident.c
    var c_transmitted = transmitted.c
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_rough_interface_reflectance(polarization.rawValue, &c_incident, &c_transmitted, tangentialIndex, wavelength, roughness, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmPhaseThickness(ambient: Double, film: Layer, wavelength: Double, angle: Double) throws -> Complex {
    var c_film = film.c
    var out = rm_thinfilm_complex()
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_phase_thickness(ambient, &c_film, wavelength, angle, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return Complex(out)
}
public func filmExtremumWavelength(ambient: Double, filmIndex: Double, thickness: Double, angle: Double, order: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_extremum_wavelength(ambient, filmIndex, thickness, angle, order, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
public func filmThicknessFromFringes(ambient: Double, filmIndex: Double, angle: Double, wavelength1: Double, wavelength2: Double) throws -> Double {
    var out = Double(0)
    var detail = rm_thinfilm_error_detail()
    let code = rm_thinfilm_film_thickness_from_fringes(ambient, filmIndex, angle, wavelength1, wavelength2, &out, &detail)
    if code != 0 { throw ThinfilmError(code: code, detail: detail) }
    return out
}
