// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
@testable import RiceMathThinfilm

struct Pair {
    let value: Double
    let std: Double
}

struct Replayed {
    let plain: [Double]
    let measured: [Pair]
    let used: Bool
}

typealias ReplayCall = @Sendable (Polarization, [Double], [Double]) throws -> Replayed


struct Cursor {
    let values: [Double]
    let spread: [Double]
    var at = 0
    init(_ values: [Double], _ spread: [Double]) {
        self.values = values
        self.spread = spread
    }
    mutating func real() -> Double {
        defer { at += 1 }
        return Double(values[at])
    }
    mutating func measured() -> Measured {
        defer { at += 1 }
        return Measured(value: Double(values[at]), stdDev: Double(spread[at]))
    }
    mutating func complex() -> Complex {
        Complex(re: real(), im: real())
    }
    mutating func layer() -> Layer {
        Layer(index: complex(), thickness: real())
    }
    mutating func mcomplex() -> MeasuredComplex {
        MeasuredComplex(re: measured(), im: measured())
    }
    mutating func mlayer() -> MeasuredLayer {
        MeasuredLayer(index: mcomplex(), thickness: measured())
    }
}

func plainList(_ x: Double) -> [Double] { [Double(x)] }
func plainList(_ x: Complex) -> [Double] { [Double(x.re), Double(x.im)] }
func plainList(_ x: [Double]) -> [Double] { x.map { Double($0) } }
func pair(_ x: UncertainResult) -> [Pair] {
    [Pair(value: Double(x.value), std: Double(x.stdDev))]
}
func pair(_ x: UncertainComplex) -> [Pair] { pair(x.re) + pair(x.im) }
func pair(_ x: [UncertainResult]) -> [Pair] { x.flatMap { pair($0) } }


struct CursorF32 {
    let values: [Double]
    let spread: [Double]
    var at = 0
    init(_ values: [Double], _ spread: [Double]) {
        self.values = values
        self.spread = spread
    }
    mutating func real() -> Float {
        defer { at += 1 }
        return Float(values[at])
    }
    mutating func measured() -> MeasuredF32 {
        defer { at += 1 }
        return MeasuredF32(value: Float(values[at]), stdDev: Float(spread[at]))
    }
    mutating func complex() -> ComplexF32 {
        ComplexF32(re: real(), im: real())
    }
    mutating func layer() -> LayerF32 {
        LayerF32(index: complex(), thickness: real())
    }
    mutating func mcomplex() -> MeasuredComplexF32 {
        MeasuredComplexF32(re: measured(), im: measured())
    }
    mutating func mlayer() -> MeasuredLayerF32 {
        MeasuredLayerF32(index: mcomplex(), thickness: measured())
    }
}

func plainList(_ x: Float) -> [Double] { [Double(x)] }
func plainList(_ x: ComplexF32) -> [Double] { [Double(x.re), Double(x.im)] }
func plainList(_ x: [Float]) -> [Double] { x.map { Double($0) } }
func pair(_ x: UncertainResultF32) -> [Pair] {
    [Pair(value: Double(x.value), std: Double(x.stdDev))]
}
func pair(_ x: UncertainComplexF32) -> [Pair] { pair(x.re) + pair(x.im) }
func pair(_ x: [UncertainResultF32]) -> [Pair] { x.flatMap { pair($0) } }


