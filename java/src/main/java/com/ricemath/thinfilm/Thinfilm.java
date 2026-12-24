package com.ricemath.thinfilm;

/** Thin-film optics over the native C library. Angles are radians; lengths share one unit.
 * Calls copy inputs into a confined arena and retain no caller memory.
 * Methods throw ThinfilmException when the native library rejects input or has no value.
 */
public final class Thinfilm {
    private Thinfilm() {}

    /** Polarization perpendicular to the incidence plane. */
    public static final int S = 0;
    /** Polarization parallel to the incidence plane. */
    public static final int P = 1;

    /** A complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}
    /** A single-precision complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record ComplexF32(float re, float im) {}
    /** One layer, ordered from the ambient side.
     * @param index dimensionless complex refractive index
     * @param thickness thickness in the wavelength unit
     */
    public record Layer(Complex index, double thickness) {}
    /** One single-precision layer.
     * @param index dimensionless complex refractive index
     * @param thickness thickness in the wavelength unit
     */
    public record LayerF32(ComplexF32 index, float thickness) {}

    /** Native library version.
     * @return version string
     */
    public static String version() { return Native.text("version"); }
    /** Decode a C error code.
     * @param code encoded C error code
     * @return error kind
     */
    public static ThinfilmException.Kind errorKind(int code) {
        return ThinfilmException.Kind.fromCode(Native.integer("error_kind", code));
    }
    /** Decode the name of a C error code.
     * @param code encoded C error code
     * @return C error kind name
     */
    public static String errorKindName(int code) { return Native.text("error_kind_name", code); }
    /** Normal index. See the user page for units and conventions.
     * @param index index
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static Complex normalIndex(Complex index, double tangentialIndex) {
        double[] result = Native.call("normal_index", false, "CT", "C", index, tangentialIndex);
        return new Complex(result[0], result[1]);
    }
    /** Normal index. See the user page for units and conventions.
     * @param index index
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static ComplexF32 normalIndex(ComplexF32 index, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("normal_index", true, "CT", "C", index, tangentialIndex));
        return new ComplexF32(result[0], result[1]);
    }
    /** Fresnel reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static Complex fresnelReflection(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        double[] result = Native.call("fresnel_reflection", false, "PCCT", "C", polarization, incident, transmitted, tangentialIndex);
        return new Complex(result[0], result[1]);
    }
    /** Fresnel reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static ComplexF32 fresnelReflection(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("fresnel_reflection", true, "PCCT", "C", polarization, incident, transmitted, tangentialIndex));
        return new ComplexF32(result[0], result[1]);
    }
    /** Fresnel transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static Complex fresnelTransmission(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        double[] result = Native.call("fresnel_transmission", false, "PCCT", "C", polarization, incident, transmitted, tangentialIndex);
        return new Complex(result[0], result[1]);
    }
    /** Fresnel transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated complex value
     */
    public static ComplexF32 fresnelTransmission(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("fresnel_transmission", true, "PCCT", "C", polarization, incident, transmitted, tangentialIndex));
        return new ComplexF32(result[0], result[1]);
    }
    /** Interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static double interfaceReflectance(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        return Native.call("interface_reflectance", false, "PCCT", "T", polarization, incident, transmitted, tangentialIndex)[0];
    }
    /** Interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static float interfaceReflectance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        return Native.toFloat(Native.call("interface_reflectance", true, "PCCT", "T", polarization, incident, transmitted, tangentialIndex))[0];
    }
    /** Interface transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static double interfaceTransmittance(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        return Native.call("interface_transmittance", false, "PCCT", "T", polarization, incident, transmitted, tangentialIndex)[0];
    }
    /** Interface transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static float interfaceTransmittance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        return Native.toFloat(Native.call("interface_transmittance", true, "PCCT", "T", polarization, incident, transmitted, tangentialIndex))[0];
    }
    /** Brewster angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     */
    public static double brewsterAngle(double incident, double transmitted) {
        return Native.call("brewster_angle", false, "TT", "T", incident, transmitted)[0];
    }
    /** Brewster angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     */
    public static float brewsterAngle(float incident, float transmitted) {
        return Native.toFloat(Native.call("brewster_angle", true, "TT", "T", incident, transmitted))[0];
    }
    /** Critical angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     */
    public static double criticalAngle(double incident, double transmitted) {
        return Native.call("critical_angle", false, "TT", "T", incident, transmitted)[0];
    }
    /** Critical angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     */
    public static float criticalAngle(float incident, float transmitted) {
        return Native.toFloat(Native.call("critical_angle", true, "TT", "T", incident, transmitted))[0];
    }
    /** Refraction angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     */
    public static double refractionAngle(double incident, double transmitted, double angle) {
        return Native.call("refraction_angle", false, "TTT", "T", incident, transmitted, angle)[0];
    }
    /** Refraction angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     */
    public static float refractionAngle(float incident, float transmitted, float angle) {
        return Native.toFloat(Native.call("refraction_angle", true, "TTT", "T", incident, transmitted, angle))[0];
    }
    /** Film reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex filmReflection(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("film_reflection", false, "PTLCTT", "C", polarization, ambient, film, substrate, wavelength, angle);
        return new Complex(result[0], result[1]);
    }
    /** Film reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 filmReflection(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("film_reflection", true, "PTLCTT", "C", polarization, ambient, film, substrate, wavelength, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Film transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex filmTransmission(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("film_transmission", false, "PTLCTT", "C", polarization, ambient, film, substrate, wavelength, angle);
        return new Complex(result[0], result[1]);
    }
    /** Film transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 filmTransmission(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("film_transmission", true, "PTLCTT", "C", polarization, ambient, film, substrate, wavelength, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Film reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double filmReflectance(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        return Native.call("film_reflectance", false, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle)[0];
    }
    /** Film reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float filmReflectance(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("film_reflectance", true, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle))[0];
    }
    /** Film transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double filmTransmittance(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        return Native.call("film_transmittance", false, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle)[0];
    }
    /** Film transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float filmTransmittance(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("film_transmittance", true, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle))[0];
    }
    /** Internal transmittance. See the user page for units and conventions.
     * @param layer layer
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @return calculated value
     */
    public static double internalTransmittance(Layer layer, double tangentialIndex, double wavelength) {
        return Native.call("internal_transmittance", false, "LTT", "T", layer, tangentialIndex, wavelength)[0];
    }
    /** Internal transmittance. See the user page for units and conventions.
     * @param layer layer
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @return calculated value
     */
    public static float internalTransmittance(LayerF32 layer, float tangentialIndex, float wavelength) {
        return Native.toFloat(Native.call("internal_transmittance", true, "LTT", "T", layer, tangentialIndex, wavelength))[0];
    }
    /** Cascade reflectance. See the user page for units and conventions.
     * @param frontReflectance front reflectance
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param frontTransmittanceBack front transmittance back
     * @param backReflectance back reflectance
     * @param internal internal
     * @return calculated value
     */
    public static double cascadeReflectance(double frontReflectance, double frontTransmittance, double frontReflectanceBack, double frontTransmittanceBack, double backReflectance, double internal) {
        return Native.call("cascade_reflectance", false, "TTTTTT", "T", frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)[0];
    }
    /** Cascade reflectance. See the user page for units and conventions.
     * @param frontReflectance front reflectance
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param frontTransmittanceBack front transmittance back
     * @param backReflectance back reflectance
     * @param internal internal
     * @return calculated value
     */
    public static float cascadeReflectance(float frontReflectance, float frontTransmittance, float frontReflectanceBack, float frontTransmittanceBack, float backReflectance, float internal) {
        return Native.toFloat(Native.call("cascade_reflectance", true, "TTTTTT", "T", frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal))[0];
    }
    /** Cascade transmittance. See the user page for units and conventions.
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param backReflectance back reflectance
     * @param backTransmittance back transmittance
     * @param internal internal
     * @return calculated value
     */
    public static double cascadeTransmittance(double frontTransmittance, double frontReflectanceBack, double backReflectance, double backTransmittance, double internal) {
        return Native.call("cascade_transmittance", false, "TTTTT", "T", frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)[0];
    }
    /** Cascade transmittance. See the user page for units and conventions.
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param backReflectance back reflectance
     * @param backTransmittance back transmittance
     * @param internal internal
     * @return calculated value
     */
    public static float cascadeTransmittance(float frontTransmittance, float frontReflectanceBack, float backReflectance, float backTransmittance, float internal) {
        return Native.toFloat(Native.call("cascade_transmittance", true, "TTTTT", "T", frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal))[0];
    }
    /** Slab reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double slabReflectance(int polarization, double ambient, Layer slab, double exit, double wavelength, double angle) {
        return Native.call("slab_reflectance", false, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle)[0];
    }
    /** Slab reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float slabReflectance(int polarization, float ambient, LayerF32 slab, float exit, float wavelength, float angle) {
        return Native.toFloat(Native.call("slab_reflectance", true, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle))[0];
    }
    /** Slab transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double slabTransmittance(int polarization, double ambient, Layer slab, double exit, double wavelength, double angle) {
        return Native.call("slab_transmittance", false, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle)[0];
    }
    /** Slab transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float slabTransmittance(int polarization, float ambient, LayerF32 slab, float exit, float wavelength, float angle) {
        return Native.toFloat(Native.call("slab_transmittance", true, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle))[0];
    }
    /** Pseudo dielectric. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex pseudoDielectric(Complex rP, Complex rS, double ambient, double angle) {
        double[] result = Native.call("pseudo_dielectric", false, "CCTT", "C", rP, rS, ambient, angle);
        return new Complex(result[0], result[1]);
    }
    /** Pseudo dielectric. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 pseudoDielectric(ComplexF32 rP, ComplexF32 rS, float ambient, float angle) {
        float[] result = Native.toFloat(Native.call("pseudo_dielectric", true, "CCTT", "C", rP, rS, ambient, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Quarter wave thickness. See the user page for units and conventions.
     * @param index index
     * @param wavelength wavelength
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static double quarterWaveThickness(double index, double wavelength, double tangentialIndex) {
        return Native.call("quarter_wave_thickness", false, "TTT", "T", index, wavelength, tangentialIndex)[0];
    }
    /** Quarter wave thickness. See the user page for units and conventions.
     * @param index index
     * @param wavelength wavelength
     * @param tangentialIndex tangential index
     * @return calculated value
     */
    public static float quarterWaveThickness(float index, float wavelength, float tangentialIndex) {
        return Native.toFloat(Native.call("quarter_wave_thickness", true, "TTT", "T", index, wavelength, tangentialIndex))[0];
    }
    /** Bragg reflectance. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @param pairs pairs
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     */
    public static double braggReflectance(double high, double low, long pairs, double ambient, double substrate) {
        return Native.call("bragg_reflectance", false, "TTUTT", "T", high, low, pairs, ambient, substrate)[0];
    }
    /** Bragg reflectance. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @param pairs pairs
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     */
    public static float braggReflectance(float high, float low, long pairs, float ambient, float substrate) {
        return Native.toFloat(Native.call("bragg_reflectance", true, "TTUTT", "T", high, low, pairs, ambient, substrate))[0];
    }
    /** Bragg bandwidth. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @return calculated value
     */
    public static double braggBandwidth(double high, double low) {
        return Native.call("bragg_bandwidth", false, "TT", "T", high, low)[0];
    }
    /** Bragg bandwidth. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @return calculated value
     */
    public static float braggBandwidth(float high, float low) {
        return Native.toFloat(Native.call("bragg_bandwidth", true, "TT", "T", high, low))[0];
    }
    /** Ellipsometric angles. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @return calculated components in documented order
     */
    public static double[] ellipsometricAngles(Complex rP, Complex rS) {
        return Native.call("ellipsometric_angles", false, "CC", "2", rP, rS);
    }
    /** Ellipsometric angles. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @return calculated components in documented order
     */
    public static float[] ellipsometricAngles(ComplexF32 rP, ComplexF32 rS) {
        return Native.toFloat(Native.call("ellipsometric_angles", true, "CC", "2", rP, rS));
    }
    /** Chromaticity. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @return calculated components in documented order
     */
    public static double[] chromaticity(double[] xyz) {
        return Native.call("chromaticity", false, "V", "2", xyz);
    }
    /** Chromaticity. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @return calculated components in documented order
     */
    public static float[] chromaticity(float[] xyz) {
        return Native.toFloat(Native.call("chromaticity", true, "V", "2", xyz));
    }
    /** Cielab. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     */
    public static double[] cielab(double[] xyz, double[] white) {
        return Native.call("cielab", false, "VV", "3", xyz, white);
    }
    /** Cielab. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     */
    public static float[] cielab(float[] xyz, float[] white) {
        return Native.toFloat(Native.call("cielab", true, "VV", "3", xyz, white));
    }
    /** Stack reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex stackReflection(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_reflection", false, "PTMNCTT", "C", polarization, ambient, layers, substrate, wavelength, angle);
        return new Complex(result[0], result[1]);
    }
    /** Stack reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 stackReflection(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_reflection", true, "PTMNCTT", "C", polarization, ambient, layers, substrate, wavelength, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Stack transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex stackTransmission(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_transmission", false, "PTMNCTT", "C", polarization, ambient, layers, substrate, wavelength, angle);
        return new Complex(result[0], result[1]);
    }
    /** Stack transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 stackTransmission(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_transmission", true, "PTMNCTT", "C", polarization, ambient, layers, substrate, wavelength, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double stackReflectance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        return Native.call("stack_reflectance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle)[0];
    }
    /** Stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float stackReflectance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("stack_reflectance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle))[0];
    }
    /** Stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double stackTransmittance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        return Native.call("stack_transmittance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle)[0];
    }
    /** Stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float stackTransmittance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("stack_transmittance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle))[0];
    }
    /** Stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double stackAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        return Native.call("stack_absorptance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle)[0];
    }
    /** Stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float stackAbsorptance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("stack_absorptance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle))[0];
    }
    /** Tristimulus. See the user page for units and conventions.
     * @param spectrum spectrum
     * @param xWeights x weights
     * @param yWeights y weights
     * @param zWeights z weights
     * @return calculated components in documented order
     */
    public static double[] tristimulus(double[] spectrum, double[] xWeights, double[] yWeights, double[] zWeights) {
        Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);
        return Native.call("tristimulus", false, "AAAAN", "3", spectrum, xWeights, yWeights, zWeights);
    }
    /** Tristimulus. See the user page for units and conventions.
     * @param spectrum spectrum
     * @param xWeights x weights
     * @param yWeights y weights
     * @param zWeights z weights
     * @return calculated components in documented order
     */
    public static float[] tristimulus(float[] spectrum, float[] xWeights, float[] yWeights, float[] zWeights) {
        Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);
        return Native.toFloat(Native.call("tristimulus", true, "AAAAN", "3", spectrum, xWeights, yWeights, zWeights));
    }
    /** Ideal ar index. See the user page for units and conventions.
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     */
    public static double idealArIndex(double ambient, double substrate) {
        return Native.call("ideal_ar_index", false, "TT", "T", ambient, substrate)[0];
    }
    /** Ideal ar index. See the user page for units and conventions.
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     */
    public static float idealArIndex(float ambient, float substrate) {
        return Native.toFloat(Native.call("ideal_ar_index", true, "TT", "T", ambient, substrate))[0];
    }
    /** Quarter wave ar reflectance. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @return calculated value
     */
    public static double quarterWaveArReflectance(double ambient, double film, double substrate) {
        return Native.call("quarter_wave_ar_reflectance", false, "TTT", "T", ambient, film, substrate)[0];
    }
    /** Quarter wave ar reflectance. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @return calculated value
     */
    public static float quarterWaveArReflectance(float ambient, float film, float substrate) {
        return Native.toFloat(Native.call("quarter_wave_ar_reflectance", true, "TTT", "T", ambient, film, substrate))[0];
    }
    /** V coat thicknesses. See the user page for units and conventions.
     * @param ambient ambient
     * @param outer outer
     * @param inner inner
     * @param substrate substrate
     * @param wavelength wavelength
     * @return calculated components in documented order
     */
    public static double[] vCoatThicknesses(double ambient, double outer, double inner, double substrate, double wavelength) {
        return Native.call("v_coat_thicknesses", false, "TTTTT", "2", ambient, outer, inner, substrate, wavelength);
    }
    /** V coat thicknesses. See the user page for units and conventions.
     * @param ambient ambient
     * @param outer outer
     * @param inner inner
     * @param substrate substrate
     * @param wavelength wavelength
     * @return calculated components in documented order
     */
    public static float[] vCoatThicknesses(float ambient, float outer, float inner, float substrate, float wavelength) {
        return Native.toFloat(Native.call("v_coat_thicknesses", true, "TTTTT", "2", ambient, outer, inner, substrate, wavelength));
    }
    /** Rho from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated complex value
     */
    public static Complex rhoFromAngles(double psi, double delta) {
        double[] result = Native.call("rho_from_angles", false, "TT", "C", psi, delta);
        return new Complex(result[0], result[1]);
    }
    /** Rho from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated complex value
     */
    public static ComplexF32 rhoFromAngles(float psi, float delta) {
        float[] result = Native.toFloat(Native.call("rho_from_angles", true, "TT", "C", psi, delta));
        return new ComplexF32(result[0], result[1]);
    }
    /** Ellipsometric nsc. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated components in documented order
     */
    public static double[] ellipsometricNsc(double psi, double delta) {
        return Native.call("ellipsometric_nsc", false, "TT", "3", psi, delta);
    }
    /** Ellipsometric nsc. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated components in documented order
     */
    public static float[] ellipsometricNsc(float psi, float delta) {
        return Native.toFloat(Native.call("ellipsometric_nsc", true, "TT", "3", psi, delta));
    }
    /** Pseudo dielectric from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex pseudoDielectricFromAngles(double psi, double delta, double ambient, double angle) {
        double[] result = Native.call("pseudo_dielectric_from_angles", false, "TTTT", "C", psi, delta, ambient, angle);
        return new Complex(result[0], result[1]);
    }
    /** Pseudo dielectric from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 pseudoDielectricFromAngles(float psi, float delta, float ambient, float angle) {
        float[] result = Native.toFloat(Native.call("pseudo_dielectric_from_angles", true, "TTTT", "C", psi, delta, ambient, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Incoherent stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double incoherentStackReflectance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        return Native.call("incoherent_stack_reflectance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle)[0];
    }
    /** Incoherent stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float incoherentStackReflectance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        return Native.toFloat(Native.call("incoherent_stack_reflectance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle))[0];
    }
    /** Incoherent stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double incoherentStackTransmittance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        return Native.call("incoherent_stack_transmittance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle)[0];
    }
    /** Incoherent stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float incoherentStackTransmittance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        return Native.toFloat(Native.call("incoherent_stack_transmittance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle))[0];
    }
    /** Incoherent stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static double incoherentStackAbsorptance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        return Native.call("incoherent_stack_absorptance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle)[0];
    }
    /** Incoherent stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     */
    public static float incoherentStackAbsorptance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        return Native.toFloat(Native.call("incoherent_stack_absorptance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle))[0];
    }
    /** Stack layer absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @param layer layer
     * @return calculated value
     */
    public static double stackLayerAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer) {
        return Native.call("stack_layer_absorptance", false, "PTMNCTTI", "T", polarization, ambient, layers, substrate, wavelength, angle, layer)[0];
    }
    /** Stack layer absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @param layer layer
     * @return calculated value
     */
    public static float stackLayerAbsorptance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer) {
        return Native.toFloat(Native.call("stack_layer_absorptance", true, "PTMNCTTI", "T", polarization, ambient, layers, substrate, wavelength, angle, layer))[0];
    }
    /** Stack flux at. See the user page for units and conventions.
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
    public static double stackFluxAt(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth) {
        return Native.call("stack_flux_at", false, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth)[0];
    }
    /** Stack flux at. See the user page for units and conventions.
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
    public static float stackFluxAt(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer, float depth) {
        return Native.toFloat(Native.call("stack_flux_at", true, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth))[0];
    }
    /** Stack absorption density. See the user page for units and conventions.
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
    public static double stackAbsorptionDensity(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth) {
        return Native.call("stack_absorption_density", false, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth)[0];
    }
    /** Stack absorption density. See the user page for units and conventions.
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
    public static float stackAbsorptionDensity(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer, float depth) {
        return Native.toFloat(Native.call("stack_absorption_density", true, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth))[0];
    }
    /** Stack layer absorptances. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     */
    public static double[] stackLayerAbsorptances(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        return Native.call("stack_layer_absorptances", false, "PTMNCTT", "A", polarization, ambient, layers, substrate, wavelength, angle);
    }
    /** Stack layer absorptances. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     */
    public static float[] stackLayerAbsorptances(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("stack_layer_absorptances", true, "PTMNCTT", "A", polarization, ambient, layers, substrate, wavelength, angle));
    }
    /** Stack ellipsometric angles. See the user page for units and conventions.
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     */
    public static double[] stackEllipsometricAngles(double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        return Native.call("stack_ellipsometric_angles", false, "TMNCTT", "2", ambient, layers, substrate, wavelength, angle);
    }
    /** Stack ellipsometric angles. See the user page for units and conventions.
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     */
    public static float[] stackEllipsometricAngles(float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        return Native.toFloat(Native.call("stack_ellipsometric_angles", true, "TMNCTT", "2", ambient, layers, substrate, wavelength, angle));
    }
    /** Tir phase shifts. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated components in documented order
     */
    public static double[] tirPhaseShifts(double incident, double transmitted, double angle) {
        return Native.call("tir_phase_shifts", false, "TTT", "2", incident, transmitted, angle);
    }
    /** Tir phase shifts. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated components in documented order
     */
    public static float[] tirPhaseShifts(float incident, float transmitted, float angle) {
        return Native.toFloat(Native.call("tir_phase_shifts", true, "TTT", "2", incident, transmitted, angle));
    }
    /** Tir phase difference. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     */
    public static double tirPhaseDifference(double incident, double transmitted, double angle) {
        return Native.call("tir_phase_difference", false, "TTT", "T", incident, transmitted, angle)[0];
    }
    /** Tir phase difference. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     */
    public static float tirPhaseDifference(float incident, float transmitted, float angle) {
        return Native.toFloat(Native.call("tir_phase_difference", true, "TTT", "T", incident, transmitted, angle))[0];
    }
    /** Penetration depth. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @param wavelength wavelength
     * @return calculated value
     */
    public static double penetrationDepth(double incident, double transmitted, double angle, double wavelength) {
        return Native.call("penetration_depth", false, "TTTT", "T", incident, transmitted, angle, wavelength)[0];
    }
    /** Penetration depth. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @param wavelength wavelength
     * @return calculated value
     */
    public static float penetrationDepth(float incident, float transmitted, float angle, float wavelength) {
        return Native.toFloat(Native.call("penetration_depth", true, "TTTT", "T", incident, transmitted, angle, wavelength))[0];
    }
    /** Xyz from cielab. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     */
    public static double[] xyzFromCielab(double[] lab, double[] white) {
        return Native.call("xyz_from_cielab", false, "VV", "3", lab, white);
    }
    /** Xyz from cielab. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     */
    public static float[] xyzFromCielab(float[] lab, float[] white) {
        return Native.toFloat(Native.call("xyz_from_cielab", true, "VV", "3", lab, white));
    }
    /** Cielch. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @return calculated components in documented order
     */
    public static double[] cielch(double[] lab) {
        return Native.call("cielch", false, "V", "3", lab);
    }
    /** Cielch. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @return calculated components in documented order
     */
    public static float[] cielch(float[] lab) {
        return Native.toFloat(Native.call("cielch", true, "V", "3", lab));
    }
    /** Delta e76. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     */
    public static double deltaE76(double[] lab1, double[] lab2) {
        return Native.call("delta_e76", false, "VV", "T", lab1, lab2)[0];
    }
    /** Delta e76. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     */
    public static float deltaE76(float[] lab1, float[] lab2) {
        return Native.toFloat(Native.call("delta_e76", true, "VV", "T", lab1, lab2))[0];
    }
    /** Delta e2000. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     */
    public static double deltaE2000(double[] lab1, double[] lab2) {
        return Native.call("delta_e2000", false, "VV", "T", lab1, lab2)[0];
    }
    /** Delta e2000. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     */
    public static float deltaE2000(float[] lab1, float[] lab2) {
        return Native.toFloat(Native.call("delta_e2000", true, "VV", "T", lab1, lab2))[0];
    }
    /** Rough reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static Complex roughReflection(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness) {
        double[] result = Native.call("rough_reflection", false, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness);
        return new Complex(result[0], result[1]);
    }
    /** Rough reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static ComplexF32 roughReflection(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex, float wavelength, float roughness) {
        float[] result = Native.toFloat(Native.call("rough_reflection", true, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness));
        return new ComplexF32(result[0], result[1]);
    }
    /** Debye waller reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static Complex debyeWallerReflection(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness) {
        double[] result = Native.call("debye_waller_reflection", false, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness);
        return new Complex(result[0], result[1]);
    }
    /** Debye waller reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static ComplexF32 debyeWallerReflection(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex, float wavelength, float roughness) {
        float[] result = Native.toFloat(Native.call("debye_waller_reflection", true, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness));
        return new ComplexF32(result[0], result[1]);
    }
    /** Rough transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static Complex roughTransmission(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness) {
        double[] result = Native.call("rough_transmission", false, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness);
        return new Complex(result[0], result[1]);
    }
    /** Rough transmission. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     */
    public static ComplexF32 roughTransmission(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex, float wavelength, float roughness) {
        float[] result = Native.toFloat(Native.call("rough_transmission", true, "PCCTTT", "C", polarization, incident, transmitted, tangentialIndex, wavelength, roughness));
        return new ComplexF32(result[0], result[1]);
    }
    /** Rough interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated value
     */
    public static double roughInterfaceReflectance(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness) {
        return Native.call("rough_interface_reflectance", false, "PCCTTT", "T", polarization, incident, transmitted, tangentialIndex, wavelength, roughness)[0];
    }
    /** Rough interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated value
     */
    public static float roughInterfaceReflectance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex, float wavelength, float roughness) {
        return Native.toFloat(Native.call("rough_interface_reflectance", true, "PCCTTT", "T", polarization, incident, transmitted, tangentialIndex, wavelength, roughness))[0];
    }
    /** Film phase thickness. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static Complex filmPhaseThickness(double ambient, Layer film, double wavelength, double angle) {
        double[] result = Native.call("film_phase_thickness", false, "TLTT", "C", ambient, film, wavelength, angle);
        return new Complex(result[0], result[1]);
    }
    /** Film phase thickness. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     */
    public static ComplexF32 filmPhaseThickness(float ambient, LayerF32 film, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("film_phase_thickness", true, "TLTT", "C", ambient, film, wavelength, angle));
        return new ComplexF32(result[0], result[1]);
    }
    /** Film extremum wavelength. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param thickness thickness
     * @param angle angle
     * @param order order
     * @return calculated value
     */
    public static double filmExtremumWavelength(double ambient, double filmIndex, double thickness, double angle, double order) {
        return Native.call("film_extremum_wavelength", false, "TTTTT", "T", ambient, filmIndex, thickness, angle, order)[0];
    }
    /** Film extremum wavelength. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param thickness thickness
     * @param angle angle
     * @param order order
     * @return calculated value
     */
    public static float filmExtremumWavelength(float ambient, float filmIndex, float thickness, float angle, float order) {
        return Native.toFloat(Native.call("film_extremum_wavelength", true, "TTTTT", "T", ambient, filmIndex, thickness, angle, order))[0];
    }
    /** Film thickness from fringes. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param angle angle
     * @param wavelength1 wavelength 1
     * @param wavelength2 wavelength 2
     * @return calculated value
     */
    public static double filmThicknessFromFringes(double ambient, double filmIndex, double angle, double wavelength1, double wavelength2) {
        return Native.call("film_thickness_from_fringes", false, "TTTTT", "T", ambient, filmIndex, angle, wavelength1, wavelength2)[0];
    }
    /** Film thickness from fringes. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param angle angle
     * @param wavelength1 wavelength 1
     * @param wavelength2 wavelength 2
     * @return calculated value
     */
    public static float filmThicknessFromFringes(float ambient, float filmIndex, float angle, float wavelength1, float wavelength2) {
        return Native.toFloat(Native.call("film_thickness_from_fringes", true, "TTTTT", "T", ambient, filmIndex, angle, wavelength1, wavelength2))[0];
    }
    /** Brewster angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] brewsterAnglePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("brewster_angle", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Brewster angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] brewsterAnglePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("brewster_angle", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Critical angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] criticalAnglePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("critical_angle", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Critical angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] criticalAnglePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("critical_angle", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Refraction angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] refractionAnglePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("refraction_angle", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Refraction angle with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] refractionAnglePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("refraction_angle", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Normal index with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] normalIndexPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("normal_index", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Normal index with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] normalIndexPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("normal_index", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Fresnel reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] fresnelReflectionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("fresnel_reflection", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Fresnel reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] fresnelReflectionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("fresnel_reflection", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Fresnel transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] fresnelTransmissionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("fresnel_transmission", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Fresnel transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] fresnelTransmissionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("fresnel_transmission", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] interfaceReflectancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("interface_reflectance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] interfaceReflectancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("interface_reflectance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Interface transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] interfaceTransmittancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("interface_transmittance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Interface transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] interfaceTransmittancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("interface_transmittance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Film reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmReflectionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_reflection", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Film reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmReflectionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_reflection", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Film transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmTransmissionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_transmission", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Film transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmTransmissionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_transmission", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Film reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmReflectancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_reflectance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Film reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmReflectancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_reflectance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Film transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmTransmittancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_transmittance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Film transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmTransmittancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_transmittance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Internal transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] internalTransmittancePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("internal_transmittance", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Internal transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] internalTransmittancePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("internal_transmittance", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Cascade reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] cascadeReflectancePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("cascade_reflectance", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Cascade reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] cascadeReflectancePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("cascade_reflectance", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Cascade transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] cascadeTransmittancePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("cascade_transmittance", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Cascade transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] cascadeTransmittancePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("cascade_transmittance", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Slab reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] slabReflectancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("slab_reflectance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Slab reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] slabReflectancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("slab_reflectance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Slab transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] slabTransmittancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("slab_transmittance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Slab transmittance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] slabTransmittancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("slab_transmittance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Pseudo dielectric with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] pseudoDielectricPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("pseudo_dielectric", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Pseudo dielectric with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] pseudoDielectricPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("pseudo_dielectric", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Quarter wave thickness with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] quarterWaveThicknessPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("quarter_wave_thickness", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Quarter wave thickness with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] quarterWaveThicknessPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("quarter_wave_thickness", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Bragg reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param pairs exact pairs
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] braggReflectancePropagate(long pairs, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("bragg_reflectance", false, "U", pairs, (values), (stdDevs), (correlation), 1);
    }
    /** Bragg reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param pairs exact pairs
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] braggReflectancePropagate(long pairs, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("bragg_reflectance", true, "U", pairs, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Bragg bandwidth with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] braggBandwidthPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("bragg_bandwidth", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Bragg bandwidth with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] braggBandwidthPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("bragg_bandwidth", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Ellipsometric angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] ellipsometricAnglesPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("ellipsometric_angles", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Ellipsometric angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] ellipsometricAnglesPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("ellipsometric_angles", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Rough reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughReflectionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("rough_reflection", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Rough reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughReflectionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("rough_reflection", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Debye waller reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] debyeWallerReflectionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("debye_waller_reflection", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Debye waller reflection with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] debyeWallerReflectionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("debye_waller_reflection", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Rough transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughTransmissionPropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("rough_transmission", false, "P", polarization, (values), (stdDevs), (correlation), 2);
    }
    /** Rough transmission with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughTransmissionPropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("rough_transmission", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Rough interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughInterfaceReflectancePropagate(int polarization, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("rough_interface_reflectance", false, "P", polarization, (values), (stdDevs), (correlation), 1);
    }
    /** Rough interface reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param polarization exact polarization
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] roughInterfaceReflectancePropagate(int polarization, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("rough_interface_reflectance", true, "P", polarization, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Film phase thickness with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmPhaseThicknessPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_phase_thickness", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Film phase thickness with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmPhaseThicknessPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_phase_thickness", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Film extremum wavelength with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param order exact order
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmExtremumWavelengthPropagate(double order, double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_extremum_wavelength", false, "T", order, (values), (stdDevs), (correlation), 1);
    }
    /** Film extremum wavelength with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param order exact order
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmExtremumWavelengthPropagate(float order, float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_extremum_wavelength", true, "T", order, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Film thickness from fringes with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmThicknessFromFringesPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("film_thickness_from_fringes", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Film thickness from fringes with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] filmThicknessFromFringesPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("film_thickness_from_fringes", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Ideal ar index with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] idealArIndexPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("ideal_ar_index", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Ideal ar index with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] idealArIndexPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("ideal_ar_index", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Quarter wave ar reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] quarterWaveArReflectancePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("quarter_wave_ar_reflectance", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Quarter wave ar reflectance with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] quarterWaveArReflectancePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("quarter_wave_ar_reflectance", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** V coat thicknesses with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] vCoatThicknessesPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("v_coat_thicknesses", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** V coat thicknesses with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] vCoatThicknessesPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("v_coat_thicknesses", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Rho from angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] rhoFromAnglesPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("rho_from_angles", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Rho from angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] rhoFromAnglesPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("rho_from_angles", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Ellipsometric nsc with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] ellipsometricNscPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("ellipsometric_nsc", false, "", null, (values), (stdDevs), (correlation), 3);
    }
    /** Ellipsometric nsc with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] ellipsometricNscPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("ellipsometric_nsc", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 3);
    }
    /** Pseudo dielectric from angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] pseudoDielectricFromAnglesPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("pseudo_dielectric_from_angles", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Pseudo dielectric from angles with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] pseudoDielectricFromAnglesPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("pseudo_dielectric_from_angles", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Tir phase shifts with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] tirPhaseShiftsPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("tir_phase_shifts", false, "", null, (values), (stdDevs), (correlation), 2);
    }
    /** Tir phase shifts with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] tirPhaseShiftsPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("tir_phase_shifts", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 2);
    }
    /** Tir phase difference with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] tirPhaseDifferencePropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("tir_phase_difference", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Tir phase difference with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] tirPhaseDifferencePropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("tir_phase_difference", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Penetration depth with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] penetrationDepthPropagate(double[] values, double[] stdDevs, double[] correlation) {
        return Native.propagate("penetration_depth", false, "", null, (values), (stdDevs), (correlation), 1);
    }
    /** Penetration depth with propagated uncertainty. Calls the C function with _propagate at the end.
     * @param values input values in the order of the C function
     * @param stdDevs input standard deviations, same length as values
     * @param correlation row-major correlation matrix, or null for the identity
     * @return one result per output field
     */
    public static UncertainResult[] penetrationDepthPropagate(float[] values, float[] stdDevs, float[] correlation) {
        return Native.propagate("penetration_depth", true, "", null, Native.toDouble(values), Native.toDouble(stdDevs), Native.toDouble(correlation), 1);
    }
    /** Brewster angle with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult brewsterAngle(Measured incident, Measured transmitted) {
        return Measurements.one("brewster_angle", "", null, new String[] {"incident", "transmitted"}, incident, transmitted);
    }
    /** Critical angle with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult criticalAngle(Measured incident, Measured transmitted) {
        return Measurements.one("critical_angle", "", null, new String[] {"incident", "transmitted"}, incident, transmitted);
    }
    /** Refraction angle with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param angle angle with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult refractionAngle(Measured incident, Measured transmitted, Measured angle) {
        return Measurements.one("refraction_angle", "", null, new String[] {"incident", "transmitted", "angle"}, incident, transmitted, angle);
    }
    /** Normal index with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param index index with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] normalIndex(MeasuredComplex index, Measured tangentialIndex) {
        return Measurements.run("normal_index", "", null, 2, new String[] {"index", "tangentialIndex"}, index, tangentialIndex);
    }
    /** Fresnel reflection with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param polarization polarization (exact)
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] fresnelReflection(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex) {
        return Measurements.run("fresnel_reflection", "P", polarization, 2, new String[] {"incident", "transmitted", "tangentialIndex"}, incident, transmitted, tangentialIndex);
    }
    /** Fresnel transmission with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param polarization polarization (exact)
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] fresnelTransmission(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex) {
        return Measurements.run("fresnel_transmission", "P", polarization, 2, new String[] {"incident", "transmitted", "tangentialIndex"}, incident, transmitted, tangentialIndex);
    }
    /** Interface reflectance with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param polarization polarization (exact)
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult interfaceReflectance(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex) {
        return Measurements.one("interface_reflectance", "P", polarization, new String[] {"incident", "transmitted", "tangentialIndex"}, incident, transmitted, tangentialIndex);
    }
    /** Interface transmittance with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param polarization polarization (exact)
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult interfaceTransmittance(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex) {
        return Measurements.one("interface_transmittance", "P", polarization, new String[] {"incident", "transmitted", "tangentialIndex"}, incident, transmitted, tangentialIndex);
    }
    /** Film reflection with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] filmReflection(int polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle) {
        return Measurements.run("film_reflection", "P", polarization, 2, new String[] {"ambient", "film", "substrate", "wavelength", "angle"}, ambient, film, substrate, wavelength, angle);
    }
    /** Film transmission with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] filmTransmission(int polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle) {
        return Measurements.run("film_transmission", "P", polarization, 2, new String[] {"ambient", "film", "substrate", "wavelength", "angle"}, ambient, film, substrate, wavelength, angle);
    }
    /** Film reflectance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult filmReflectance(int polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle) {
        return Measurements.one("film_reflectance", "P", polarization, new String[] {"ambient", "film", "substrate", "wavelength", "angle"}, ambient, film, substrate, wavelength, angle);
    }
    /** Film transmittance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult filmTransmittance(int polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle) {
        return Measurements.one("film_transmittance", "P", polarization, new String[] {"ambient", "film", "substrate", "wavelength", "angle"}, ambient, film, substrate, wavelength, angle);
    }
    /** Internal transmittance with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param layer layer with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @param wavelength wavelength with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult internalTransmittance(MeasuredLayer layer, Measured tangentialIndex, Measured wavelength) {
        return Measurements.one("internal_transmittance", "", null, new String[] {"layer", "tangentialIndex", "wavelength"}, layer, tangentialIndex, wavelength);
    }
    /** Cascade reflectance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult cascadeReflectance(Measured frontReflectance, Measured frontTransmittance, Measured frontReflectanceBack, Measured frontTransmittanceBack, Measured backReflectance, Measured internal) {
        return Measurements.one("cascade_reflectance", "", null, new String[] {"frontReflectance", "frontTransmittance", "frontReflectanceBack", "frontTransmittanceBack", "backReflectance", "internal"}, frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal);
    }
    /** Cascade transmittance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult cascadeTransmittance(Measured frontTransmittance, Measured frontReflectanceBack, Measured backReflectance, Measured backTransmittance, Measured internal) {
        return Measurements.one("cascade_transmittance", "", null, new String[] {"frontTransmittance", "frontReflectanceBack", "backReflectance", "backTransmittance", "internal"}, frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal);
    }
    /** Slab reflectance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult slabReflectance(int polarization, Measured ambient, MeasuredLayer slab, Measured exit, Measured wavelength, Measured angle) {
        return Measurements.one("slab_reflectance", "P", polarization, new String[] {"ambient", "slab", "exit", "wavelength", "angle"}, ambient, slab, exit, wavelength, angle);
    }
    /** Slab transmittance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult slabTransmittance(int polarization, Measured ambient, MeasuredLayer slab, Measured exit, Measured wavelength, Measured angle) {
        return Measurements.one("slab_transmittance", "P", polarization, new String[] {"ambient", "slab", "exit", "wavelength", "angle"}, ambient, slab, exit, wavelength, angle);
    }
    /** Pseudo dielectric with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param rP r p with its standard deviation
     * @param rS r s with its standard deviation
     * @param ambient ambient with its standard deviation
     * @param angle angle with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] pseudoDielectric(MeasuredComplex rP, MeasuredComplex rS, Measured ambient, Measured angle) {
        return Measurements.run("pseudo_dielectric", "", null, 2, new String[] {"rP", "rS", "ambient", "angle"}, rP, rS, ambient, angle);
    }
    /** Quarter wave thickness with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param index index with its standard deviation
     * @param wavelength wavelength with its standard deviation
     * @param tangentialIndex tangential index with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult quarterWaveThickness(Measured index, Measured wavelength, Measured tangentialIndex) {
        return Measurements.one("quarter_wave_thickness", "", null, new String[] {"index", "wavelength", "tangentialIndex"}, index, wavelength, tangentialIndex);
    }
    /** Bragg reflectance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult braggReflectance(Measured high, Measured low, long pairs, Measured ambient, Measured substrate) {
        return Measurements.one("bragg_reflectance", "U", pairs, new String[] {"high", "low", "ambient", "substrate"}, high, low, ambient, substrate);
    }
    /** Bragg bandwidth with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param high high with its standard deviation
     * @param low low with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult braggBandwidth(Measured high, Measured low) {
        return Measurements.one("bragg_bandwidth", "", null, new String[] {"high", "low"}, high, low);
    }
    /** Ellipsometric angles with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param rP r p with its standard deviation
     * @param rS r s with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] ellipsometricAngles(MeasuredComplex rP, MeasuredComplex rS) {
        return Measurements.run("ellipsometric_angles", "", null, 2, new String[] {"rP", "rS"}, rP, rS);
    }
    /** Rough reflection with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] roughReflection(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness) {
        return Measurements.run("rough_reflection", "P", polarization, 2, new String[] {"incident", "transmitted", "tangentialIndex", "wavelength", "roughness"}, incident, transmitted, tangentialIndex, wavelength, roughness);
    }
    /** Debye waller reflection with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] debyeWallerReflection(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness) {
        return Measurements.run("debye_waller_reflection", "P", polarization, 2, new String[] {"incident", "transmitted", "tangentialIndex", "wavelength", "roughness"}, incident, transmitted, tangentialIndex, wavelength, roughness);
    }
    /** Rough transmission with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] roughTransmission(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness) {
        return Measurements.run("rough_transmission", "P", polarization, 2, new String[] {"incident", "transmitted", "tangentialIndex", "wavelength", "roughness"}, incident, transmitted, tangentialIndex, wavelength, roughness);
    }
    /** Rough interface reflectance with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult roughInterfaceReflectance(int polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness) {
        return Measurements.one("rough_interface_reflectance", "P", polarization, new String[] {"incident", "transmitted", "tangentialIndex", "wavelength", "roughness"}, incident, transmitted, tangentialIndex, wavelength, roughness);
    }
    /** Film phase thickness with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param ambient ambient with its standard deviation
     * @param film film with its standard deviation
     * @param wavelength wavelength with its standard deviation
     * @param angle angle with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] filmPhaseThickness(Measured ambient, MeasuredLayer film, Measured wavelength, Measured angle) {
        return Measurements.run("film_phase_thickness", "", null, 2, new String[] {"ambient", "film", "wavelength", "angle"}, ambient, film, wavelength, angle);
    }
    /** Film extremum wavelength with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult filmExtremumWavelength(Measured ambient, Measured filmIndex, Measured thickness, Measured angle, double order) {
        return Measurements.one("film_extremum_wavelength", "T", order, new String[] {"ambient", "filmIndex", "thickness", "angle"}, ambient, filmIndex, thickness, angle);
    }
    /** Film thickness from fringes with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult filmThicknessFromFringes(Measured ambient, Measured filmIndex, Measured angle, Measured wavelength1, Measured wavelength2) {
        return Measurements.one("film_thickness_from_fringes", "", null, new String[] {"ambient", "filmIndex", "angle", "wavelength1", "wavelength2"}, ambient, filmIndex, angle, wavelength1, wavelength2);
    }
    /** Ideal ar index with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param ambient ambient with its standard deviation
     * @param substrate substrate with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult idealArIndex(Measured ambient, Measured substrate) {
        return Measurements.one("ideal_ar_index", "", null, new String[] {"ambient", "substrate"}, ambient, substrate);
    }
    /** Quarter wave ar reflectance with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param ambient ambient with its standard deviation
     * @param film film with its standard deviation
     * @param substrate substrate with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult quarterWaveArReflectance(Measured ambient, Measured film, Measured substrate) {
        return Measurements.one("quarter_wave_ar_reflectance", "", null, new String[] {"ambient", "film", "substrate"}, ambient, film, substrate);
    }
    /** V coat thicknesses with measured inputs. Values have the bits of the plain call. A warning names an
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
    public static UncertainResult[] vCoatThicknesses(Measured ambient, Measured outer, Measured inner, Measured substrate, Measured wavelength) {
        return Measurements.run("v_coat_thicknesses", "", null, 2, new String[] {"ambient", "outer", "inner", "substrate", "wavelength"}, ambient, outer, inner, substrate, wavelength);
    }
    /** Rho from angles with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param psi psi with its standard deviation
     * @param delta delta with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] rhoFromAngles(Measured psi, Measured delta) {
        return Measurements.run("rho_from_angles", "", null, 2, new String[] {"psi", "delta"}, psi, delta);
    }
    /** Ellipsometric nsc with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param psi psi with its standard deviation
     * @param delta delta with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] ellipsometricNsc(Measured psi, Measured delta) {
        return Measurements.run("ellipsometric_nsc", "", null, 3, new String[] {"psi", "delta"}, psi, delta);
    }
    /** Pseudo dielectric from angles with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param psi psi with its standard deviation
     * @param delta delta with its standard deviation
     * @param ambient ambient with its standard deviation
     * @param angle angle with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] pseudoDielectricFromAngles(Measured psi, Measured delta, Measured ambient, Measured angle) {
        return Measurements.run("pseudo_dielectric_from_angles", "", null, 2, new String[] {"psi", "delta", "ambient", "angle"}, psi, delta, ambient, angle);
    }
    /** Tir phase shifts with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param angle angle with its standard deviation
     * @return one result per output field
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult[] tirPhaseShifts(Measured incident, Measured transmitted, Measured angle) {
        return Measurements.run("tir_phase_shifts", "", null, 2, new String[] {"incident", "transmitted", "angle"}, incident, transmitted, angle);
    }
    /** Tir phase difference with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param angle angle with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult tirPhaseDifference(Measured incident, Measured transmitted, Measured angle) {
        return Measurements.one("tir_phase_difference", "", null, new String[] {"incident", "transmitted", "angle"}, incident, transmitted, angle);
    }
    /** Penetration depth with measured inputs. Values have the bits of the plain call. A warning names an
     * input whose two-standard-deviation interval leaves its range or reaches a seam; one System.Logger
     * WARNING is written for it.
     * @param incident incident with its standard deviation
     * @param transmitted transmitted with its standard deviation
     * @param angle angle with its standard deviation
     * @param wavelength wavelength with its standard deviation
     * @return the result with its gradient
     * @throws ThinfilmException when an input is out of range, a standard deviation is not valid, or no output is available
     */
    public static UncertainResult penetrationDepth(Measured incident, Measured transmitted, Measured angle, Measured wavelength) {
        return Measurements.one("penetration_depth", "", null, new String[] {"incident", "transmitted", "angle", "wavelength"}, incident, transmitted, angle, wavelength);
    }
}
