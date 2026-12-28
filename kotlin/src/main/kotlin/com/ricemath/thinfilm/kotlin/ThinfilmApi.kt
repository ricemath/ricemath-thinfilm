// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Change the Java classes or the generator, then run the generator again.
@file:JvmName("ThinfilmApi")

package com.ricemath.thinfilm.kotlin

import com.ricemath.thinfilm.Thinfilm as J

/** A complex value with the parts `re` and `im`. */
typealias Complex = com.ricemath.thinfilm.Thinfilm.Complex

/** A single-precision complex value. */
typealias ComplexF32 = com.ricemath.thinfilm.Thinfilm.ComplexF32

/** One layer: `index` and `thickness`. */
typealias Layer = com.ricemath.thinfilm.Thinfilm.Layer

/** One single-precision layer. */
typealias LayerF32 = com.ricemath.thinfilm.Thinfilm.LayerF32

/** A value with a standard deviation. */
typealias Measured = com.ricemath.thinfilm.Measured

/** A measured complex value. */
typealias MeasuredComplex = com.ricemath.thinfilm.MeasuredComplex

/** A layer with measured parts. */
typealias MeasuredLayer = com.ricemath.thinfilm.MeasuredLayer

/** A result with a deviation. */
typealias UncertainResult = com.ricemath.thinfilm.UncertainResult

/** The error of a call. */
typealias ThinfilmException = com.ricemath.thinfilm.ThinfilmException

/** Polarization perpendicular to the incidence plane. */
const val S: Int = 0

/** Polarization parallel to the incidence plane. */
const val P: Int = 1

/** The result of [chromaticity] with the fields x, y. */
data class ChromaticityResult(val x: Double, val y: Double) {
    /** The fields as an array, in the order of the Java result. */
    fun toDoubleArray(): DoubleArray = doubleArrayOf(x, y)
}

/** The result of [cielab] with the fields l, a, b. */
data class CielabResult(val l: Double, val a: Double, val b: Double) {
    /** The fields as an array, in the order of the Java result. */
    fun toDoubleArray(): DoubleArray = doubleArrayOf(l, a, b)
}

/** The result of [ellipsometricAngles] with the fields psi, delta. */
data class EllipsometricAnglesResult(val psi: Double, val delta: Double) {
    /** The fields as an array, in the order of the Java result. */
    fun toDoubleArray(): DoubleArray = doubleArrayOf(psi, delta)
}

/** The result of [tristimulus] with the fields x, y, z. */
data class TristimulusResult(val x: Double, val y: Double, val z: Double) {
    /** The fields as an array, in the order of the Java result. */
    fun toDoubleArray(): DoubleArray = doubleArrayOf(x, y, z)
}

/**
 * Native library version.
 * @return version string
 */
fun version(): String = J.version()

/**
 * Decode a C error code.
 * @param code encoded C error code
 * @return error kind
 */
fun errorKind(code: Int): com.ricemath.thinfilm.ThinfilmException.Kind = J.errorKind(code)

/**
 * Decode the name of a C error code.
 * @param code encoded C error code
 * @return C error kind name
 */
fun errorKindName(code: Int): String = J.errorKindName(code)

/**
 * Normal index. See the user page for units and conventions.
 * @param index index
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun normalIndex(index: Complex, tangentialIndex: Double): Complex = J.normalIndex(index, tangentialIndex)

/**
 * Normal index. See the user page for units and conventions.
 * @param index index
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun normalIndex(index: ComplexF32, tangentialIndex: Float): ComplexF32 = J.normalIndex(index, tangentialIndex)

/**
 * Fresnel reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun fresnelReflection(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Complex = J.fresnelReflection(polarization, incident, transmitted, tangentialIndex)

/**
 * Fresnel reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun fresnelReflection(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float): ComplexF32 = J.fresnelReflection(polarization, incident, transmitted, tangentialIndex)

/**
 * Fresnel transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun fresnelTransmission(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Complex = J.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)

/**
 * Fresnel transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated complex value
 */
fun fresnelTransmission(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float): ComplexF32 = J.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun interfaceReflectance(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Double = J.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun interfaceReflectance(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float): Float = J.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun interfaceTransmittance(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double): Double = J.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun interfaceTransmittance(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float): Float = J.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)

/**
 * Brewster angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @return calculated value
 */
fun brewsterAngle(incident: Double, transmitted: Double): Double = J.brewsterAngle(incident, transmitted)

/**
 * Brewster angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @return calculated value
 */
fun brewsterAngle(incident: Float, transmitted: Float): Float = J.brewsterAngle(incident, transmitted)

/**
 * Critical angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @return calculated value
 */
fun criticalAngle(incident: Double, transmitted: Double): Double = J.criticalAngle(incident, transmitted)

/**
 * Critical angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @return calculated value
 */
fun criticalAngle(incident: Float, transmitted: Float): Float = J.criticalAngle(incident, transmitted)

/**
 * Refraction angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated value
 */
fun refractionAngle(incident: Double, transmitted: Double, angle: Double = 0.0): Double = J.refractionAngle(incident, transmitted, angle)

/**
 * Refraction angle. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated value
 */
fun refractionAngle(incident: Float, transmitted: Float, angle: Float = 0.0f): Float = J.refractionAngle(incident, transmitted, angle)

/**
 * Film reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmReflection(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex = J.filmReflection(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmReflection(polarization: Int = S, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): ComplexF32 = J.filmReflection(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmTransmission(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex = J.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmTransmission(polarization: Int = S, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): ComplexF32 = J.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun filmReflectance(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double = J.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun filmReflectance(polarization: Int = S, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): Float = J.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun filmTransmittance(polarization: Int = S, ambient: Double, film: Layer, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double = J.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun filmTransmittance(polarization: Int = S, ambient: Float, film: LayerF32, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): Float = J.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Internal transmittance. See the user page for units and conventions.
 * @param layer layer
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @return calculated value
 */
