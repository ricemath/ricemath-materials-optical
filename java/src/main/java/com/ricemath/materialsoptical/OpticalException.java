package com.ricemath.materialsoptical;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A failure reported by the optical C library. Numeric presence bits match the C header. */
public final class OpticalException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** C error kinds, in ABI order. */
    public enum Kind {
        /** Success. */ OK,
        /** An argument violates its input rule. */ INVALID_INPUT,
        /** No finite value exists. */ NO_VALUE,
        /** A pointer is null. */ NULL_POINTER,
        /** The core caught a panic. */ PANIC,
        /** An unknown failure. */ UNKNOWN_ERROR
    }

    /** Error kind. */ public final Kind kind;
    /** Full encoded C error code. */ public final int code;
    /** Presence bits for the numeric fields. */ public final int set;
    /** Expected count, when bit 1 is set. */ public final long expected;
    /** Found count, when bit 2 is set. */ public final long found;
    /** Index, when bit 4 is set. */ public final long index;
    /** Expected value, when bit 8 is set. */ public final double expectedValue;
    /** Found value, when bit 16 is set. */ public final double foundValue;
    /** Core argument field name. */ public final String field;
    /** Core failure reason. */ public final String reason;

    private OpticalException(int code, MemorySegment detail) {
        super(kindOf(code) + ": " + detail.asSlice(48, 32).getString(0)
                + ": " + detail.asSlice(80, 128).getString(0));
        this.code = code;
        kind = kindOf(code);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.asSlice(48, 32).getString(0);
        reason = detail.asSlice(80, 128).getString(0);
    }

    static Kind kindOf(int code) {
        int kind = code & 255;
        return kind < Kind.values().length ? Kind.values()[kind] : Kind.UNKNOWN_ERROR;
    }

    static void check(int code, MemorySegment detail) {
        if (code != 0) throw new OpticalException(code, detail);
    }
}
