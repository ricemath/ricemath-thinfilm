package com.ricemath.thinfilm;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays tests/data/uncertain_reference.tsv through the Measured overloads. A row with a correlation
 * other than 0 is skipped: the Java overloads take independent inputs. */
public final class ReplayTest {
    private ReplayTest() {}

    private static double[] numbers(String text) {
        String[] part = text.split(";");
        double[] out = new double[part.length];
        for (int i = 0; i < part.length; i++) out[i] = Double.parseDouble(part[i]);
        return out;
    }

    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        for (String word : name.split("_")) {
            out.append(out.length() == 0 ? word : Character.toUpperCase(word.charAt(0)) + word.substring(1));
        }
        return out.toString();
    }

    private static boolean plainType(Class<?> type) {
        return type == int.class || type == long.class || type == double.class
                || type == Thinfilm.Complex.class || type == Thinfilm.Layer.class;
    }

    private static Method find(String name, boolean measured) {
        for (Method method : Thinfilm.class.getMethods()) {
            if (!method.getName().equals(name) || !Modifier.isStatic(method.getModifiers())) continue;
            boolean uncertain = method.getReturnType().getSimpleName().startsWith("UncertainResult");
            if (uncertain != measured) continue;
            boolean ok = true;
            for (Class<?> type : method.getParameterTypes()) ok &= measured || plainType(type);
            if (ok) return method;
        }
        throw new AssertionError("no method " + name);
    }

    private static boolean close(double a, double b, double tolerance) {
        return Math.abs(a - b) <= tolerance * (1.0 + Math.abs(b));
    }

    private static double component(Object plain, int index) {
        if (plain instanceof Double d) return d;
        if (plain instanceof double[] a) return a[index];
        Thinfilm.Complex c = (Thinfilm.Complex) plain;
        return index == 0 ? c.re() : c.im();
    }

    private static Object invoke(Method method, Object[] args) throws Exception {
        try {
            return method.invoke(null, args);
        } catch (InvocationTargetException error) {
            if (error.getCause() instanceof Exception e) throw e;
            throw error;
        }
    }

    public static void main(String[] args) throws Exception {
        List<String> rows = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (!line.startsWith("#") && !line.isBlank()) rows.add(line);
        }
        int replayed = 0;
        int skipped = 0;
        for (String row : rows) {
            String[] f = row.split("\t");
            if (Double.parseDouble(f[5]) != 0.0) {
                skipped++;
                continue;
            }
            String name = camel(f[0]);
            int component = Integer.parseInt(f[1]);
            int polarization = f[2].equals("P") ? Thinfilm.P : Thinfilm.S;
            double[] values = numbers(f[3]);
            double[] spread = numbers(f[4]);
            double[] gradient = numbers(f[6]);
            double expectedStd = Double.parseDouble(f[7]);
            Method plain = find(name, false);
            Method uncertain = find(name, true);
            Class<?>[] plainTypes = plain.getParameterTypes();
            Object[] plainArgs = new Object[plainTypes.length];
            Object[] measuredArgs = new Object[plainTypes.length];
            int at = 0;
            for (int i = 0; i < plainTypes.length; i++) {
                Class<?> type = plainTypes[i];
                if (type == int.class) {
                    plainArgs[i] = polarization;
                    measuredArgs[i] = polarization;
                } else if (type == long.class) {
                    plainArgs[i] = 4L; // the pair count of the reference run
                    measuredArgs[i] = 4L;
                } else if (type == double.class && i == plainTypes.length - 1 && name.equals("filmExtremumWavelength")) {
                    plainArgs[i] = 4.0; // the order of the reference run
                    measuredArgs[i] = 4.0;
                } else if (type == double.class) {
                    plainArgs[i] = values[at];
                    measuredArgs[i] = new Measured(values[at], spread[at]);
                    at++;
                } else if (type == Thinfilm.Complex.class) {
                    plainArgs[i] = new Thinfilm.Complex(values[at], values[at + 1]);
                    measuredArgs[i] = new MeasuredComplex(new Measured(values[at], spread[at]),
                            new Measured(values[at + 1], spread[at + 1]));
                    at += 2;
                } else {
                    Thinfilm.Complex index = new Thinfilm.Complex(values[at], values[at + 1]);
                    plainArgs[i] = new Thinfilm.Layer(index, values[at + 2]);
                    measuredArgs[i] = new MeasuredLayer(new MeasuredComplex(new Measured(values[at], spread[at]),
                            new Measured(values[at + 1], spread[at + 1])), new Measured(values[at + 2], spread[at + 2]));
                    at += 3;
                }
            }
            if (at != values.length) throw new AssertionError(f[0] + ": used " + at + " of " + values.length);
            Object result = invoke(uncertain, measuredArgs);
            UncertainResult one = result instanceof UncertainResult[] many ? many[component] : (UncertainResult) result;
            String what = f[0] + " " + f[1] + " " + f[2];
            long expectedBits = Double.doubleToRawLongBits(component(invoke(plain, plainArgs), component));
            if (Double.doubleToRawLongBits(one.value()) != expectedBits) throw new AssertionError(what + " value");
            if (!close(one.stdDev(), expectedStd, 1e-9)) throw new AssertionError(what + " stdDev " + one.stdDev());
            double[] g = one.gradient();
            if (g.length != gradient.length) throw new AssertionError(what + " gradient length");
            for (int i = 0; i < g.length; i++) {
                if (!close(g[i], gradient[i], 1e-9)) throw new AssertionError(what + " gradient " + i);
            }
            replayed++;
        }
        if (replayed < 70 || replayed + skipped != rows.size()) throw new AssertionError("replayed " + replayed);
        System.out.println("ReplayTest ok: " + replayed + " rows, " + skipped + " correlated rows skipped");
    }
}
