package com.ricemath.thinfilm;

import java.util.List;

/** One output of an uncertainty propagation. Reading an unavailable output throws.
 * @param value the output value
 * @param stdDev the output standard deviation
 * @param gradient derivatives of this output with respect to each input
 * @param warnings texts of the notes of this output; never null
 * @param available false when the output has no value
 * @param reason why the output is unavailable; empty when available
 */
public record UncertainResult(double value, double stdDev, double[] gradient, List<String> warnings,
        boolean available, String reason) {
    /** Copy the mutable parts. */
    public UncertainResult {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = warnings == null ? List.of() : List.copyOf(warnings);
        reason = reason == null ? "" : reason;
    }

    private void require(String field) {
        if (!available) throw new ThinfilmException(ThinfilmException.Kind.UNAVAILABLE, field, reason);
    }

    /** The output value.
     * @return value
     * @throws ThinfilmException when the output is unavailable
     */
    @Override public double value() { require("value"); return value; }
    /** The output standard deviation.
     * @return standard deviation
     * @throws ThinfilmException when the output is unavailable
     */
    @Override public double stdDev() { require("stdDev"); return stdDev; }
    /** The gradient row.
     * @return a copy of the derivatives by input
     * @throws ThinfilmException when the output is unavailable
     */
    @Override public double[] gradient() { require("gradient"); return gradient.clone(); }
    /** Test availability.
     * @return true when the output has a value
     */
    public boolean isAvailable() { return available; }

    @Override public String toString() {
        String head = available ? value + " +/- " + stdDev : "unavailable (" + reason + ")";
        return "UncertainResult[" + head + ", warnings=" + warnings + "]";
    }
}
