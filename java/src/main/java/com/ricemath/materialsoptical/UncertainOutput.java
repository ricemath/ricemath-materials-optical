package com.ricemath.materialsoptical;

import java.util.Arrays;
import java.util.Objects;

/** One output of a propagation: value, standard deviation, gradient and an availability state. */
public final class UncertainOutput {
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final Warning warning;
    private final String unavailableInput;

    UncertainOutput(double value, double stdDev, double[] gradient, Warning warning, String unavailableInput) {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient.clone();
        this.warning = warning;
        this.unavailableInput = unavailableInput;
    }

    /**
     * Tells whether the value, standard deviation and gradient can be read.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return unavailableInput == null;
    }

    private void require() {
        if (unavailableInput != null) {
            throw new UncertaintyException(UncertaintyException.Kind.UNAVAILABLE, unavailableInput,
                    "no finite single linear uncertainty", null);
        }
    }

    /**
     * Returns the nominal value.
     *
     * @return the value
     */
    public double value() {
        require();
        return value;
    }

    /**
     * Returns the propagated standard deviation.
     *
     * @return the standard deviation
     */
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * Returns the partial derivatives with respect to each input.
     *
     * @return a copy of the gradient
     */
    public double[] gradient() {
        require();
        return gradient.clone();
    }

    /**
     * Returns the warning of this output.
     *
     * @return the warning, or null
     */
    public Warning warning() {
        return warning;
    }

    @Override
    public String toString() {
        if (unavailableInput != null) return "unavailable (input " + unavailableInput + ")";
        String text = value + " +/- " + stdDev;
        return warning == null ? text : text + " (warning: " + warning + ")";
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof UncertainOutput o && Double.compare(value, o.value) == 0
                && Double.compare(stdDev, o.stdDev) == 0 && Arrays.equals(gradient, o.gradient)
                && Objects.equals(warning, o.warning) && Objects.equals(unavailableInput, o.unavailableInput);
    }

    @Override
    public int hashCode() {
        return Objects.hash(value, stdDev, Arrays.hashCode(gradient), warning, unavailableInput);
    }
}
