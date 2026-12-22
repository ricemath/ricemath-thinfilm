package com.ricemath.thinfilm;

/** Thin-film optics over the native C library. Angles are radians; lengths share one unit.
 * Calls copy inputs into a confined arena and retain no caller memory.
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static Complex normalIndex(Complex index, double tangentialIndex) {
        double[] result = Native.call("normal_index", false, "CT", "C", index, tangentialIndex);
        return new Complex(result[0], result[1]);
    }

    /** Normal index. See the user page for units and conventions.
     * @param index index
     * @param tangentialIndex tangential index
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double interfaceReflectance(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        double[] result = Native.call("interface_reflectance", false, "PCCT", "T", polarization, incident, transmitted, tangentialIndex);
        return result[0];
    }

    /** Interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float interfaceReflectance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("interface_reflectance", true, "PCCT", "T", polarization, incident, transmitted, tangentialIndex));
        return result[0];
    }

    /** Interface transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double interfaceTransmittance(int polarization, Complex incident, Complex transmitted, double tangentialIndex) {
        double[] result = Native.call("interface_transmittance", false, "PCCT", "T", polarization, incident, transmitted, tangentialIndex);
        return result[0];
    }

    /** Interface transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float interfaceTransmittance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("interface_transmittance", true, "PCCT", "T", polarization, incident, transmitted, tangentialIndex));
        return result[0];
    }

    /** Brewster angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double brewsterAngle(double incident, double transmitted) {
        double[] result = Native.call("brewster_angle", false, "TT", "T", incident, transmitted);
        return result[0];
    }

    /** Brewster angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float brewsterAngle(float incident, float transmitted) {
        float[] result = Native.toFloat(Native.call("brewster_angle", true, "TT", "T", incident, transmitted));
        return result[0];
    }

    /** Critical angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double criticalAngle(double incident, double transmitted) {
        double[] result = Native.call("critical_angle", false, "TT", "T", incident, transmitted);
        return result[0];
    }

    /** Critical angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float criticalAngle(float incident, float transmitted) {
        float[] result = Native.toFloat(Native.call("critical_angle", true, "TT", "T", incident, transmitted));
        return result[0];
    }

    /** Refraction angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double refractionAngle(double incident, double transmitted, double angle) {
        double[] result = Native.call("refraction_angle", false, "TTT", "T", incident, transmitted, angle);
        return result[0];
    }

    /** Refraction angle. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float refractionAngle(float incident, float transmitted, float angle) {
        float[] result = Native.toFloat(Native.call("refraction_angle", true, "TTT", "T", incident, transmitted, angle));
        return result[0];
    }

    /** Film reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double filmReflectance(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("film_reflectance", false, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle);
        return result[0];
    }

    /** Film reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float filmReflectance(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("film_reflectance", true, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle));
        return result[0];
    }

    /** Film transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double filmTransmittance(int polarization, double ambient, Layer film, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("film_transmittance", false, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle);
        return result[0];
    }

    /** Film transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float filmTransmittance(int polarization, float ambient, LayerF32 film, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("film_transmittance", true, "PTLCTT", "T", polarization, ambient, film, substrate, wavelength, angle));
        return result[0];
    }

    /** Internal transmittance. See the user page for units and conventions.
     * @param layer layer
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double internalTransmittance(Layer layer, double tangentialIndex, double wavelength) {
        double[] result = Native.call("internal_transmittance", false, "LTT", "T", layer, tangentialIndex, wavelength);
        return result[0];
    }

    /** Internal transmittance. See the user page for units and conventions.
     * @param layer layer
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float internalTransmittance(LayerF32 layer, float tangentialIndex, float wavelength) {
        float[] result = Native.toFloat(Native.call("internal_transmittance", true, "LTT", "T", layer, tangentialIndex, wavelength));
        return result[0];
    }

    /** Cascade reflectance. See the user page for units and conventions.
     * @param frontReflectance front reflectance
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param frontTransmittanceBack front transmittance back
     * @param backReflectance back reflectance
     * @param internal internal
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double cascadeReflectance(double frontReflectance, double frontTransmittance, double frontReflectanceBack, double frontTransmittanceBack, double backReflectance, double internal) {
        double[] result = Native.call("cascade_reflectance", false, "TTTTTT", "T", frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal);
        return result[0];
    }

    /** Cascade reflectance. See the user page for units and conventions.
     * @param frontReflectance front reflectance
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param frontTransmittanceBack front transmittance back
     * @param backReflectance back reflectance
     * @param internal internal
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float cascadeReflectance(float frontReflectance, float frontTransmittance, float frontReflectanceBack, float frontTransmittanceBack, float backReflectance, float internal) {
        float[] result = Native.toFloat(Native.call("cascade_reflectance", true, "TTTTTT", "T", frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal));
        return result[0];
    }

    /** Cascade transmittance. See the user page for units and conventions.
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param backReflectance back reflectance
     * @param backTransmittance back transmittance
     * @param internal internal
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double cascadeTransmittance(double frontTransmittance, double frontReflectanceBack, double backReflectance, double backTransmittance, double internal) {
        double[] result = Native.call("cascade_transmittance", false, "TTTTT", "T", frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal);
        return result[0];
    }

    /** Cascade transmittance. See the user page for units and conventions.
     * @param frontTransmittance front transmittance
     * @param frontReflectanceBack front reflectance back
     * @param backReflectance back reflectance
     * @param backTransmittance back transmittance
     * @param internal internal
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float cascadeTransmittance(float frontTransmittance, float frontReflectanceBack, float backReflectance, float backTransmittance, float internal) {
        float[] result = Native.toFloat(Native.call("cascade_transmittance", true, "TTTTT", "T", frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal));
        return result[0];
    }

    /** Slab reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double slabReflectance(int polarization, double ambient, Layer slab, double exit, double wavelength, double angle) {
        double[] result = Native.call("slab_reflectance", false, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle);
        return result[0];
    }

    /** Slab reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float slabReflectance(int polarization, float ambient, LayerF32 slab, float exit, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("slab_reflectance", true, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle));
        return result[0];
    }

    /** Slab transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double slabTransmittance(int polarization, double ambient, Layer slab, double exit, double wavelength, double angle) {
        double[] result = Native.call("slab_transmittance", false, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle);
        return result[0];
    }

    /** Slab transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param slab slab
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float slabTransmittance(int polarization, float ambient, LayerF32 slab, float exit, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("slab_transmittance", true, "PTLTTT", "T", polarization, ambient, slab, exit, wavelength, angle));
        return result[0];
    }

    /** Pseudo dielectric. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double quarterWaveThickness(double index, double wavelength, double tangentialIndex) {
        double[] result = Native.call("quarter_wave_thickness", false, "TTT", "T", index, wavelength, tangentialIndex);
        return result[0];
    }

    /** Quarter wave thickness. See the user page for units and conventions.
     * @param index index
     * @param wavelength wavelength
     * @param tangentialIndex tangential index
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float quarterWaveThickness(float index, float wavelength, float tangentialIndex) {
        float[] result = Native.toFloat(Native.call("quarter_wave_thickness", true, "TTT", "T", index, wavelength, tangentialIndex));
        return result[0];
    }

    /** Bragg reflectance. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @param pairs pairs
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double braggReflectance(double high, double low, long pairs, double ambient, double substrate) {
        double[] result = Native.call("bragg_reflectance", false, "TTUTT", "T", high, low, pairs, ambient, substrate);
        return result[0];
    }

    /** Bragg reflectance. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @param pairs pairs
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float braggReflectance(float high, float low, long pairs, float ambient, float substrate) {
        float[] result = Native.toFloat(Native.call("bragg_reflectance", true, "TTUTT", "T", high, low, pairs, ambient, substrate));
        return result[0];
    }

    /** Bragg bandwidth. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double braggBandwidth(double high, double low) {
        double[] result = Native.call("bragg_bandwidth", false, "TT", "T", high, low);
        return result[0];
    }

    /** Bragg bandwidth. See the user page for units and conventions.
     * @param high high
     * @param low low
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float braggBandwidth(float high, float low) {
        float[] result = Native.toFloat(Native.call("bragg_bandwidth", true, "TT", "T", high, low));
        return result[0];
    }

    /** Ellipsometric angles. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] ellipsometricAngles(Complex rP, Complex rS) {
        double[] result = Native.call("ellipsometric_angles", false, "CC", "2", rP, rS);
        return result;
    }

    /** Ellipsometric angles. See the user page for units and conventions.
     * @param rP r p
     * @param rS r s
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] ellipsometricAngles(ComplexF32 rP, ComplexF32 rS) {
        float[] result = Native.toFloat(Native.call("ellipsometric_angles", true, "CC", "2", rP, rS));
        return result;
    }

    /** Chromaticity. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] chromaticity(double[] xyz) {
        double[] result = Native.call("chromaticity", false, "V", "2", xyz);
        return result;
    }

    /** Chromaticity. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] chromaticity(float[] xyz) {
        float[] result = Native.toFloat(Native.call("chromaticity", true, "V", "2", xyz));
        return result;
    }

    /** Cielab. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] cielab(double[] xyz, double[] white) {
        double[] result = Native.call("cielab", false, "VV", "3", xyz, white);
        return result;
    }

    /** Cielab. See the user page for units and conventions.
     * @param xyz xyz (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] cielab(float[] xyz, float[] white) {
        float[] result = Native.toFloat(Native.call("cielab", true, "VV", "3", xyz, white));
        return result;
    }

    /** Stack reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackReflectance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_reflectance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle);
        return result[0];
    }

    /** Stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackReflectance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_reflectance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle));
        return result[0];
    }

    /** Stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackTransmittance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_transmittance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle);
        return result[0];
    }

    /** Stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackTransmittance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_transmittance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle));
        return result[0];
    }

    /** Stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_absorptance", false, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle);
        return result[0];
    }

    /** Stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackAbsorptance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_absorptance", true, "PTMNCTT", "T", polarization, ambient, layers, substrate, wavelength, angle));
        return result[0];
    }

    /** Tristimulus. See the user page for units and conventions.
     * @param spectrum spectrum
     * @param xWeights x weights
     * @param yWeights y weights
     * @param zWeights z weights
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] tristimulus(double[] spectrum, double[] xWeights, double[] yWeights, double[] zWeights) {
        Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);
        double[] result = Native.call("tristimulus", false, "AAAAN", "3", spectrum, xWeights, yWeights, zWeights);
        return result;
    }

    /** Tristimulus. See the user page for units and conventions.
     * @param spectrum spectrum
     * @param xWeights x weights
     * @param yWeights y weights
     * @param zWeights z weights
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] tristimulus(float[] spectrum, float[] xWeights, float[] yWeights, float[] zWeights) {
        Native.equalLengths(spectrum.length, xWeights.length, yWeights.length, zWeights.length);
        float[] result = Native.toFloat(Native.call("tristimulus", true, "AAAAN", "3", spectrum, xWeights, yWeights, zWeights));
        return result;
    }

    /** Ideal ar index. See the user page for units and conventions.
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double idealArIndex(double ambient, double substrate) {
        double[] result = Native.call("ideal_ar_index", false, "TT", "T", ambient, substrate);
        return result[0];
    }

    /** Ideal ar index. See the user page for units and conventions.
     * @param ambient ambient
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float idealArIndex(float ambient, float substrate) {
        float[] result = Native.toFloat(Native.call("ideal_ar_index", true, "TT", "T", ambient, substrate));
        return result[0];
    }

    /** Quarter wave ar reflectance. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double quarterWaveArReflectance(double ambient, double film, double substrate) {
        double[] result = Native.call("quarter_wave_ar_reflectance", false, "TTT", "T", ambient, film, substrate);
        return result[0];
    }

    /** Quarter wave ar reflectance. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param substrate substrate
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float quarterWaveArReflectance(float ambient, float film, float substrate) {
        float[] result = Native.toFloat(Native.call("quarter_wave_ar_reflectance", true, "TTT", "T", ambient, film, substrate));
        return result[0];
    }

    /** V coat thicknesses. See the user page for units and conventions.
     * @param ambient ambient
     * @param outer outer
     * @param inner inner
     * @param substrate substrate
     * @param wavelength wavelength
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] vCoatThicknesses(double ambient, double outer, double inner, double substrate, double wavelength) {
        double[] result = Native.call("v_coat_thicknesses", false, "TTTTT", "2", ambient, outer, inner, substrate, wavelength);
        return result;
    }

    /** V coat thicknesses. See the user page for units and conventions.
     * @param ambient ambient
     * @param outer outer
     * @param inner inner
     * @param substrate substrate
     * @param wavelength wavelength
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] vCoatThicknesses(float ambient, float outer, float inner, float substrate, float wavelength) {
        float[] result = Native.toFloat(Native.call("v_coat_thicknesses", true, "TTTTT", "2", ambient, outer, inner, substrate, wavelength));
        return result;
    }

    /** Rho from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static Complex rhoFromAngles(double psi, double delta) {
        double[] result = Native.call("rho_from_angles", false, "TT", "C", psi, delta);
        return new Complex(result[0], result[1]);
    }

    /** Rho from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static ComplexF32 rhoFromAngles(float psi, float delta) {
        float[] result = Native.toFloat(Native.call("rho_from_angles", true, "TT", "C", psi, delta));
        return new ComplexF32(result[0], result[1]);
    }

    /** Ellipsometric nsc. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] ellipsometricNsc(double psi, double delta) {
        double[] result = Native.call("ellipsometric_nsc", false, "TT", "3", psi, delta);
        return result;
    }

    /** Ellipsometric nsc. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] ellipsometricNsc(float psi, float delta) {
        float[] result = Native.toFloat(Native.call("ellipsometric_nsc", true, "TT", "3", psi, delta));
        return result;
    }

    /** Pseudo dielectric from angles. See the user page for units and conventions.
     * @param psi psi
     * @param delta delta
     * @param ambient ambient
     * @param angle angle
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double incoherentStackReflectance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        double[] result = Native.call("incoherent_stack_reflectance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle);
        return result[0];
    }

    /** Incoherent stack reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float incoherentStackReflectance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("incoherent_stack_reflectance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle));
        return result[0];
    }

    /** Incoherent stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double incoherentStackTransmittance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        double[] result = Native.call("incoherent_stack_transmittance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle);
        return result[0];
    }

    /** Incoherent stack transmittance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float incoherentStackTransmittance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("incoherent_stack_transmittance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle));
        return result[0];
    }

    /** Incoherent stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double incoherentStackAbsorptance(int polarization, double ambient, Layer[] layers, double exit, double wavelength, double angle) {
        double[] result = Native.call("incoherent_stack_absorptance", false, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle);
        return result[0];
    }

    /** Incoherent stack absorptance. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param exit exit
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float incoherentStackAbsorptance(int polarization, float ambient, LayerF32[] layers, float exit, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("incoherent_stack_absorptance", true, "PTMNTTT", "T", polarization, ambient, layers, exit, wavelength, angle));
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackLayerAbsorptance(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer) {
        double[] result = Native.call("stack_layer_absorptance", false, "PTMNCTTI", "T", polarization, ambient, layers, substrate, wavelength, angle, layer);
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackLayerAbsorptance(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer) {
        float[] result = Native.toFloat(Native.call("stack_layer_absorptance", true, "PTMNCTTI", "T", polarization, ambient, layers, substrate, wavelength, angle, layer));
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackFluxAt(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth) {
        double[] result = Native.call("stack_flux_at", false, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth);
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackFluxAt(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer, float depth) {
        float[] result = Native.toFloat(Native.call("stack_flux_at", true, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth));
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double stackAbsorptionDensity(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle, long layer, double depth) {
        double[] result = Native.call("stack_absorption_density", false, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth);
        return result[0];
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float stackAbsorptionDensity(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle, long layer, float depth) {
        float[] result = Native.toFloat(Native.call("stack_absorption_density", true, "PTMNCTTIT", "T", polarization, ambient, layers, substrate, wavelength, angle, layer, depth));
        return result[0];
    }

    /** Stack layer absorptances. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] stackLayerAbsorptances(int polarization, double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_layer_absorptances", false, "PTMNCTT", "A", polarization, ambient, layers, substrate, wavelength, angle);
        return result;
    }

    /** Stack layer absorptances. See the user page for units and conventions.
     * @param polarization polarization
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] stackLayerAbsorptances(int polarization, float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_layer_absorptances", true, "PTMNCTT", "A", polarization, ambient, layers, substrate, wavelength, angle));
        return result;
    }

    /** Stack ellipsometric angles. See the user page for units and conventions.
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] stackEllipsometricAngles(double ambient, Layer[] layers, Complex substrate, double wavelength, double angle) {
        double[] result = Native.call("stack_ellipsometric_angles", false, "TMNCTT", "2", ambient, layers, substrate, wavelength, angle);
        return result;
    }

    /** Stack ellipsometric angles. See the user page for units and conventions.
     * @param ambient ambient
     * @param layers layers
     * @param substrate substrate
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] stackEllipsometricAngles(float ambient, LayerF32[] layers, ComplexF32 substrate, float wavelength, float angle) {
        float[] result = Native.toFloat(Native.call("stack_ellipsometric_angles", true, "TMNCTT", "2", ambient, layers, substrate, wavelength, angle));
        return result;
    }

    /** Tir phase shifts. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] tirPhaseShifts(double incident, double transmitted, double angle) {
        double[] result = Native.call("tir_phase_shifts", false, "TTT", "2", incident, transmitted, angle);
        return result;
    }

    /** Tir phase shifts. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] tirPhaseShifts(float incident, float transmitted, float angle) {
        float[] result = Native.toFloat(Native.call("tir_phase_shifts", true, "TTT", "2", incident, transmitted, angle));
        return result;
    }

    /** Tir phase difference. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double tirPhaseDifference(double incident, double transmitted, double angle) {
        double[] result = Native.call("tir_phase_difference", false, "TTT", "T", incident, transmitted, angle);
        return result[0];
    }

    /** Tir phase difference. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float tirPhaseDifference(float incident, float transmitted, float angle) {
        float[] result = Native.toFloat(Native.call("tir_phase_difference", true, "TTT", "T", incident, transmitted, angle));
        return result[0];
    }

    /** Penetration depth. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @param wavelength wavelength
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double penetrationDepth(double incident, double transmitted, double angle, double wavelength) {
        double[] result = Native.call("penetration_depth", false, "TTTT", "T", incident, transmitted, angle, wavelength);
        return result[0];
    }

    /** Penetration depth. See the user page for units and conventions.
     * @param incident incident
     * @param transmitted transmitted
     * @param angle angle
     * @param wavelength wavelength
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float penetrationDepth(float incident, float transmitted, float angle, float wavelength) {
        float[] result = Native.toFloat(Native.call("penetration_depth", true, "TTTT", "T", incident, transmitted, angle, wavelength));
        return result[0];
    }

    /** Xyz from cielab. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] xyzFromCielab(double[] lab, double[] white) {
        double[] result = Native.call("xyz_from_cielab", false, "VV", "3", lab, white);
        return result;
    }

    /** Xyz from cielab. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @param white white (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] xyzFromCielab(float[] lab, float[] white) {
        float[] result = Native.toFloat(Native.call("xyz_from_cielab", true, "VV", "3", lab, white));
        return result;
    }

    /** Cielch. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double[] cielch(double[] lab) {
        double[] result = Native.call("cielch", false, "V", "3", lab);
        return result;
    }

    /** Cielch. See the user page for units and conventions.
     * @param lab lab (exactly three values)
     * @return calculated components in documented order
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float[] cielch(float[] lab) {
        float[] result = Native.toFloat(Native.call("cielch", true, "V", "3", lab));
        return result;
    }

    /** Delta e76. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double deltaE76(double[] lab1, double[] lab2) {
        double[] result = Native.call("delta_e76", false, "VV", "T", lab1, lab2);
        return result[0];
    }

    /** Delta e76. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float deltaE76(float[] lab1, float[] lab2) {
        float[] result = Native.toFloat(Native.call("delta_e76", true, "VV", "T", lab1, lab2));
        return result[0];
    }

    /** Delta e2000. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double deltaE2000(double[] lab1, double[] lab2) {
        double[] result = Native.call("delta_e2000", false, "VV", "T", lab1, lab2);
        return result[0];
    }

    /** Delta e2000. See the user page for units and conventions.
     * @param lab1 lab1 (exactly three values)
     * @param lab2 lab2 (exactly three values)
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float deltaE2000(float[] lab1, float[] lab2) {
        float[] result = Native.toFloat(Native.call("delta_e2000", true, "VV", "T", lab1, lab2));
        return result[0];
    }

    /** Rough reflection. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double roughInterfaceReflectance(int polarization, Complex incident, Complex transmitted, double tangentialIndex, double wavelength, double roughness) {
        double[] result = Native.call("rough_interface_reflectance", false, "PCCTTT", "T", polarization, incident, transmitted, tangentialIndex, wavelength, roughness);
        return result[0];
    }

    /** Rough interface reflectance. See the user page for units and conventions.
     * @param polarization polarization
     * @param incident incident
     * @param transmitted transmitted
     * @param tangentialIndex tangential index
     * @param wavelength wavelength
     * @param roughness roughness
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float roughInterfaceReflectance(int polarization, ComplexF32 incident, ComplexF32 transmitted, float tangentialIndex, float wavelength, float roughness) {
        float[] result = Native.toFloat(Native.call("rough_interface_reflectance", true, "PCCTTT", "T", polarization, incident, transmitted, tangentialIndex, wavelength, roughness));
        return result[0];
    }

    /** Film phase thickness. See the user page for units and conventions.
     * @param ambient ambient
     * @param film film
     * @param wavelength wavelength
     * @param angle angle
     * @return calculated complex value
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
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
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double filmExtremumWavelength(double ambient, double filmIndex, double thickness, double angle, double order) {
        double[] result = Native.call("film_extremum_wavelength", false, "TTTTT", "T", ambient, filmIndex, thickness, angle, order);
        return result[0];
    }

    /** Film extremum wavelength. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param thickness thickness
     * @param angle angle
     * @param order order
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float filmExtremumWavelength(float ambient, float filmIndex, float thickness, float angle, float order) {
        float[] result = Native.toFloat(Native.call("film_extremum_wavelength", true, "TTTTT", "T", ambient, filmIndex, thickness, angle, order));
        return result[0];
    }

    /** Film thickness from fringes. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param angle angle
     * @param wavelength1 wavelength 1
     * @param wavelength2 wavelength 2
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static double filmThicknessFromFringes(double ambient, double filmIndex, double angle, double wavelength1, double wavelength2) {
        double[] result = Native.call("film_thickness_from_fringes", false, "TTTTT", "T", ambient, filmIndex, angle, wavelength1, wavelength2);
        return result[0];
    }

    /** Film thickness from fringes. See the user page for units and conventions.
     * @param ambient ambient
     * @param filmIndex film index
     * @param angle angle
     * @param wavelength1 wavelength 1
     * @param wavelength2 wavelength 2
     * @return calculated value
     * @throws ThinfilmException when the native library rejects the input or has no value
     */
    public static float filmThicknessFromFringes(float ambient, float filmIndex, float angle, float wavelength1, float wavelength2) {
        float[] result = Native.toFloat(Native.call("film_thickness_from_fringes", true, "TTTTT", "T", ambient, filmIndex, angle, wavelength1, wavelength2));
        return result[0];
    }
}
