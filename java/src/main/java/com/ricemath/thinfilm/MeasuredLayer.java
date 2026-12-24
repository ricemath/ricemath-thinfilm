package com.ricemath.thinfilm;

import java.util.Objects;

/** A layer whose index and thickness are measured.
 * @param index the complex refractive index
 * @param thickness the thickness
 */
public record MeasuredLayer(MeasuredComplex index, Measured thickness) {
    /** Check the parts.
     * @throws NullPointerException when a part is null
     */
    public MeasuredLayer {
        Objects.requireNonNull(index, "index");
        Objects.requireNonNull(thickness, "thickness");
    }

    /** A layer known exactly.
     * @param layer the layer
     * @return a MeasuredLayer with standard deviations 0
     */
    public static MeasuredLayer exact(Thinfilm.Layer layer) {
        return new MeasuredLayer(MeasuredComplex.exact(layer.index()), Measured.exact(layer.thickness()));
    }
}
