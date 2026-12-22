package com.ricemath.thinfilm;

/** Example printed on the Java user page. */
public final class Example {
    private Example() {}

    /** Print a glass-interface reflectance and a handled error.
     * @param args unused
     */
    public static void main(String[] args) {
        double reflected = Thinfilm.interfaceReflectance(Thinfilm.S,
                new Thinfilm.Complex(1.0, 0.0), new Thinfilm.Complex(1.5, 0.0), 0.0);
        System.out.printf(java.util.Locale.ROOT, "Reflectance: %.6f%n", reflected);
        try {
            Thinfilm.brewsterAngle(-1.0, 1.5);
        } catch (ThinfilmException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
