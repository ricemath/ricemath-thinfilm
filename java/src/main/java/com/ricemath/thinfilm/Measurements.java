package com.ricemath.thinfilm;

import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** Support for the Measured overloads of Thinfilm. */
final class Measurements {
    private static final System.Logger LOG = System.getLogger("com.ricemath.thinfilm");

    private Measurements() {}

    private static void add(List<Measured> values, List<String> names, String name, Object argument) {
        Objects.requireNonNull(argument, name);
        if (argument instanceof Measured m) {
            values.add(m);
            names.add(name);
        } else if (argument instanceof MeasuredComplex c) {
            add(values, names, name + ".re", c.re());
            add(values, names, name + ".im", c.im());
        } else if (argument instanceof MeasuredLayer l) {
            add(values, names, name + ".index", l.index());
            add(values, names, name + ".thickness", l.thickness());
        } else {
            throw new IllegalArgumentException(name + " has an unsupported type");
        }
    }

    /** Run one propagation for a Measured overload.
     * @param base the C function name without the suffix
     * @param lead "", "P", "U" or "T"
     * @param leadValue the exact lead argument, or null
     * @param outputs the number of outputs
     * @param labels names of the plain parameters that are measured, in order
     * @param arguments the measured arguments, in the order of labels
     * @return one result per output
     * @throws ThinfilmException when the C function fails or no output is available
     */
    static UncertainResult[] run(String base, String lead, Object leadValue, int outputs, String[] labels,
            Object... arguments) {
        List<Measured> flat = new ArrayList<>();
        List<String> names = new ArrayList<>();
        for (int i = 0; i < labels.length; i++) add(flat, names, labels[i], arguments[i]);
        double[] values = new double[flat.size()];
        double[] sigmas = new double[flat.size()];
        for (int i = 0; i < values.length; i++) {
            values[i] = flat.get(i).value();
            sigmas[i] = flat.get(i).stdDev();
        }
        UncertainResult[] results = Native.propagate(base, false, lead, leadValue, values, sigmas, null, outputs,
                names.toArray(new String[0]));
        List<String> logged = new ArrayList<>();
        String firstReason = "";
        boolean anyAvailable = false;
        for (UncertainResult r : results) {
            for (String w : r.warnings()) if (!logged.contains(w)) logged.add(w);
            if (r.isAvailable()) anyAvailable = true;
            else if (firstReason.isEmpty()) firstReason = r.reason();
        }
        if (!anyAvailable) {
            throw new ThinfilmException(ThinfilmException.Kind.UNAVAILABLE, base, firstReason);
        }
        if (!logged.isEmpty()) {
            LOG.log(System.Logger.Level.WARNING, base + ": " + String.join("; ", logged));
        }
        return results;
    }

    /** Run a propagation with one output.
     * @param base the C function name without the suffix
     * @param lead "", "P", "U" or "T"
     * @param leadValue the exact lead argument, or null
     * @param labels names of the plain parameters that are measured, in order
     * @param arguments the measured arguments, in the order of labels
     * @return the only result
     * @throws ThinfilmException when the C function fails or the output is unavailable
     */
    static UncertainResult one(String base, String lead, Object leadValue, String[] labels, Object... arguments) {
        return run(base, lead, leadValue, 1, labels, arguments)[0];
    }
}
