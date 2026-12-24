package com.ricemath.thinfilm;

import java.util.Objects;

/** A complex value whose parts are measured.
 * @param re the real part
 * @param im the imaginary part
 */
public record MeasuredComplex(Measured re, Measured im) {
    /** Check the parts.
     * @throws NullPointerException when a part is null
     */
    public MeasuredComplex {
        Objects.requireNonNull(re, "re");
        Objects.requireNonNull(im, "im");
    }

    /** A complex value known exactly.
     * @param value the value
     * @return a MeasuredComplex with standard deviations 0
     */
    public static MeasuredComplex exact(Thinfilm.Complex value) {
        return new MeasuredComplex(Measured.exact(value.re()), Measured.exact(value.im()));
    }
}
