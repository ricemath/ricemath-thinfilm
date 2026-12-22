package com.ricemath.thinfilm;

/** Executable binding checks; no test framework is required. */
public final class BindingTest {
    private BindingTest() {}

    /** Run the checks.
     * @param args unused
     */
    public static void main(String[] args) throws Exception {
        if (Thinfilm.version().isBlank()) throw new AssertionError("empty version");
        double actual = Thinfilm.brewsterAngle(1.0, 1.5);
        if (Math.abs(actual - Math.atan2(1.5, 1.0)) > 1e-15) {
            throw new AssertionError("brewsterAngle");
        }
        System.out.println("Java smoke passed");
    }
}