fun internalTransmittance(layer: Layer, tangentialIndex: Double, wavelength: Double): Double = J.internalTransmittance(layer, tangentialIndex, wavelength)

/**
 * Internal transmittance. See the user page for units and conventions.
 * @param layer layer
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @return calculated value
 */
fun internalTransmittance(layer: LayerF32, tangentialIndex: Float, wavelength: Float): Float = J.internalTransmittance(layer, tangentialIndex, wavelength)

/**
 * Cascade reflectance. See the user page for units and conventions.
 * @param frontReflectance front reflectance
 * @param frontTransmittance front transmittance
 * @param frontReflectanceBack front reflectance back
 * @param frontTransmittanceBack front transmittance back
 * @param backReflectance back reflectance
 * @param internal internal
 * @return calculated value
 */
fun cascadeReflectance(frontReflectance: Double, frontTransmittance: Double, frontReflectanceBack: Double, frontTransmittanceBack: Double, backReflectance: Double, internal: Double): Double = J.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)

/**
 * Cascade reflectance. See the user page for units and conventions.
 * @param frontReflectance front reflectance
 * @param frontTransmittance front transmittance
 * @param frontReflectanceBack front reflectance back
 * @param frontTransmittanceBack front transmittance back
 * @param backReflectance back reflectance
 * @param internal internal
 * @return calculated value
 */
fun cascadeReflectance(frontReflectance: Float, frontTransmittance: Float, frontReflectanceBack: Float, frontTransmittanceBack: Float, backReflectance: Float, internal: Float): Float = J.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)

/**
 * Cascade transmittance. See the user page for units and conventions.
 * @param frontTransmittance front transmittance
 * @param frontReflectanceBack front reflectance back
 * @param backReflectance back reflectance
 * @param backTransmittance back transmittance
 * @param internal internal
 * @return calculated value
 */
fun cascadeTransmittance(frontTransmittance: Double, frontReflectanceBack: Double, backReflectance: Double, backTransmittance: Double, internal: Double): Double = J.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)

/**
 * Cascade transmittance. See the user page for units and conventions.
 * @param frontTransmittance front transmittance
 * @param frontReflectanceBack front reflectance back
 * @param backReflectance back reflectance
 * @param backTransmittance back transmittance
 * @param internal internal
 * @return calculated value
 */
fun cascadeTransmittance(frontTransmittance: Float, frontReflectanceBack: Float, backReflectance: Float, backTransmittance: Float, internal: Float): Float = J.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)

/**
 * Slab reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param slab slab
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun slabReflectance(polarization: Int = S, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double = 0.0): Double = J.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Slab reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param slab slab
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun slabReflectance(polarization: Int = S, ambient: Float, slab: LayerF32, exit: Float, wavelength: Float, angle: Float = 0.0f): Float = J.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Slab transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param slab slab
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun slabTransmittance(polarization: Int = S, ambient: Double, slab: Layer, exit: Double, wavelength: Double, angle: Double = 0.0): Double = J.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Slab transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param slab slab
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun slabTransmittance(polarization: Int = S, ambient: Float, slab: LayerF32, exit: Float, wavelength: Float, angle: Float = 0.0f): Float = J.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Pseudo dielectric. See the user page for units and conventions.
 * @param rP r p
 * @param rS r s
 * @param ambient ambient
 * @param angle angle
 * @return calculated complex value
 */
fun pseudoDielectric(rP: Complex, rS: Complex, ambient: Double, angle: Double = 0.0): Complex = J.pseudoDielectric(rP, rS, ambient, angle)

/**
 * Pseudo dielectric. See the user page for units and conventions.
 * @param rP r p
 * @param rS r s
 * @param ambient ambient
 * @param angle angle
 * @return calculated complex value
 */
fun pseudoDielectric(rP: ComplexF32, rS: ComplexF32, ambient: Float, angle: Float = 0.0f): ComplexF32 = J.pseudoDielectric(rP, rS, ambient, angle)

/**
 * Quarter wave thickness. See the user page for units and conventions.
 * @param index index
 * @param wavelength wavelength
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun quarterWaveThickness(index: Double, wavelength: Double, tangentialIndex: Double): Double = J.quarterWaveThickness(index, wavelength, tangentialIndex)

/**
 * Quarter wave thickness. See the user page for units and conventions.
 * @param index index
 * @param wavelength wavelength
 * @param tangentialIndex tangential index
 * @return calculated value
 */
fun quarterWaveThickness(index: Float, wavelength: Float, tangentialIndex: Float): Float = J.quarterWaveThickness(index, wavelength, tangentialIndex)

/**
 * Bragg reflectance. See the user page for units and conventions.
 * @param high high
 * @param low low
 * @param pairs pairs
 * @param ambient ambient
 * @param substrate substrate
 * @return calculated value
 */
fun braggReflectance(high: Double, low: Double, pairs: Long, ambient: Double, substrate: Double): Double = J.braggReflectance(high, low, pairs, ambient, substrate)

/**
 * Bragg reflectance. See the user page for units and conventions.
 * @param high high
 * @param low low
 * @param pairs pairs
 * @param ambient ambient
 * @param substrate substrate
 * @return calculated value
 */
fun braggReflectance(high: Float, low: Float, pairs: Long, ambient: Float, substrate: Float): Float = J.braggReflectance(high, low, pairs, ambient, substrate)

/**
 * Bragg bandwidth. See the user page for units and conventions.
 * @param high high
 * @param low low
 * @return calculated value
 */
fun braggBandwidth(high: Double, low: Double): Double = J.braggBandwidth(high, low)

/**
 * Bragg bandwidth. See the user page for units and conventions.
 * @param high high
 * @param low low
 * @return calculated value
 */
fun braggBandwidth(high: Float, low: Float): Float = J.braggBandwidth(high, low)

/**
 * Ellipsometric angles. See the user page for units and conventions.
 * @param rP r p
 * @param rS r s
 * @return calculated components in documented order
 */
fun ellipsometricAngles(rP: Complex, rS: Complex): EllipsometricAnglesResult = J.ellipsometricAngles(rP, rS).let { EllipsometricAnglesResult(it[0], it[1]) }

