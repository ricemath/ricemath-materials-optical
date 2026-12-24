package com.ricemath.materialsoptical;

/**
 * A nominal number and its standard deviation in the same unit.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0) || Double.isInfinite(stdDev)) {
            throw new UncertaintyException(UncertaintyException.Kind.STD_DEV, "std_dev",
                    "std_dev must be finite and not negative", null);
        }
    }

    /**
     * Returns a measurement with zero standard deviation.
     *
     * @param value the exact value
     * @return the measurement
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
