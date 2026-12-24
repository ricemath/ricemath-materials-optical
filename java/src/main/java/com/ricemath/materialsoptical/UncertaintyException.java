package com.ricemath.materialsoptical;

/** A failure of the uncertainty interface; it names a kind, a reason and the affected input or output. */
public final class UncertaintyException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Failure kinds. */
    public enum Kind {
        /** A standard deviation is negative, infinite or NaN. */ STD_DEV,
        /** An argument violates its input rule. */ INVALID_INPUT,
        /** No finite value exists. */ NO_VALUE,
        /** An output has no finite single linear uncertainty. */ UNAVAILABLE,
        /** The library reported another failure. */ LIBRARY
    }

    /** Failure kind. */ private final Kind kind;
    /** Failure reason. */ private final String reason;
    /** Affected input or output name. */ private final String input;

    UncertaintyException(Kind kind, String input, String reason, Throwable cause) {
        super(kind + ": " + input + ": " + reason, cause);
        this.kind = kind;
        this.input = input;
        this.reason = reason;
    }

    /**
     * Returns the failure kind.
     *
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }

    /**
     * Returns the reason.
     *
     * @return the reason text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the affected input or output name.
     *
     * @return the name, or an empty text
     */
    public String input() {
        return input;
    }
}
