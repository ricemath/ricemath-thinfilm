package com.ricemath.thinfilm;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

/** A native calculation failure. Numeric presence is indicated by {@link #set()}.
 * Unsigned 64-bit fields retain their C bit patterns in Java longs.
 */
public final class ThinfilmException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error category decoded from the C status. */
    public enum Kind {
        /** No error. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No mathematical value. */ NO_VALUE,
        /** Required pointer was null. */ NULL_POINTER,
        /** Native panic was captured. */ PANIC,
        /** Unknown error. */ UNKNOWN_ERROR,
        /** A standard deviation was negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix was invalid. */ BAD_CORRELATION,
        /** An output is unavailable. */ UNAVAILABLE,
        /** Near-limit warning data; a note, never a C status. */ NEAR_LIMIT;

        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < NEAR_LIMIT.ordinal() ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** Copied native detail.
     * @serial Native detail code. */
    private final int code;
    /** Copied native detail.
     * @serial Native detail set. */
    private final int set;
    /** Copied native detail.
     * @serial Native detail expected. */
    private final long expected;
    /** Copied native detail.
     * @serial Native detail found. */
    private final long found;
    /** Copied native detail.
     * @serial Native detail index. */
    private final long index;
    /** Copied native detail.
     * @serial Native detail expectedValue. */
    private final double expectedValue;
    /** Copied native detail.
     * @serial Native detail foundValue. */
    private final double foundValue;
    /** Copied native detail.
     * @serial Native detail field. */
    private final String field;
    /** Copied native detail.
     * @serial Native detail reason. */
    private final String reason;

    ThinfilmException(int status, MemorySegment detail) {
        super(Kind.fromCode(status) + ": " + detail.getString(48) + ": " + detail.getString(80));
        code = status;
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    /** Build an error raised by the binding itself, with no native detail. */
    ThinfilmException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        code = kind.ordinal();
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    /** Error category.
     * @return decoded kind */
    public Kind kind() { return code >= 0 && code < Kind.values().length ? Kind.values()[code] : Kind.fromCode(code); }
    /** Encoded detail code, for diagnostics.
     * @return C detail code */
    public int code() { return code; }
    /** Optional-field presence bits: expected=1, found=2, index=4,
     * expectedValue=8, foundValue=16.
     * @return presence mask */
    public int set() { return set; }
    /** Expected integer.
     * @return unsigned C integer bits */
    public long expected() { return expected; }
    /** Found integer.
     * @return unsigned C integer bits */
    public long found() { return found; }
    /** Offending index.
     * @return unsigned C integer bits */
    public long index() { return index; }
    /** Expected real value.
     * @return expected value */
    public double expectedValue() { return expectedValue; }
    /** Found real value.
     * @return found value */
    public double foundValue() { return foundValue; }
    /** Core argument name.
     * @return field name */
    public String field() { return field; }
    /** Explanation from the core.
     * @return reason */
    public String reason() { return reason; }
}
