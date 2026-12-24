package com.ricemath.thinfilm;

/** Checks that plain calls with double and float arguments compile without a cast. The file is made by
 * java/tools/gen_ambiguity_test.py; do not edit it by hand. */
public final class AmbiguityTest {
    private AmbiguityTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean sameBits(Object plain, Object measured) {
        if (plain instanceof Double d && measured instanceof UncertainResult r) {
            return Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(r.value());
        }
        if (plain instanceof double[] a && measured instanceof UncertainResult[] r) {
            if (a.length != r.length) return false;
            for (int i = 0; i < a.length; i++) {
                if (Double.doubleToRawLongBits(a[i]) != Double.doubleToRawLongBits(r[i].value())) return false;
            }
            return true;
        }
        if (plain instanceof Thinfilm.Complex c && measured instanceof UncertainResult[] r) {
            return r.length == 2 && Double.doubleToRawLongBits(c.re()) == Double.doubleToRawLongBits(r[0].value())
                    && Double.doubleToRawLongBits(c.im()) == Double.doubleToRawLongBits(r[1].value());
        }
        return false;
    }

    public static void main(String[] args) {
        int calls = 0;
        { // normalIndex
            Thinfilm.Complex d = Thinfilm.normalIndex(new Thinfilm.Complex(1.5, 0.1), 0.2);
            Thinfilm.ComplexF32 f = Thinfilm.normalIndex(new Thinfilm.ComplexF32(1.5f, 0.1f), 0.2f);
            Object m = Thinfilm.normalIndex(MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.1)), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "normalIndex");
            calls += 2;
        }
        { // fresnelReflection
            Thinfilm.Complex d = Thinfilm.fresnelReflection(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2);
            Thinfilm.ComplexF32 f = Thinfilm.fresnelReflection(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f);
            Object m = Thinfilm.fresnelReflection(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "fresnelReflection");
            calls += 2;
        }
        { // fresnelTransmission
            Thinfilm.Complex d = Thinfilm.fresnelTransmission(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2);
            Thinfilm.ComplexF32 f = Thinfilm.fresnelTransmission(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f);
            Object m = Thinfilm.fresnelTransmission(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "fresnelTransmission");
            calls += 2;
        }
        { // interfaceReflectance
            double d = Thinfilm.interfaceReflectance(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2);
            float f = Thinfilm.interfaceReflectance(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f);
            Object m = Thinfilm.interfaceReflectance(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "interfaceReflectance");
            calls += 2;
        }
        { // interfaceTransmittance
            double d = Thinfilm.interfaceTransmittance(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2);
            float f = Thinfilm.interfaceTransmittance(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f);
            Object m = Thinfilm.interfaceTransmittance(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "interfaceTransmittance");
            calls += 2;
        }
        { // brewsterAngle
            double d = Thinfilm.brewsterAngle(1.5, 1.0);
            float f = Thinfilm.brewsterAngle(1.5f, 1.0f);
            Object m = Thinfilm.brewsterAngle(Measured.exact(1.5), Measured.exact(1.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "brewsterAngle");
            calls += 2;
        }
        { // criticalAngle
            double d = Thinfilm.criticalAngle(1.5, 1.0);
            float f = Thinfilm.criticalAngle(1.5f, 1.0f);
            Object m = Thinfilm.criticalAngle(Measured.exact(1.5), Measured.exact(1.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "criticalAngle");
            calls += 2;
        }
        { // refractionAngle
            double d = Thinfilm.refractionAngle(1.5, 1.0, 0.3);
            float f = Thinfilm.refractionAngle(1.5f, 1.0f, 0.3f);
            Object m = Thinfilm.refractionAngle(Measured.exact(1.5), Measured.exact(1.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "refractionAngle");
            calls += 2;
        }
        { // filmReflection
            Thinfilm.Complex d = Thinfilm.filmReflection(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), new Thinfilm.Complex(1.5, 0.1), 550.0, 0.3);
            Thinfilm.ComplexF32 f = Thinfilm.filmReflection(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), new Thinfilm.ComplexF32(1.5f, 0.1f), 550.0f, 0.3f);
            Object m = Thinfilm.filmReflection(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.1)), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmReflection");
            calls += 2;
        }
        { // filmTransmission
            Thinfilm.Complex d = Thinfilm.filmTransmission(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), new Thinfilm.Complex(1.5, 0.1), 550.0, 0.3);
            Thinfilm.ComplexF32 f = Thinfilm.filmTransmission(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), new Thinfilm.ComplexF32(1.5f, 0.1f), 550.0f, 0.3f);
            Object m = Thinfilm.filmTransmission(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.1)), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmTransmission");
            calls += 2;
        }
        { // filmReflectance
            double d = Thinfilm.filmReflectance(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), new Thinfilm.Complex(1.5, 0.1), 550.0, 0.3);
            float f = Thinfilm.filmReflectance(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), new Thinfilm.ComplexF32(1.5f, 0.1f), 550.0f, 0.3f);
            Object m = Thinfilm.filmReflectance(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.1)), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmReflectance");
            calls += 2;
        }
        { // filmTransmittance
            double d = Thinfilm.filmTransmittance(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), new Thinfilm.Complex(1.5, 0.1), 550.0, 0.3);
            float f = Thinfilm.filmTransmittance(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), new Thinfilm.ComplexF32(1.5f, 0.1f), 550.0f, 0.3f);
            Object m = Thinfilm.filmTransmittance(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.1)), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmTransmittance");
            calls += 2;
        }
        { // internalTransmittance
            double d = Thinfilm.internalTransmittance(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), 0.2, 550.0);
            float f = Thinfilm.internalTransmittance(new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), 0.2f, 550.0f);
            Object m = Thinfilm.internalTransmittance(MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), Measured.exact(0.2), Measured.exact(550.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "internalTransmittance");
            calls += 2;
        }
        { // cascadeReflectance
            double d = Thinfilm.cascadeReflectance(0.1, 0.8, 0.1, 0.8, 0.1, 0.9);
            float f = Thinfilm.cascadeReflectance(0.1f, 0.8f, 0.1f, 0.8f, 0.1f, 0.9f);
            Object m = Thinfilm.cascadeReflectance(Measured.exact(0.1), Measured.exact(0.8), Measured.exact(0.1), Measured.exact(0.8), Measured.exact(0.1), Measured.exact(0.9));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "cascadeReflectance");
            calls += 2;
        }
        { // cascadeTransmittance
            double d = Thinfilm.cascadeTransmittance(0.8, 0.1, 0.1, 0.8, 0.9);
            float f = Thinfilm.cascadeTransmittance(0.8f, 0.1f, 0.1f, 0.8f, 0.9f);
            Object m = Thinfilm.cascadeTransmittance(Measured.exact(0.8), Measured.exact(0.1), Measured.exact(0.1), Measured.exact(0.8), Measured.exact(0.9));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "cascadeTransmittance");
            calls += 2;
        }
        { // slabReflectance
            double d = Thinfilm.slabReflectance(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), 1.5, 550.0, 0.3);
            float f = Thinfilm.slabReflectance(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), 1.5f, 550.0f, 0.3f);
            Object m = Thinfilm.slabReflectance(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), Measured.exact(1.5), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "slabReflectance");
            calls += 2;
        }
        { // slabTransmittance
            double d = Thinfilm.slabTransmittance(Thinfilm.S, 1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), 1.5, 550.0, 0.3);
            float f = Thinfilm.slabTransmittance(Thinfilm.S, 1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), 1.5f, 550.0f, 0.3f);
            Object m = Thinfilm.slabTransmittance(Thinfilm.S, Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), Measured.exact(1.5), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "slabTransmittance");
            calls += 2;
        }
        { // pseudoDielectric
            Thinfilm.Complex d = Thinfilm.pseudoDielectric(new Thinfilm.Complex(0.3, 0.1), new Thinfilm.Complex(0.2, -0.1), 1.0, 0.3);
            Thinfilm.ComplexF32 f = Thinfilm.pseudoDielectric(new Thinfilm.ComplexF32(0.3f, 0.1f), new Thinfilm.ComplexF32(0.2f, -0.1f), 1.0f, 0.3f);
            Object m = Thinfilm.pseudoDielectric(MeasuredComplex.exact(new Thinfilm.Complex(0.3, 0.1)), MeasuredComplex.exact(new Thinfilm.Complex(0.2, -0.1)), Measured.exact(1.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "pseudoDielectric");
            calls += 2;
        }
        { // quarterWaveThickness
            double d = Thinfilm.quarterWaveThickness(1.5, 550.0, 0.2);
            float f = Thinfilm.quarterWaveThickness(1.5f, 550.0f, 0.2f);
            Object m = Thinfilm.quarterWaveThickness(Measured.exact(1.5), Measured.exact(550.0), Measured.exact(0.2));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "quarterWaveThickness");
            calls += 2;
        }
        { // braggReflectance
            double d = Thinfilm.braggReflectance(2.3, 1.45, 4, 1.0, 1.52);
            float f = Thinfilm.braggReflectance(2.3f, 1.45f, 4, 1.0f, 1.52f);
            Object m = Thinfilm.braggReflectance(Measured.exact(2.3), Measured.exact(1.45), 4, Measured.exact(1.0), Measured.exact(1.52));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "braggReflectance");
            calls += 2;
        }
        { // braggBandwidth
            double d = Thinfilm.braggBandwidth(2.3, 1.45);
            float f = Thinfilm.braggBandwidth(2.3f, 1.45f);
            Object m = Thinfilm.braggBandwidth(Measured.exact(2.3), Measured.exact(1.45));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "braggBandwidth");
            calls += 2;
        }
        { // ellipsometricAngles
            double[] d = Thinfilm.ellipsometricAngles(new Thinfilm.Complex(0.3, 0.1), new Thinfilm.Complex(0.2, -0.1));
            float[] f = Thinfilm.ellipsometricAngles(new Thinfilm.ComplexF32(0.3f, 0.1f), new Thinfilm.ComplexF32(0.2f, -0.1f));
            Object m = Thinfilm.ellipsometricAngles(MeasuredComplex.exact(new Thinfilm.Complex(0.3, 0.1)), MeasuredComplex.exact(new Thinfilm.Complex(0.2, -0.1)));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "ellipsometricAngles");
            calls += 2;
        }
        { // idealArIndex
            double d = Thinfilm.idealArIndex(1.0, 1.52);
            float f = Thinfilm.idealArIndex(1.0f, 1.52f);
            Object m = Thinfilm.idealArIndex(Measured.exact(1.0), Measured.exact(1.52));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "idealArIndex");
            calls += 2;
        }
        { // quarterWaveArReflectance
            double d = Thinfilm.quarterWaveArReflectance(1.0, 1.38, 1.52);
            float f = Thinfilm.quarterWaveArReflectance(1.0f, 1.38f, 1.52f);
            Object m = Thinfilm.quarterWaveArReflectance(Measured.exact(1.0), Measured.exact(1.38), Measured.exact(1.52));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "quarterWaveArReflectance");
            calls += 2;
        }
        { // vCoatThicknesses
            double[] d = Thinfilm.vCoatThicknesses(1.0, 1.2, 1.4, 1.52, 550.0);
            float[] f = Thinfilm.vCoatThicknesses(1.0f, 1.2f, 1.4f, 1.52f, 550.0f);
            Object m = Thinfilm.vCoatThicknesses(Measured.exact(1.0), Measured.exact(1.2), Measured.exact(1.4), Measured.exact(1.52), Measured.exact(550.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "vCoatThicknesses");
            calls += 2;
        }
        { // rhoFromAngles
            Thinfilm.Complex d = Thinfilm.rhoFromAngles(0.5, 1.0);
            Thinfilm.ComplexF32 f = Thinfilm.rhoFromAngles(0.5f, 1.0f);
            Object m = Thinfilm.rhoFromAngles(Measured.exact(0.5), Measured.exact(1.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "rhoFromAngles");
            calls += 2;
        }
        { // ellipsometricNsc
            double[] d = Thinfilm.ellipsometricNsc(0.5, 1.0);
            float[] f = Thinfilm.ellipsometricNsc(0.5f, 1.0f);
            Object m = Thinfilm.ellipsometricNsc(Measured.exact(0.5), Measured.exact(1.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "ellipsometricNsc");
            calls += 2;
        }
        { // pseudoDielectricFromAngles
            Thinfilm.Complex d = Thinfilm.pseudoDielectricFromAngles(0.5, 1.0, 1.0, 0.3);
            Thinfilm.ComplexF32 f = Thinfilm.pseudoDielectricFromAngles(0.5f, 1.0f, 1.0f, 0.3f);
            Object m = Thinfilm.pseudoDielectricFromAngles(Measured.exact(0.5), Measured.exact(1.0), Measured.exact(1.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "pseudoDielectricFromAngles");
            calls += 2;
        }
        { // tirPhaseShifts
            double[] d = Thinfilm.tirPhaseShifts(1.5, 1.0, 0.3);
            float[] f = Thinfilm.tirPhaseShifts(1.5f, 1.0f, 0.3f);
            Object m = Thinfilm.tirPhaseShifts(Measured.exact(1.5), Measured.exact(1.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "tirPhaseShifts");
            calls += 2;
        }
        { // tirPhaseDifference
            double d = Thinfilm.tirPhaseDifference(1.5, 1.0, 0.3);
            float f = Thinfilm.tirPhaseDifference(1.5f, 1.0f, 0.3f);
            Object m = Thinfilm.tirPhaseDifference(Measured.exact(1.5), Measured.exact(1.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "tirPhaseDifference");
            calls += 2;
        }
        { // penetrationDepth
            double d = Thinfilm.penetrationDepth(1.5, 1.0, 0.3, 550.0);
            float f = Thinfilm.penetrationDepth(1.5f, 1.0f, 0.3f, 550.0f);
            Object m = Thinfilm.penetrationDepth(Measured.exact(1.5), Measured.exact(1.0), Measured.exact(0.3), Measured.exact(550.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "penetrationDepth");
            calls += 2;
        }
        { // roughReflection
            Thinfilm.Complex d = Thinfilm.roughReflection(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2, 550.0, 2.0);
            Thinfilm.ComplexF32 f = Thinfilm.roughReflection(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f, 550.0f, 2.0f);
            Object m = Thinfilm.roughReflection(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2), Measured.exact(550.0), Measured.exact(2.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "roughReflection");
            calls += 2;
        }
        { // debyeWallerReflection
            Thinfilm.Complex d = Thinfilm.debyeWallerReflection(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2, 550.0, 2.0);
            Thinfilm.ComplexF32 f = Thinfilm.debyeWallerReflection(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f, 550.0f, 2.0f);
            Object m = Thinfilm.debyeWallerReflection(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2), Measured.exact(550.0), Measured.exact(2.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "debyeWallerReflection");
            calls += 2;
        }
        { // roughTransmission
            Thinfilm.Complex d = Thinfilm.roughTransmission(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2, 550.0, 2.0);
            Thinfilm.ComplexF32 f = Thinfilm.roughTransmission(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f, 550.0f, 2.0f);
            Object m = Thinfilm.roughTransmission(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2), Measured.exact(550.0), Measured.exact(2.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "roughTransmission");
            calls += 2;
        }
        { // roughInterfaceReflectance
            double d = Thinfilm.roughInterfaceReflectance(Thinfilm.S, new Thinfilm.Complex(1.5, 0.0), new Thinfilm.Complex(1.0, 0.0), 0.2, 550.0, 2.0);
            float f = Thinfilm.roughInterfaceReflectance(Thinfilm.S, new Thinfilm.ComplexF32(1.5f, 0.0f), new Thinfilm.ComplexF32(1.0f, 0.0f), 0.2f, 550.0f, 2.0f);
            Object m = Thinfilm.roughInterfaceReflectance(Thinfilm.S, MeasuredComplex.exact(new Thinfilm.Complex(1.5, 0.0)), MeasuredComplex.exact(new Thinfilm.Complex(1.0, 0.0)), Measured.exact(0.2), Measured.exact(550.0), Measured.exact(2.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "roughInterfaceReflectance");
            calls += 2;
        }
        { // filmPhaseThickness
            Thinfilm.Complex d = Thinfilm.filmPhaseThickness(1.0, new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0), 550.0, 0.3);
            Thinfilm.ComplexF32 f = Thinfilm.filmPhaseThickness(1.0f, new Thinfilm.LayerF32(new Thinfilm.ComplexF32(1.4f, 0.0f), 100.0f), 550.0f, 0.3f);
            Object m = Thinfilm.filmPhaseThickness(Measured.exact(1.0), MeasuredLayer.exact(new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0)), Measured.exact(550.0), Measured.exact(0.3));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmPhaseThickness");
            calls += 2;
        }
        { // filmExtremumWavelength
            double d = Thinfilm.filmExtremumWavelength(1.0, 1.4, 100.0, 0.3, 4.0);
            float f = Thinfilm.filmExtremumWavelength(1.0f, 1.4f, 100.0f, 0.3f, 4.0f);
            Object m = Thinfilm.filmExtremumWavelength(Measured.exact(1.0), Measured.exact(1.4), Measured.exact(100.0), Measured.exact(0.3), 4.0);
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmExtremumWavelength");
            calls += 2;
        }
        { // filmThicknessFromFringes
            double d = Thinfilm.filmThicknessFromFringes(1.0, 1.4, 0.3, 500.0, 600.0);
            float f = Thinfilm.filmThicknessFromFringes(1.0f, 1.4f, 0.3f, 500.0f, 600.0f);
            Object m = Thinfilm.filmThicknessFromFringes(Measured.exact(1.0), Measured.exact(1.4), Measured.exact(0.3), Measured.exact(500.0), Measured.exact(600.0));
            Object boxed = f;
            check(sameBits(d, m) && boxed != null, "filmThicknessFromFringes");
            calls += 2;
        }
        check(calls == 76, "calls " + calls);
        System.out.println("AmbiguityTest ok: " + 38 + " methods");
    }
}