func replayTable() -> [String: ReplayCall] {
    var table: [String: ReplayCall] = [:]
    table["normal_index"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try normalIndex(index: p.complex(), tangentialIndex: p.real()))
        let b = pair(try normalIndex(index: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["fresnel_reflection"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try fresnelReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try fresnelReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["fresnel_transmission"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try fresnelTransmission(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try fresnelTransmission(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["interface_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try interfaceReflectance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try interfaceReflectance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["interface_transmittance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try interfaceTransmittance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try interfaceTransmittance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["brewster_angle"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try brewsterAngle(incident: p.real(), transmitted: p.real()))
        let b = pair(try brewsterAngle(incident: m.measured(), transmitted: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["critical_angle"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try criticalAngle(incident: p.real(), transmitted: p.real()))
        let b = pair(try criticalAngle(incident: m.measured(), transmitted: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["refraction_angle"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try refractionAngle(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try refractionAngle(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_reflection"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmReflection(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmReflection(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_transmission"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmTransmission(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmTransmission(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmReflectance(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmReflectance(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_transmittance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmTransmittance(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmTransmittance(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["internal_transmittance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try internalTransmittance(layer: p.layer(), tangentialIndex: p.real(), wavelength: p.real()))
        let b = pair(try internalTransmittance(layer: m.mlayer(), tangentialIndex: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["cascade_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try cascadeReflectance(frontReflectance: p.real(), frontTransmittance: p.real(), frontReflectanceBack: p.real(), frontTransmittanceBack: p.real(), backReflectance: p.real(), internalValue: p.real()))
        let b = pair(try cascadeReflectance(frontReflectance: m.measured(), frontTransmittance: m.measured(), frontReflectanceBack: m.measured(), frontTransmittanceBack: m.measured(), backReflectance: m.measured(), internalValue: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["cascade_transmittance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try cascadeTransmittance(frontTransmittance: p.real(), frontReflectanceBack: p.real(), backReflectance: p.real(), backTransmittance: p.real(), internalValue: p.real()))
        let b = pair(try cascadeTransmittance(frontTransmittance: m.measured(), frontReflectanceBack: m.measured(), backReflectance: m.measured(), backTransmittance: m.measured(), internalValue: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["slab_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try slabReflectance(polarization: pol, ambient: p.real(), slab: p.layer(), exit: p.real(), wavelength: p.real(), angle: p.real()))
        let b = pair(try slabReflectance(polarization: pol, ambient: m.measured(), slab: m.mlayer(), exit: m.measured(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["slab_transmittance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try slabTransmittance(polarization: pol, ambient: p.real(), slab: p.layer(), exit: p.real(), wavelength: p.real(), angle: p.real()))
        let b = pair(try slabTransmittance(polarization: pol, ambient: m.measured(), slab: m.mlayer(), exit: m.measured(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["pseudo_dielectric"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try pseudoDielectric(rP: p.complex(), rS: p.complex(), ambient: p.real(), angle: p.real()))
        let b = pair(try pseudoDielectric(rP: m.mcomplex(), rS: m.mcomplex(), ambient: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["quarter_wave_thickness"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try quarterWaveThickness(index: p.real(), wavelength: p.real(), tangentialIndex: p.real()))
        let b = pair(try quarterWaveThickness(index: m.measured(), wavelength: m.measured(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["bragg_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try braggReflectance(high: p.real(), low: p.real(), pairs: 4, ambient: p.real(), substrate: p.real()))
        let b = pair(try braggReflectance(high: m.measured(), low: m.measured(), pairs: 4, ambient: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["bragg_bandwidth"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try braggBandwidth(high: p.real(), low: p.real()))
        let b = pair(try braggBandwidth(high: m.measured(), low: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ellipsometric_angles"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try ellipsometricAngles(rP: p.complex(), rS: p.complex()))
        let b = pair(try ellipsometricAngles(rP: m.mcomplex(), rS: m.mcomplex()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ideal_ar_index"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try idealArIndex(ambient: p.real(), substrate: p.real()))
        let b = pair(try idealArIndex(ambient: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["quarter_wave_ar_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try quarterWaveArReflectance(ambient: p.real(), film: p.real(), substrate: p.real()))
        let b = pair(try quarterWaveArReflectance(ambient: m.measured(), film: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["v_coat_thicknesses"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try vCoatThicknesses(ambient: p.real(), outer: p.real(), inner: p.real(), substrate: p.real(), wavelength: p.real()))
        let b = pair(try vCoatThicknesses(ambient: m.measured(), outer: m.measured(), inner: m.measured(), substrate: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rho_from_angles"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try rhoFromAngles(psi: p.real(), delta: p.real()))
        let b = pair(try rhoFromAngles(psi: m.measured(), delta: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ellipsometric_nsc"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try ellipsometricNsc(psi: p.real(), delta: p.real()))
        let b = pair(try ellipsometricNsc(psi: m.measured(), delta: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["pseudo_dielectric_from_angles"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try pseudoDielectricFromAngles(psi: p.real(), delta: p.real(), ambient: p.real(), angle: p.real()))
        let b = pair(try pseudoDielectricFromAngles(psi: m.measured(), delta: m.measured(), ambient: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["tir_phase_shifts"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try tirPhaseShifts(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try tirPhaseShifts(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["tir_phase_difference"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try tirPhaseDifference(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try tirPhaseDifference(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["penetration_depth"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try penetrationDepth(incident: p.real(), transmitted: p.real(), angle: p.real(), wavelength: p.real()))
        let b = pair(try penetrationDepth(incident: m.measured(), transmitted: m.measured(), angle: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_reflection"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try roughReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["debye_waller_reflection"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try debyeWallerReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try debyeWallerReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_transmission"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try roughTransmission(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughTransmission(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_interface_reflectance"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try roughInterfaceReflectance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughInterfaceReflectance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_phase_thickness"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmPhaseThickness(ambient: p.real(), film: p.layer(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmPhaseThickness(ambient: m.measured(), film: m.mlayer(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_extremum_wavelength"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmExtremumWavelength(ambient: p.real(), filmIndex: p.real(), thickness: p.real(), angle: p.real(), order: 4))
        let b = pair(try filmExtremumWavelength(ambient: m.measured(), filmIndex: m.measured(), thickness: m.measured(), angle: m.measured(), order: 4))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_thickness_from_fringes"] = { pol, v, s in
        var p = Cursor(v, s)
        var m = Cursor(v, s)
        let a = plainList(try filmThicknessFromFringes(ambient: p.real(), filmIndex: p.real(), angle: p.real(), wavelength1: p.real(), wavelength2: p.real()))
        let b = pair(try filmThicknessFromFringes(ambient: m.measured(), filmIndex: m.measured(), angle: m.measured(), wavelength1: m.measured(), wavelength2: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    return table
}

func replayTableF32() -> [String: ReplayCall] {
    var table: [String: ReplayCall] = [:]
    table["normal_index"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try normalIndex(index: p.complex(), tangentialIndex: p.real()))
        let b = pair(try normalIndex(index: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["fresnel_reflection"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try fresnelReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try fresnelReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["fresnel_transmission"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try fresnelTransmission(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try fresnelTransmission(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["interface_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try interfaceReflectance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try interfaceReflectance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["interface_transmittance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try interfaceTransmittance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real()))
        let b = pair(try interfaceTransmittance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["brewster_angle"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try brewsterAngle(incident: p.real(), transmitted: p.real()))
        let b = pair(try brewsterAngle(incident: m.measured(), transmitted: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["critical_angle"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try criticalAngle(incident: p.real(), transmitted: p.real()))
        let b = pair(try criticalAngle(incident: m.measured(), transmitted: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["refraction_angle"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try refractionAngle(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try refractionAngle(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_reflection"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmReflection(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmReflection(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_transmission"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmTransmission(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmTransmission(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmReflectance(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmReflectance(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_transmittance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmTransmittance(polarization: pol, ambient: p.real(), film: p.layer(), substrate: p.complex(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmTransmittance(polarization: pol, ambient: m.measured(), film: m.mlayer(), substrate: m.mcomplex(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["internal_transmittance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try internalTransmittance(layer: p.layer(), tangentialIndex: p.real(), wavelength: p.real()))
        let b = pair(try internalTransmittance(layer: m.mlayer(), tangentialIndex: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["cascade_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try cascadeReflectance(frontReflectance: p.real(), frontTransmittance: p.real(), frontReflectanceBack: p.real(), frontTransmittanceBack: p.real(), backReflectance: p.real(), internalValue: p.real()))
        let b = pair(try cascadeReflectance(frontReflectance: m.measured(), frontTransmittance: m.measured(), frontReflectanceBack: m.measured(), frontTransmittanceBack: m.measured(), backReflectance: m.measured(), internalValue: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["cascade_transmittance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try cascadeTransmittance(frontTransmittance: p.real(), frontReflectanceBack: p.real(), backReflectance: p.real(), backTransmittance: p.real(), internalValue: p.real()))
        let b = pair(try cascadeTransmittance(frontTransmittance: m.measured(), frontReflectanceBack: m.measured(), backReflectance: m.measured(), backTransmittance: m.measured(), internalValue: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["slab_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try slabReflectance(polarization: pol, ambient: p.real(), slab: p.layer(), exit: p.real(), wavelength: p.real(), angle: p.real()))
        let b = pair(try slabReflectance(polarization: pol, ambient: m.measured(), slab: m.mlayer(), exit: m.measured(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["slab_transmittance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try slabTransmittance(polarization: pol, ambient: p.real(), slab: p.layer(), exit: p.real(), wavelength: p.real(), angle: p.real()))
        let b = pair(try slabTransmittance(polarization: pol, ambient: m.measured(), slab: m.mlayer(), exit: m.measured(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["pseudo_dielectric"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try pseudoDielectric(rP: p.complex(), rS: p.complex(), ambient: p.real(), angle: p.real()))
        let b = pair(try pseudoDielectric(rP: m.mcomplex(), rS: m.mcomplex(), ambient: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["quarter_wave_thickness"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try quarterWaveThickness(index: p.real(), wavelength: p.real(), tangentialIndex: p.real()))
        let b = pair(try quarterWaveThickness(index: m.measured(), wavelength: m.measured(), tangentialIndex: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["bragg_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try braggReflectance(high: p.real(), low: p.real(), pairs: 4, ambient: p.real(), substrate: p.real()))
        let b = pair(try braggReflectance(high: m.measured(), low: m.measured(), pairs: 4, ambient: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["bragg_bandwidth"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try braggBandwidth(high: p.real(), low: p.real()))
        let b = pair(try braggBandwidth(high: m.measured(), low: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ellipsometric_angles"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try ellipsometricAngles(rP: p.complex(), rS: p.complex()))
        let b = pair(try ellipsometricAngles(rP: m.mcomplex(), rS: m.mcomplex()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ideal_ar_index"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try idealArIndex(ambient: p.real(), substrate: p.real()))
        let b = pair(try idealArIndex(ambient: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["quarter_wave_ar_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try quarterWaveArReflectance(ambient: p.real(), film: p.real(), substrate: p.real()))
        let b = pair(try quarterWaveArReflectance(ambient: m.measured(), film: m.measured(), substrate: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["v_coat_thicknesses"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try vCoatThicknesses(ambient: p.real(), outer: p.real(), inner: p.real(), substrate: p.real(), wavelength: p.real()))
        let b = pair(try vCoatThicknesses(ambient: m.measured(), outer: m.measured(), inner: m.measured(), substrate: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rho_from_angles"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try rhoFromAngles(psi: p.real(), delta: p.real()))
        let b = pair(try rhoFromAngles(psi: m.measured(), delta: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["ellipsometric_nsc"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try ellipsometricNsc(psi: p.real(), delta: p.real()))
        let b = pair(try ellipsometricNsc(psi: m.measured(), delta: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["pseudo_dielectric_from_angles"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try pseudoDielectricFromAngles(psi: p.real(), delta: p.real(), ambient: p.real(), angle: p.real()))
        let b = pair(try pseudoDielectricFromAngles(psi: m.measured(), delta: m.measured(), ambient: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["tir_phase_shifts"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try tirPhaseShifts(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try tirPhaseShifts(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["tir_phase_difference"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try tirPhaseDifference(incident: p.real(), transmitted: p.real(), angle: p.real()))
        let b = pair(try tirPhaseDifference(incident: m.measured(), transmitted: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["penetration_depth"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try penetrationDepth(incident: p.real(), transmitted: p.real(), angle: p.real(), wavelength: p.real()))
        let b = pair(try penetrationDepth(incident: m.measured(), transmitted: m.measured(), angle: m.measured(), wavelength: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_reflection"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try roughReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["debye_waller_reflection"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try debyeWallerReflection(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try debyeWallerReflection(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_transmission"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try roughTransmission(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughTransmission(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["rough_interface_reflectance"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try roughInterfaceReflectance(polarization: pol, incident: p.complex(), transmitted: p.complex(), tangentialIndex: p.real(), wavelength: p.real(), roughness: p.real()))
        let b = pair(try roughInterfaceReflectance(polarization: pol, incident: m.mcomplex(), transmitted: m.mcomplex(), tangentialIndex: m.measured(), wavelength: m.measured(), roughness: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_phase_thickness"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmPhaseThickness(ambient: p.real(), film: p.layer(), wavelength: p.real(), angle: p.real()))
        let b = pair(try filmPhaseThickness(ambient: m.measured(), film: m.mlayer(), wavelength: m.measured(), angle: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_extremum_wavelength"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmExtremumWavelength(ambient: p.real(), filmIndex: p.real(), thickness: p.real(), angle: p.real(), order: 4))
        let b = pair(try filmExtremumWavelength(ambient: m.measured(), filmIndex: m.measured(), thickness: m.measured(), angle: m.measured(), order: 4))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    table["film_thickness_from_fringes"] = { pol, v, s in
        var p = CursorF32(v, s)
        var m = CursorF32(v, s)
        let a = plainList(try filmThicknessFromFringes(ambient: p.real(), filmIndex: p.real(), angle: p.real(), wavelength1: p.real(), wavelength2: p.real()))
        let b = pair(try filmThicknessFromFringes(ambient: m.measured(), filmIndex: m.measured(), angle: m.measured(), wavelength1: m.measured(), wavelength2: m.measured()))
        return Replayed(plain: a, measured: b, used: p.at == v.count && m.at == v.count)
    }
    return table
}