/**
 * Ellipsometric angles. See the user page for units and conventions.
 * @param rP r p
 * @param rS r s
 * @return calculated components in documented order
 */
fun ellipsometricAngles(rP: ComplexF32, rS: ComplexF32): FloatArray = J.ellipsometricAngles(rP, rS)

/**
 * Chromaticity. See the user page for units and conventions.
 * @param xyz xyz (exactly three values)
 * @return calculated components in documented order
 */
fun chromaticity(xyz: DoubleArray): ChromaticityResult = J.chromaticity(xyz).let { ChromaticityResult(it[0], it[1]) }

/**
 * Chromaticity. See the user page for units and conventions.
 * @param xyz xyz (exactly three values)
 * @return calculated components in documented order
 */
fun chromaticity(xyz: FloatArray): FloatArray = J.chromaticity(xyz)

/**
 * Cielab. See the user page for units and conventions.
 * @param xyz xyz (exactly three values)
 * @param white white (exactly three values)
 * @return calculated components in documented order
 */
fun cielab(xyz: DoubleArray, white: DoubleArray): CielabResult = J.cielab(xyz, white).let { CielabResult(it[0], it[1], it[2]) }

/**
 * Cielab. See the user page for units and conventions.
 * @param xyz xyz (exactly three values)
 * @param white white (exactly three values)
 * @return calculated components in documented order
 */
fun cielab(xyz: FloatArray, white: FloatArray): FloatArray = J.cielab(xyz, white)

/**
 * Stack reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun stackReflection(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex = J.stackReflection(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun stackReflection(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): ComplexF32 = J.stackReflection(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun stackTransmission(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Complex = J.stackTransmission(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun stackTransmission(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): ComplexF32 = J.stackTransmission(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackReflectance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double = J.stackReflectance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackReflectance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): Float = J.stackReflectance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackTransmittance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double = J.stackTransmittance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackTransmittance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): Float = J.stackTransmittance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackAbsorptance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): Double = J.stackAbsorptance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun stackAbsorptance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): Float = J.stackAbsorptance(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Tristimulus. See the user page for units and conventions.
 * @param spectrum spectrum
 * @param xWeights x weights
 * @param yWeights y weights
 * @param zWeights z weights
 * @return calculated components in documented order
 */
fun tristimulus(spectrum: DoubleArray, xWeights: DoubleArray, yWeights: DoubleArray, zWeights: DoubleArray): TristimulusResult = J.tristimulus(spectrum, xWeights, yWeights, zWeights).let { TristimulusResult(it[0], it[1], it[2]) }

/**
 * Tristimulus. See the user page for units and conventions.
 * @param spectrum spectrum
 * @param xWeights x weights
 * @param yWeights y weights
 * @param zWeights z weights
 * @return calculated components in documented order
 */
fun tristimulus(spectrum: FloatArray, xWeights: FloatArray, yWeights: FloatArray, zWeights: FloatArray): FloatArray = J.tristimulus(spectrum, xWeights, yWeights, zWeights)

/**
 * Ideal ar index. See the user page for units and conventions.
 * @param ambient ambient
 * @param substrate substrate
 * @return calculated value
 */
fun idealArIndex(ambient: Double, substrate: Double): Double = J.idealArIndex(ambient, substrate)

/**
 * Ideal ar index. See the user page for units and conventions.
 * @param ambient ambient
 * @param substrate substrate
 * @return calculated value
 */
fun idealArIndex(ambient: Float, substrate: Float): Float = J.idealArIndex(ambient, substrate)

/**
 * Quarter wave ar reflectance. See the user page for units and conventions.
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @return calculated value
 */
fun quarterWaveArReflectance(ambient: Double, film: Double, substrate: Double): Double = J.quarterWaveArReflectance(ambient, film, substrate)

/**
 * Quarter wave ar reflectance. See the user page for units and conventions.
 * @param ambient ambient
 * @param film film
 * @param substrate substrate
 * @return calculated value
 */
fun quarterWaveArReflectance(ambient: Float, film: Float, substrate: Float): Float = J.quarterWaveArReflectance(ambient, film, substrate)

/**
 * V coat thicknesses. See the user page for units and conventions.
 * @param ambient ambient
 * @param outer outer
 * @param inner inner
 * @param substrate substrate
 * @param wavelength wavelength
 * @return calculated components in documented order
 */
fun vCoatThicknesses(ambient: Double, outer: Double, inner: Double, substrate: Double, wavelength: Double): DoubleArray = J.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)

/**
 * V coat thicknesses. See the user page for units and conventions.
 * @param ambient ambient
 * @param outer outer
 * @param inner inner
 * @param substrate substrate
 * @param wavelength wavelength
 * @return calculated components in documented order
 */
fun vCoatThicknesses(ambient: Float, outer: Float, inner: Float, substrate: Float, wavelength: Float): FloatArray = J.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)

/**
 * Rho from angles. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @return calculated complex value
 */
fun rhoFromAngles(psi: Double, delta: Double): Complex = J.rhoFromAngles(psi, delta)

/**
 * Rho from angles. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @return calculated complex value
 */
fun rhoFromAngles(psi: Float, delta: Float): ComplexF32 = J.rhoFromAngles(psi, delta)

/**
 * Ellipsometric nsc. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @return calculated components in documented order
 */
fun ellipsometricNsc(psi: Double, delta: Double): DoubleArray = J.ellipsometricNsc(psi, delta)

/**
 * Ellipsometric nsc. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @return calculated components in documented order
 */
fun ellipsometricNsc(psi: Float, delta: Float): FloatArray = J.ellipsometricNsc(psi, delta)

/**
 * Pseudo dielectric from angles. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @param ambient ambient
 * @param angle angle
 * @return calculated complex value
 */
fun pseudoDielectricFromAngles(psi: Double, delta: Double, ambient: Double, angle: Double = 0.0): Complex = J.pseudoDielectricFromAngles(psi, delta, ambient, angle)

