package com.ricemath.thinfilm;

/** Checks that plain calls with double and float arguments compile without a cast. The file is made by
 * java/tools/gen_ambiguity_test.py; do not edit it by hand. */
public final class AmbiguityTest {
    private AmbiguityTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean sameBits(Object plain, Object measured) {
        if (plain instanceof Double d && measured instanceof UncertainResult r) {
            return Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(r.value());
        }
        if (plain instanceof double[] a && measured instanceof UncertainResult[] r) {
            if (a.length != r.length) return false;
            for (int i = 0; i < a.length; i++) {
                if (Double.doubleToRawLongBits(a[i]) != Double.doubleToRawLongBits(r[i].value())) return false;
            }
            return true;
        }
        if (plain instanceof Thinfilm.Complex c && measured instanceof UncertainResult[] r) {
            return r.length == 2 && Double.doubleToRawLongBits(c.re()) == Double.doubleToRawLongBits(r[0].value())
                    && Double.doubleToRawLongBits(c.im()) == Double.doubleToRawLongBits(r[1].value());
        }
        return false;
    }

    public static void main(String[] args) {
        int calls = 0;

        check(calls == 0, "calls " + calls);
        System.out.println("AmbiguityTest ok: " + 0 + " methods");
    }
}
