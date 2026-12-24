package com.ricemath.thinfilm;

/** A value with a standard deviation.
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation.
     * @throws ThinfilmException with kind BAD_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new ThinfilmException(ThinfilmException.Kind.BAD_STD_DEV, "stdDev",
                    "must be finite and not negative, found " + stdDev);
        }
    }

    /** A value known exactly.
     * @param x the value
     * @return a Measured with standard deviation 0
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