/**
 * Pseudo dielectric from angles. See the user page for units and conventions.
 * @param psi psi
 * @param delta delta
 * @param ambient ambient
 * @param angle angle
 * @return calculated complex value
 */
fun pseudoDielectricFromAngles(psi: Float, delta: Float, ambient: Float, angle: Float = 0.0f): ComplexF32 = J.pseudoDielectricFromAngles(psi, delta, ambient, angle)

/**
 * Incoherent stack reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackReflectance(polarization: Int = S, ambient: Double, layers: Array<Layer>, exit: Double, wavelength: Double, angle: Double = 0.0): Double = J.incoherentStackReflectance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Incoherent stack reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackReflectance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, exit: Float, wavelength: Float, angle: Float = 0.0f): Float = J.incoherentStackReflectance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Incoherent stack transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackTransmittance(polarization: Int = S, ambient: Double, layers: Array<Layer>, exit: Double, wavelength: Double, angle: Double = 0.0): Double = J.incoherentStackTransmittance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Incoherent stack transmittance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackTransmittance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, exit: Float, wavelength: Float, angle: Float = 0.0f): Float = J.incoherentStackTransmittance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Incoherent stack absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackAbsorptance(polarization: Int = S, ambient: Double, layers: Array<Layer>, exit: Double, wavelength: Double, angle: Double = 0.0): Double = J.incoherentStackAbsorptance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Incoherent stack absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param exit exit
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated value
 */
fun incoherentStackAbsorptance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, exit: Float, wavelength: Float, angle: Float = 0.0f): Float = J.incoherentStackAbsorptance(polarization, ambient, layers, exit, wavelength, angle)

/**
 * Stack layer absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @return calculated value
 */
fun stackLayerAbsorptance(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0, layer: Long): Double = J.stackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)

/**
 * Stack layer absorptance. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @return calculated value
 */
fun stackLayerAbsorptance(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f, layer: Long): Float = J.stackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, layer)

/**
 * Stack flux at. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @param depth depth
 * @return calculated value
 */
fun stackFluxAt(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0, layer: Long, depth: Double): Double = J.stackFluxAt(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)

/**
 * Stack flux at. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @param depth depth
 * @return calculated value
 */
fun stackFluxAt(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f, layer: Long, depth: Float): Float = J.stackFluxAt(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)

/**
 * Stack absorption density. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @param depth depth
 * @return calculated value
 */
fun stackAbsorptionDensity(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0, layer: Long, depth: Double): Double = J.stackAbsorptionDensity(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)

/**
 * Stack absorption density. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @param layer layer
 * @param depth depth
 * @return calculated value
 */
fun stackAbsorptionDensity(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f, layer: Long, depth: Float): Float = J.stackAbsorptionDensity(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)

/**
 * Stack layer absorptances. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated components in documented order
 */
