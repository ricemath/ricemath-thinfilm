package com.ricemath.thinfilm;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;

/** Checks of Measured, UncertainResult and the Propagate methods. */
public final class PropagateTest {
    private PropagateTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void rejects(double stdDev) {
        try {
            new Measured(1.0, stdDev);
        } catch (ThinfilmException error) {
            check(error.kind() == ThinfilmException.Kind.BAD_STD_DEV, "kind for " + stdDev);
            check(error.getMessage().contains("stdDev"), "message names stdDev: " + error.getMessage());
            return;
        }
        throw new AssertionError("no exception for " + stdDev);
    }

    public static void main(String[] args) throws Exception {
        // Given a bad stdDev, when the constructor runs, then it throws and names stdDev.
        rejects(-1.0);
        rejects(Double.POSITIVE_INFINITY);
        rejects(Double.NaN);
        // Given Measured.exact(x), then stdDev is 0 and value has the bits of x.
        double x = 0.1 + 0.2;
        Measured exact = Measured.exact(x);
        check(exact.stdDev() == 0.0 && Double.doubleToRawLongBits(exact.value()) == Double.doubleToRawLongBits(x), "exact");
        // Given an unavailable result, then value() throws with the reason and isAvailable() is false.
        UncertainResult gone = new UncertainResult(Double.NaN, Double.NaN, new double[2], List.of(), false, "phase wrap");
        check(!gone.isAvailable(), "isAvailable");
        try {
            gone.value();
            throw new AssertionError("value() did not throw");
        } catch (ThinfilmException error) {
            check(error.kind() == ThinfilmException.Kind.UNAVAILABLE && error.getMessage().contains("phase wrap"), "reason");
        }
        // Given warnings, then toString shows each one.
        UncertainResult warned = new UncertainResult(1, 0.5, new double[1], List.of("near limit A", "near limit B"), true, "");
        check(warned.toString().contains("near limit A") && warned.toString().contains("near limit B"), "toString");
        // Given the scope, each C _propagate export has one Java Propagate method.
        String header = Files.readString(Path.of("capi/include/ricemath_thinfilm_uncertain.h"));
        String source = Files.readString(Path.of("java/src/main/java/com/ricemath/thinfilm/Thinfilm.java"));
        var names = Pattern.compile("int32_t rm_thinfilm_(\\w+?)_propagate\\(").matcher(header);
        int groups = 0;
        while (names.find()) {
            groups++;
            String java = camel(names.group(1)) + "Propagate(";
            int count = source.split(Pattern.quote(" " + java), -1).length - 1;
            check(count == 2, names.group(1) + " has a double and a float Propagate method, found " + count);
            check(source.contains("Native.propagate(\"" + names.group(1) + "\""), names.group(1) + " call");
        }
        check(groups >= 30, "groups " + groups);
        // Given a null correlation, the result equals the identity result; all stdDev 0 gives stdDev 0.
        double[] values = {1.0, 1.5};
        double[] sigma = {0.01, 0.02};
        double[] identity = {1, 0, 0, 1};
        UncertainResult[] none = Thinfilm.brewsterAnglePropagate(values, sigma, null);
        UncertainResult[] ident = Thinfilm.brewsterAnglePropagate(values, sigma, identity);
        check(none.length == 1 && none[0].value() == ident[0].value() && none[0].stdDev() == ident[0].stdDev(), "identity");
        double[] g = none[0].gradient();
        double variance = g[0] * g[0] * sigma[0] * sigma[0] + g[1] * g[1] * sigma[1] * sigma[1];
        check(Math.abs(Math.sqrt(variance) - none[0].stdDev()) <= 1e-12 * Math.max(1.0, none[0].stdDev()), "variance formula");
        check(none[0].value() == Thinfilm.brewsterAngle(1.0, 1.5), "nominal bits");
        check(Thinfilm.brewsterAnglePropagate(values, new double[2], null)[0].stdDev() == 0.0, "exact");
        // A bad stdDev passes through to the binding exception.
        try {
            Thinfilm.brewsterAnglePropagate(values, new double[] {-1, 0}, null);
            throw new AssertionError("negative stdDev accepted");
        } catch (ThinfilmException error) {
            check(error.kind() == ThinfilmException.Kind.BAD_STD_DEV, "native bad std_dev");
        }
        // A lead argument works.
        check(Thinfilm.filmReflectancePropagate(Thinfilm.S, new double[] {1, 1.5, 0, 100, 2, 0, 500, 0.3},
                new double[8], null)[0].stdDev() == 0.0, "lead");
    }

    private static String camel(String text) {
        String[] parts = text.split("_");
        StringBuilder out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        return out.toString();
    }
}
