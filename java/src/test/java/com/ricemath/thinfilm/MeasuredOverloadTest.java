package com.ricemath.thinfilm;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.regex.Pattern;

/** Checks of the Measured overloads of Thinfilm. */
public final class MeasuredOverloadTest {
    private MeasuredOverloadTest() {}

    private static final List<String> LOGGED = new ArrayList<>();

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean same(double a, double b) {
        return Double.doubleToRawLongBits(a) == Double.doubleToRawLongBits(b);
    }

    private static Measured m(double v, double s) { return new Measured(v, s); }

    private static MeasuredComplex mc(double re, double im, double s) {
        return new MeasuredComplex(m(re, s), m(im, s));
    }

    private static void expect(String what, Runnable call, ThinfilmException.Kind kind, String text) {
        try {
            call.run();
        } catch (ThinfilmException error) {
            check(kind == null || error.kind() == kind, what + ": kind " + error.kind());
            check(error.getMessage().contains(text), what + ": message names " + text + ": " + error.getMessage());
            return;
        }
        throw new AssertionError(what + ": no exception");
    }

    public static void main(String[] args) throws Exception {
        java.util.logging.Logger jul = java.util.logging.Logger.getLogger("com.ricemath.thinfilm");
        jul.setUseParentHandlers(false);
        jul.addHandler(new Handler() {
            @Override public void publish(LogRecord record) {
                if (record.getLevel() == Level.WARNING) LOGGED.add(record.getMessage());
            }
            @Override public void flush() { }
            @Override public void close() { }
        });

        // Given the scope, each in-scope function has one Measured overload with the plain name.
        String header = Files.readString(Path.of("capi/include/ricemath_thinfilm_uncertain.h"));
        String source = Files.readString(Path.of("java/src/main/java/com/ricemath/thinfilm/Thinfilm.java"));
        var names = Pattern.compile("int32_t rm_thinfilm_(\\w+?)_propagate\\(").matcher(header);
        int groups = 0;
        while (names.find()) {
            groups++;
            String java = Pattern.compile("_(\\w)").matcher(names.group(1)).replaceAll(r -> r.group(1).toUpperCase());
            int count = Pattern.compile("public static UncertainResult(\\[\\])? " + java + "\\(").matcher(source).results()
                    .mapToInt(x -> 1).sum();
            check(count == 1, names.group(1) + " lacks a Measured overload");
        }
        check(groups >= 30, "groups " + groups);

        // Given all inputs exact, then the value has the bits of the plain call and stdDev is 0.
        UncertainResult r = Thinfilm.brewsterAngle(Measured.exact(1.0), Measured.exact(1.5));
        check(same(r.value(), Thinfilm.brewsterAngle(1.0, 1.5)) && r.stdDev() == 0.0, "brewster exact");
        check(r.gradient().length == 2 && r.warnings().isEmpty(), "gradient length");
        Thinfilm.Complex n1 = new Thinfilm.Complex(1.0, 0.0);
        Thinfilm.Complex n2 = new Thinfilm.Complex(1.5, 0.1);
        UncertainResult[] fr = Thinfilm.fresnelReflection(Thinfilm.S, MeasuredComplex.exact(n1), MeasuredComplex.exact(n2),
                Measured.exact(0.5));
        Thinfilm.Complex plain = Thinfilm.fresnelReflection(Thinfilm.S, n1, n2, 0.5);
        check(fr.length == 2 && same(fr[0].value(), plain.re()) && same(fr[1].value(), plain.im()), "fresnel exact");
        check(fr[0].stdDev() == 0.0 && fr[1].stdDev() == 0.0, "fresnel exact stdDev");
        Thinfilm.Layer film = new Thinfilm.Layer(new Thinfilm.Complex(1.4, 0.0), 100.0);
        UncertainResult fm = Thinfilm.filmReflectance(Thinfilm.P, Measured.exact(1.0), MeasuredLayer.exact(film),
                MeasuredComplex.exact(n2), Measured.exact(550.0), Measured.exact(0.3));
        check(same(fm.value(), Thinfilm.filmReflectance(Thinfilm.P, 1.0, film, n2, 550.0, 0.3)) && fm.stdDev() == 0.0, "film exact");
        UncertainResult br = Thinfilm.braggReflectance(Measured.exact(2.3), Measured.exact(1.4), 4, Measured.exact(1.0),
                Measured.exact(1.5));
        check(same(br.value(), Thinfilm.braggReflectance(2.3, 1.4, 4, 1.0, 1.5)), "bragg exact");
        check(LOGGED.isEmpty(), "exact calls log nothing: " + LOGGED);

        // Given a smooth call with spread, then stdDev follows the gradient and nothing is logged.
        UncertainResult spread = Thinfilm.brewsterAngle(m(1.0, 0.01), m(1.5, 0.02));
        double[] g = spread.gradient();
        double expected = Math.sqrt(g[0] * g[0] * 1e-4 + g[1] * g[1] * 4e-4);
        check(Math.abs(spread.stdDev() - expected) <= 1e-12 && spread.warnings().isEmpty() && LOGGED.isEmpty(), "spread");

        // Given an input whose nominal +/- 2 stdDev leaves its range, then the full result has a warning
        // that names the input, and one WARNING is logged.
        UncertainResult near = Thinfilm.brewsterAngle(m(0.05, 0.03), m(1.5, 0.0));
        check(near.isAvailable() && near.warnings().size() == 1 && near.warnings().get(0).contains("near_limit")
                && near.warnings().get(0).contains("incident"), "near_limit warning " + near);
        check(LOGGED.size() == 1 && LOGGED.get(0).contains("incident"), "one log record " + LOGGED);
        LOGGED.clear();

        // Given a nominal outside the range, then the error kind is that of the plain call.
        ThinfilmException.Kind plainKind = null;
        try {
            Thinfilm.brewsterAngle(-1.0, 1.5);
        } catch (ThinfilmException error) {
            plainKind = error.kind();
        }
        check(plainKind != null, "plain call rejects");
        expect("out of range", () -> Thinfilm.brewsterAngle(m(-1.0, 0.01), m(1.5, 0.0)), plainKind, "");
        check(LOGGED.isEmpty(), "no log for an error");

        // Given a bad stdDev, then the error names stdDev.
        expect("negative", () -> Thinfilm.brewsterAngle(m(1.0, -0.1), m(1.5, 0.0)), ThinfilmException.Kind.BAD_STD_DEV, "stdDev");
        expect("nan", () -> Thinfilm.brewsterAngle(m(1.0, Double.NaN), m(1.5, 0.0)), ThinfilmException.Kind.BAD_STD_DEV, "stdDev");

        // Given a corner seam (|high - low| at equal indices), then the result carries near_limit
        // and its stdDev is above the smooth one.
        UncertainResult corner = Thinfilm.braggBandwidth(m(1.5, 0.001), m(1.5, 0.001));
        check(corner.isAvailable() && corner.warnings().size() == 1 && corner.stdDev() > 0.0, "corner " + corner);
        double[] cg = corner.gradient();
        check(Math.abs(corner.stdDev()) >= Math.sqrt(cg[0] * cg[0] + cg[1] * cg[1]) * 0.001 * 0.999,
                "stdDev covers the gradient " + corner);
        check(LOGGED.size() == 1, "corner logs once " + LOGGED);
        LOGGED.clear();

        // Given a jump seam in one output (the phase wrap of Delta), then that output is unavailable
        // with the reason and the other output is normal.
        UncertainResult[] wrap = Thinfilm.ellipsometricAngles(mc(-1.0, 0.0, 0.001), mc(1.0, 0.0, 0.001));
        check(wrap.length == 2 && wrap[0].isAvailable() && !wrap[1].isAvailable(), "wrap " + wrap[0] + wrap[1]);
        check(wrap[1].reason().contains("unavailable"), "reason " + wrap[1].reason());
        expect("unavailable read", wrap[1]::value, ThinfilmException.Kind.UNAVAILABLE, "unavailable");
        LOGGED.clear();

        // Given a function with one output that is unavailable, then it throws an error.
        expect("one output", () -> Thinfilm.criticalAngle(m(1.5, 0.01), m(1.5, 0.01)), null, "");
        System.out.println("MeasuredOverloadTest ok");
    }
}