fun stackLayerAbsorptances(polarization: Int = S, ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): DoubleArray = J.stackLayerAbsorptances(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack layer absorptances. See the user page for units and conventions.
 * @param polarization polarization
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated components in documented order
 */
fun stackLayerAbsorptances(polarization: Int = S, ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): FloatArray = J.stackLayerAbsorptances(polarization, ambient, layers, substrate, wavelength, angle)

/**
 * Stack ellipsometric angles. See the user page for units and conventions.
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated components in documented order
 */
fun stackEllipsometricAngles(ambient: Double, layers: Array<Layer>, substrate: Complex, wavelength: Double, angle: Double = 0.0): DoubleArray = J.stackEllipsometricAngles(ambient, layers, substrate, wavelength, angle)

/**
 * Stack ellipsometric angles. See the user page for units and conventions.
 * @param ambient ambient
 * @param layers layers
 * @param substrate substrate
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated components in documented order
 */
fun stackEllipsometricAngles(ambient: Float, layers: Array<LayerF32>, substrate: ComplexF32, wavelength: Float, angle: Float = 0.0f): FloatArray = J.stackEllipsometricAngles(ambient, layers, substrate, wavelength, angle)

/**
 * Tir phase shifts. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated components in documented order
 */
fun tirPhaseShifts(incident: Double, transmitted: Double, angle: Double): DoubleArray = J.tirPhaseShifts(incident, transmitted, angle)

/**
 * Tir phase shifts. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated components in documented order
 */
fun tirPhaseShifts(incident: Float, transmitted: Float, angle: Float): FloatArray = J.tirPhaseShifts(incident, transmitted, angle)

/**
 * Tir phase difference. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated value
 */
fun tirPhaseDifference(incident: Double, transmitted: Double, angle: Double): Double = J.tirPhaseDifference(incident, transmitted, angle)

/**
 * Tir phase difference. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @return calculated value
 */
fun tirPhaseDifference(incident: Float, transmitted: Float, angle: Float): Float = J.tirPhaseDifference(incident, transmitted, angle)

/**
 * Penetration depth. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @param wavelength wavelength
 * @return calculated value
 */
fun penetrationDepth(incident: Double, transmitted: Double, angle: Double, wavelength: Double): Double = J.penetrationDepth(incident, transmitted, angle, wavelength)

/**
 * Penetration depth. See the user page for units and conventions.
 * @param incident incident
 * @param transmitted transmitted
 * @param angle angle
 * @param wavelength wavelength
 * @return calculated value
 */
fun penetrationDepth(incident: Float, transmitted: Float, angle: Float, wavelength: Float): Float = J.penetrationDepth(incident, transmitted, angle, wavelength)

/**
 * Xyz from cielab. See the user page for units and conventions.
 * @param lab lab (exactly three values)
 * @param white white (exactly three values)
 * @return calculated components in documented order
 */
fun xyzFromCielab(lab: DoubleArray, white: DoubleArray): DoubleArray = J.xyzFromCielab(lab, white)

/**
 * Xyz from cielab. See the user page for units and conventions.
 * @param lab lab (exactly three values)
 * @param white white (exactly three values)
 * @return calculated components in documented order
 */
fun xyzFromCielab(lab: FloatArray, white: FloatArray): FloatArray = J.xyzFromCielab(lab, white)

/**
 * Cielch. See the user page for units and conventions.
 * @param lab lab (exactly three values)
 * @return calculated components in documented order
 */
fun cielch(lab: DoubleArray): DoubleArray = J.cielch(lab)

/**
 * Cielch. See the user page for units and conventions.
 * @param lab lab (exactly three values)
 * @return calculated components in documented order
 */
fun cielch(lab: FloatArray): FloatArray = J.cielch(lab)

/**
 * Delta e76. See the user page for units and conventions.
 * @param lab1 lab1 (exactly three values)
 * @param lab2 lab2 (exactly three values)
 * @return calculated value
 */
fun deltaE76(lab1: DoubleArray, lab2: DoubleArray): Double = J.deltaE76(lab1, lab2)

/**
 * Delta e76. See the user page for units and conventions.
 * @param lab1 lab1 (exactly three values)
 * @param lab2 lab2 (exactly three values)
 * @return calculated value
 */
fun deltaE76(lab1: FloatArray, lab2: FloatArray): Float = J.deltaE76(lab1, lab2)

/**
 * Delta e2000. See the user page for units and conventions.
 * @param lab1 lab1 (exactly three values)
 * @param lab2 lab2 (exactly three values)
 * @return calculated value
 */
fun deltaE2000(lab1: DoubleArray, lab2: DoubleArray): Double = J.deltaE2000(lab1, lab2)

/**
 * Delta e2000. See the user page for units and conventions.
 * @param lab1 lab1 (exactly three values)
 * @param lab2 lab2 (exactly three values)
 * @return calculated value
 */
fun deltaE2000(lab1: FloatArray, lab2: FloatArray): Float = J.deltaE2000(lab1, lab2)

/**
 * Rough reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun roughReflection(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double): Complex = J.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun roughReflection(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float): ComplexF32 = J.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Debye waller reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun debyeWallerReflection(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double): Complex = J.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Debye waller reflection. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun debyeWallerReflection(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float): ComplexF32 = J.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun roughTransmission(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double): Complex = J.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough transmission. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated complex value
 */
fun roughTransmission(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float): ComplexF32 = J.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough interface reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated value
 */
fun roughInterfaceReflectance(polarization: Int = S, incident: Complex, transmitted: Complex, tangentialIndex: Double, wavelength: Double, roughness: Double): Double = J.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough interface reflectance. See the user page for units and conventions.
 * @param polarization polarization
 * @param incident incident
 * @param transmitted transmitted
 * @param tangentialIndex tangential index
 * @param wavelength wavelength
 * @param roughness roughness
 * @return calculated value
 */
fun roughInterfaceReflectance(polarization: Int = S, incident: ComplexF32, transmitted: ComplexF32, tangentialIndex: Float, wavelength: Float, roughness: Float): Float = J.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Film phase thickness. See the user page for units and conventions.
 * @param ambient ambient
 * @param film film
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmPhaseThickness(ambient: Double, film: Layer, wavelength: Double, angle: Double = 0.0): Complex = J.filmPhaseThickness(ambient, film, wavelength, angle)

/**
 * Film phase thickness. See the user page for units and conventions.
 * @param ambient ambient
 * @param film film
 * @param wavelength wavelength
 * @param angle angle
 * @return calculated complex value
 */
fun filmPhaseThickness(ambient: Float, film: LayerF32, wavelength: Float, angle: Float = 0.0f): ComplexF32 = J.filmPhaseThickness(ambient, film, wavelength, angle)

/**
 * Film extremum wavelength. See the user page for units and conventions.
 * @param ambient ambient
 * @param filmIndex film index
 * @param thickness thickness
 * @param angle angle
 * @param order order
 * @return calculated value
 */
fun filmExtremumWavelength(ambient: Double, filmIndex: Double, thickness: Double, angle: Double = 0.0, order: Double): Double = J.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)

/**
 * Film extremum wavelength. See the user page for units and conventions.
 * @param ambient ambient
 * @param filmIndex film index
 * @param thickness thickness
 * @param angle angle
 * @param order order
 * @return calculated value
 */
fun filmExtremumWavelength(ambient: Float, filmIndex: Float, thickness: Float, angle: Float = 0.0f, order: Float): Float = J.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)

/**
 * Film thickness from fringes. See the user page for units and conventions.
 * @param ambient ambient
 * @param filmIndex film index
 * @param angle angle
 * @param wavelength1 wavelength 1
 * @param wavelength2 wavelength 2
 * @return calculated value
 */
fun filmThicknessFromFringes(ambient: Double, filmIndex: Double, angle: Double = 0.0, wavelength1: Double, wavelength2: Double): Double = J.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)

/**
 * Film thickness from fringes. See the user page for units and conventions.
 * @param ambient ambient
 * @param filmIndex film index
 * @param angle angle
 * @param wavelength1 wavelength 1
 * @param wavelength2 wavelength 2
 * @return calculated value
 */
fun filmThicknessFromFringes(ambient: Float, filmIndex: Float, angle: Float = 0.0f, wavelength1: Float, wavelength2: Float): Float = J.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)

/**
 * Brewster angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun brewsterAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.brewsterAnglePropagate(values, stdDevs, correlation)

/**
 * Brewster angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun brewsterAnglePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.brewsterAnglePropagate(values, stdDevs, correlation)

/**
 * Critical angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun criticalAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.criticalAnglePropagate(values, stdDevs, correlation)

/**
 * Critical angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun criticalAnglePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.criticalAnglePropagate(values, stdDevs, correlation)

/**
 * Refraction angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun refractionAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.refractionAnglePropagate(values, stdDevs, correlation)

/**
 * Refraction angle with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun refractionAnglePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.refractionAnglePropagate(values, stdDevs, correlation)

/**
 * Normal index with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun normalIndexPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.normalIndexPropagate(values, stdDevs, correlation)

/**
 * Normal index with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun normalIndexPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.normalIndexPropagate(values, stdDevs, correlation)

/**
 * Fresnel reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun fresnelReflectionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.fresnelReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Fresnel reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun fresnelReflectionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.fresnelReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Fresnel transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun fresnelTransmissionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.fresnelTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Fresnel transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun fresnelTransmissionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.fresnelTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun interfaceReflectancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.interfaceReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun interfaceReflectancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.interfaceReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Interface transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun interfaceTransmittancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.interfaceTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Interface transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun interfaceTransmittancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.interfaceTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Film reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmReflectionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Film reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmReflectionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Film transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmTransmissionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Film transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmTransmissionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Film reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmReflectancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Film reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmReflectancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Film transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmTransmittancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Film transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmTransmittancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Internal transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun internalTransmittancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.internalTransmittancePropagate(values, stdDevs, correlation)

/**
 * Internal transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun internalTransmittancePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.internalTransmittancePropagate(values, stdDevs, correlation)

/**
 * Cascade reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun cascadeReflectancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.cascadeReflectancePropagate(values, stdDevs, correlation)

/**
 * Cascade reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun cascadeReflectancePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.cascadeReflectancePropagate(values, stdDevs, correlation)

/**
 * Cascade transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun cascadeTransmittancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.cascadeTransmittancePropagate(values, stdDevs, correlation)

/**
 * Cascade transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun cascadeTransmittancePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.cascadeTransmittancePropagate(values, stdDevs, correlation)

/**
 * Slab reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun slabReflectancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.slabReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Slab reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun slabReflectancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.slabReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Slab transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun slabTransmittancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.slabTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Slab transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun slabTransmittancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.slabTransmittancePropagate(polarization, values, stdDevs, correlation)

/**
 * Pseudo dielectric with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun pseudoDielectricPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.pseudoDielectricPropagate(values, stdDevs, correlation)

/**
 * Pseudo dielectric with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun pseudoDielectricPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.pseudoDielectricPropagate(values, stdDevs, correlation)

/**
 * Quarter wave thickness with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun quarterWaveThicknessPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.quarterWaveThicknessPropagate(values, stdDevs, correlation)

/**
 * Quarter wave thickness with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun quarterWaveThicknessPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.quarterWaveThicknessPropagate(values, stdDevs, correlation)

/**
 * Bragg reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param pairs exact pairs
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun braggReflectancePropagate(pairs: Long, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.braggReflectancePropagate(pairs, values, stdDevs, correlation)

/**
 * Bragg reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param pairs exact pairs
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun braggReflectancePropagate(pairs: Long, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.braggReflectancePropagate(pairs, values, stdDevs, correlation)

/**
 * Bragg bandwidth with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun braggBandwidthPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.braggBandwidthPropagate(values, stdDevs, correlation)

/**
 * Bragg bandwidth with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun braggBandwidthPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.braggBandwidthPropagate(values, stdDevs, correlation)

/**
 * Ellipsometric angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun ellipsometricAnglesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.ellipsometricAnglesPropagate(values, stdDevs, correlation)

/**
 * Ellipsometric angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun ellipsometricAnglesPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.ellipsometricAnglesPropagate(values, stdDevs, correlation)

/**
 * Rough reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughReflectionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.roughReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Rough reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughReflectionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.roughReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Debye waller reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun debyeWallerReflectionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.debyeWallerReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Debye waller reflection with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun debyeWallerReflectionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.debyeWallerReflectionPropagate(polarization, values, stdDevs, correlation)

/**
 * Rough transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughTransmissionPropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.roughTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Rough transmission with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughTransmissionPropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.roughTransmissionPropagate(polarization, values, stdDevs, correlation)

/**
 * Rough interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughInterfaceReflectancePropagate(polarization: Int = S, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.roughInterfaceReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Rough interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param polarization exact polarization
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun roughInterfaceReflectancePropagate(polarization: Int = S, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.roughInterfaceReflectancePropagate(polarization, values, stdDevs, correlation)

/**
 * Film phase thickness with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmPhaseThicknessPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmPhaseThicknessPropagate(values, stdDevs, correlation)

/**
 * Film phase thickness with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmPhaseThicknessPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmPhaseThicknessPropagate(values, stdDevs, correlation)

/**
 * Film extremum wavelength with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param order exact order
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmExtremumWavelengthPropagate(order: Double, values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmExtremumWavelengthPropagate(order, values, stdDevs, correlation)

/**
 * Film extremum wavelength with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param order exact order
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmExtremumWavelengthPropagate(order: Float, values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmExtremumWavelengthPropagate(order, values, stdDevs, correlation)

/**
 * Film thickness from fringes with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmThicknessFromFringesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.filmThicknessFromFringesPropagate(values, stdDevs, correlation)

/**
 * Film thickness from fringes with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun filmThicknessFromFringesPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.filmThicknessFromFringesPropagate(values, stdDevs, correlation)

/**
 * Ideal ar index with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun idealArIndexPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.idealArIndexPropagate(values, stdDevs, correlation)

/**
 * Ideal ar index with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun idealArIndexPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.idealArIndexPropagate(values, stdDevs, correlation)

/**
 * Quarter wave ar reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun quarterWaveArReflectancePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.quarterWaveArReflectancePropagate(values, stdDevs, correlation)

/**
 * Quarter wave ar reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun quarterWaveArReflectancePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.quarterWaveArReflectancePropagate(values, stdDevs, correlation)

/**
 * V coat thicknesses with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun vCoatThicknessesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.vCoatThicknessesPropagate(values, stdDevs, correlation)

/**
 * V coat thicknesses with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun vCoatThicknessesPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.vCoatThicknessesPropagate(values, stdDevs, correlation)

/**
 * Rho from angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun rhoFromAnglesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.rhoFromAnglesPropagate(values, stdDevs, correlation)

/**
 * Rho from angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun rhoFromAnglesPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.rhoFromAnglesPropagate(values, stdDevs, correlation)

/**
 * Ellipsometric nsc with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun ellipsometricNscPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.ellipsometricNscPropagate(values, stdDevs, correlation)

/**
 * Ellipsometric nsc with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun ellipsometricNscPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.ellipsometricNscPropagate(values, stdDevs, correlation)

/**
 * Pseudo dielectric from angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun pseudoDielectricFromAnglesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.pseudoDielectricFromAnglesPropagate(values, stdDevs, correlation)

/**
 * Pseudo dielectric from angles with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun pseudoDielectricFromAnglesPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.pseudoDielectricFromAnglesPropagate(values, stdDevs, correlation)

/**
 * Tir phase shifts with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun tirPhaseShiftsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.tirPhaseShiftsPropagate(values, stdDevs, correlation)

/**
 * Tir phase shifts with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun tirPhaseShiftsPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.tirPhaseShiftsPropagate(values, stdDevs, correlation)

/**
 * Tir phase difference with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun tirPhaseDifferencePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.tirPhaseDifferencePropagate(values, stdDevs, correlation)

/**
 * Tir phase difference with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun tirPhaseDifferencePropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.tirPhaseDifferencePropagate(values, stdDevs, correlation)

/**
 * Penetration depth with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun penetrationDepthPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: DoubleArray? = null): Array<UncertainResult> = J.penetrationDepthPropagate(values, stdDevs, correlation)

/**
 * Penetration depth with propagated uncertainty. Calls the C function with _propagate at the end.
 * @param values input values in the order of the C function
 * @param stdDevs input standard deviations, same length as values
 * @param correlation row-major correlation matrix, or null for the identity
 * @return one result per output field
 */
fun penetrationDepthPropagate(values: FloatArray, stdDevs: FloatArray, correlation: FloatArray? = null): Array<UncertainResult> = J.penetrationDepthPropagate(values, stdDevs, correlation)

/**
 * Brewster angle with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun brewsterAngle(incident: Measured, transmitted: Measured): UncertainResult = J.brewsterAngle(incident, transmitted)

/**
 * Critical angle with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun criticalAngle(incident: Measured, transmitted: Measured): UncertainResult = J.criticalAngle(incident, transmitted)

/**
 * Refraction angle with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun refractionAngle(incident: Measured, transmitted: Measured, angle: Measured = Measured(0.0, 0.0)): UncertainResult = J.refractionAngle(incident, transmitted, angle)

/**
 * Normal index with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param index index with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun normalIndex(index: MeasuredComplex, tangentialIndex: Measured): Array<UncertainResult> = J.normalIndex(index, tangentialIndex)

/**
 * Fresnel reflection with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun fresnelReflection(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured): Array<UncertainResult> = J.fresnelReflection(polarization, incident, transmitted, tangentialIndex)

/**
 * Fresnel transmission with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun fresnelTransmission(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured): Array<UncertainResult> = J.fresnelTransmission(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun interfaceReflectance(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured): UncertainResult = J.interfaceReflectance(polarization, incident, transmitted, tangentialIndex)

/**
 * Interface transmittance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun interfaceTransmittance(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured): UncertainResult = J.interfaceTransmittance(polarization, incident, transmitted, tangentialIndex)

/**
 * Film reflection with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param substrate substrate with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmReflection(polarization: Int = S, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): Array<UncertainResult> = J.filmReflection(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmission with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param substrate substrate with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmTransmission(polarization: Int = S, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): Array<UncertainResult> = J.filmTransmission(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param substrate substrate with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmReflectance(polarization: Int = S, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): UncertainResult = J.filmReflectance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Film transmittance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param substrate substrate with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmTransmittance(polarization: Int = S, ambient: Measured, film: MeasuredLayer, substrate: MeasuredComplex, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): UncertainResult = J.filmTransmittance(polarization, ambient, film, substrate, wavelength, angle)

/**
 * Internal transmittance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param layer layer with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun internalTransmittance(layer: MeasuredLayer, tangentialIndex: Measured, wavelength: Measured): UncertainResult = J.internalTransmittance(layer, tangentialIndex, wavelength)

/**
 * Cascade reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param frontReflectance front reflectance with its standard deviation
 * @param frontTransmittance front transmittance with its standard deviation
 * @param frontReflectanceBack front reflectance back with its standard deviation
 * @param frontTransmittanceBack front transmittance back with its standard deviation
 * @param backReflectance back reflectance with its standard deviation
 * @param internal internal with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun cascadeReflectance(frontReflectance: Measured, frontTransmittance: Measured, frontReflectanceBack: Measured, frontTransmittanceBack: Measured, backReflectance: Measured, internal: Measured): UncertainResult = J.cascadeReflectance(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)

/**
 * Cascade transmittance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param frontTransmittance front transmittance with its standard deviation
 * @param frontReflectanceBack front reflectance back with its standard deviation
 * @param backReflectance back reflectance with its standard deviation
 * @param backTransmittance back transmittance with its standard deviation
 * @param internal internal with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun cascadeTransmittance(frontTransmittance: Measured, frontReflectanceBack: Measured, backReflectance: Measured, backTransmittance: Measured, internal: Measured): UncertainResult = J.cascadeTransmittance(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)

/**
 * Slab reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param slab slab with its standard deviation
 * @param exit exit with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun slabReflectance(polarization: Int = S, ambient: Measured, slab: MeasuredLayer, exit: Measured, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): UncertainResult = J.slabReflectance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Slab transmittance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param ambient ambient with its standard deviation
 * @param slab slab with its standard deviation
 * @param exit exit with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun slabTransmittance(polarization: Int = S, ambient: Measured, slab: MeasuredLayer, exit: Measured, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): UncertainResult = J.slabTransmittance(polarization, ambient, slab, exit, wavelength, angle)

/**
 * Pseudo dielectric with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param rP r p with its standard deviation
 * @param rS r s with its standard deviation
 * @param ambient ambient with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun pseudoDielectric(rP: MeasuredComplex, rS: MeasuredComplex, ambient: Measured, angle: Measured = Measured(0.0, 0.0)): Array<UncertainResult> = J.pseudoDielectric(rP, rS, ambient, angle)

/**
 * Quarter wave thickness with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param index index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun quarterWaveThickness(index: Measured, wavelength: Measured, tangentialIndex: Measured): UncertainResult = J.quarterWaveThickness(index, wavelength, tangentialIndex)

/**
 * Bragg reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param high high with its standard deviation
 * @param low low with its standard deviation
 * @param pairs pairs (exact)
 * @param ambient ambient with its standard deviation
 * @param substrate substrate with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun braggReflectance(high: Measured, low: Measured, pairs: Long, ambient: Measured, substrate: Measured): UncertainResult = J.braggReflectance(high, low, pairs, ambient, substrate)

/**
 * Bragg bandwidth with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param high high with its standard deviation
 * @param low low with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun braggBandwidth(high: Measured, low: Measured): UncertainResult = J.braggBandwidth(high, low)

/**
 * Ellipsometric angles with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param rP r p with its standard deviation
 * @param rS r s with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun ellipsometricAngles(rP: MeasuredComplex, rS: MeasuredComplex): Array<UncertainResult> = J.ellipsometricAngles(rP, rS)

/**
 * Rough reflection with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param roughness roughness with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun roughReflection(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured): Array<UncertainResult> = J.roughReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Debye waller reflection with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param roughness roughness with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun debyeWallerReflection(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured): Array<UncertainResult> = J.debyeWallerReflection(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough transmission with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param roughness roughness with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun roughTransmission(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured): Array<UncertainResult> = J.roughTransmission(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Rough interface reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param polarization polarization (exact)
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param tangentialIndex tangential index with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param roughness roughness with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun roughInterfaceReflectance(polarization: Int = S, incident: MeasuredComplex, transmitted: MeasuredComplex, tangentialIndex: Measured, wavelength: Measured, roughness: Measured): UncertainResult = J.roughInterfaceReflectance(polarization, incident, transmitted, tangentialIndex, wavelength, roughness)

/**
 * Film phase thickness with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmPhaseThickness(ambient: Measured, film: MeasuredLayer, wavelength: Measured, angle: Measured = Measured(0.0, 0.0)): Array<UncertainResult> = J.filmPhaseThickness(ambient, film, wavelength, angle)

/**
 * Film extremum wavelength with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param filmIndex film index with its standard deviation
 * @param thickness thickness with its standard deviation
 * @param angle angle with its standard deviation
 * @param order order (exact)
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmExtremumWavelength(ambient: Measured, filmIndex: Measured, thickness: Measured, angle: Measured = Measured(0.0, 0.0), order: Double): UncertainResult = J.filmExtremumWavelength(ambient, filmIndex, thickness, angle, order)

/**
 * Film thickness from fringes with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param filmIndex film index with its standard deviation
 * @param angle angle with its standard deviation
 * @param wavelength1 wavelength 1 with its standard deviation
 * @param wavelength2 wavelength 2 with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun filmThicknessFromFringes(ambient: Measured, filmIndex: Measured, angle: Measured = Measured(0.0, 0.0), wavelength1: Measured, wavelength2: Measured): UncertainResult = J.filmThicknessFromFringes(ambient, filmIndex, angle, wavelength1, wavelength2)

/**
 * Ideal ar index with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param substrate substrate with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun idealArIndex(ambient: Measured, substrate: Measured): UncertainResult = J.idealArIndex(ambient, substrate)

/**
 * Quarter wave ar reflectance with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param film film with its standard deviation
 * @param substrate substrate with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun quarterWaveArReflectance(ambient: Measured, film: Measured, substrate: Measured): UncertainResult = J.quarterWaveArReflectance(ambient, film, substrate)

/**
 * V coat thicknesses with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param ambient ambient with its standard deviation
 * @param outer outer with its standard deviation
 * @param inner inner with its standard deviation
 * @param substrate substrate with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun vCoatThicknesses(ambient: Measured, outer: Measured, inner: Measured, substrate: Measured, wavelength: Measured): Array<UncertainResult> = J.vCoatThicknesses(ambient, outer, inner, substrate, wavelength)

/**
 * Rho from angles with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param psi psi with its standard deviation
 * @param delta delta with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun rhoFromAngles(psi: Measured, delta: Measured): Array<UncertainResult> = J.rhoFromAngles(psi, delta)

/**
 * Ellipsometric nsc with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param psi psi with its standard deviation
 * @param delta delta with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun ellipsometricNsc(psi: Measured, delta: Measured): Array<UncertainResult> = J.ellipsometricNsc(psi, delta)

/**
 * Pseudo dielectric from angles with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param psi psi with its standard deviation
 * @param delta delta with its standard deviation
 * @param ambient ambient with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun pseudoDielectricFromAngles(psi: Measured, delta: Measured, ambient: Measured, angle: Measured = Measured(0.0, 0.0)): Array<UncertainResult> = J.pseudoDielectricFromAngles(psi, delta, ambient, angle)

/**
 * Tir phase shifts with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param angle angle with its standard deviation
 * @return one result per output field
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun tirPhaseShifts(incident: Measured, transmitted: Measured, angle: Measured): Array<UncertainResult> = J.tirPhaseShifts(incident, transmitted, angle)

/**
 * Tir phase difference with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param angle angle with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun tirPhaseDifference(incident: Measured, transmitted: Measured, angle: Measured): UncertainResult = J.tirPhaseDifference(incident, transmitted, angle)

/**
 * Penetration depth with measured inputs. Values have the bits of the plain call. A warning names an
 * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
 * WARNING is written for it.
 * @param incident incident with its standard deviation
 * @param transmitted transmitted with its standard deviation
 * @param angle angle with its standard deviation
 * @param wavelength wavelength with its standard deviation
 * @return the result with its gradient
 * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
 */
fun penetrationDepth(incident: Measured, transmitted: Measured, angle: Measured, wavelength: Measured): UncertainResult = J.penetrationDepth(incident, transmitted, angle, wavelength)
