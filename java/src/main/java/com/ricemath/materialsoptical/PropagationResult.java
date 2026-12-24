package com.ricemath.materialsoptical;

import java.util.ArrayList;
import java.util.List;

/** The outputs of one propagation call, with their warnings. */
public final class PropagationResult {
    private static final System.Logger LOGGER = System.getLogger("com.ricemath.materialsoptical");
    private final List<UncertainOutput> outputs;
    private final List<Warning> warnings;

    PropagationResult(String function, List<UncertainOutput> outputs) {
        this.outputs = List.copyOf(outputs);
        List<Warning> found = new ArrayList<>();
        for (UncertainOutput output : outputs) {
            if (output.warning() != null) found.add(output.warning());
        }
        this.warnings = List.copyOf(found);
        if (!warnings.isEmpty()) {
            LOGGER.log(System.Logger.Level.WARNING, function + ": " + warnings);
        }
    }

    /**
     * Returns the outputs in the C order (for example re then im).
     *
     * @return the outputs
     */
    public List<UncertainOutput> outputs() {
        return outputs;
    }

    /**
     * Returns one output.
     *
     * @param index the zero-based output position
     * @return the output
     */
    public UncertainOutput output(int index) {
        return outputs.get(index);
    }

    /**
     * Returns the warnings of all outputs.
     *
     * @return the warnings
     */
    public List<Warning> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < outputs.size(); i++) {
            if (i > 0) text.append("; ");
            text.append(outputs.get(i));
        }
        if (!warnings.isEmpty()) text.append(" [warnings: ").append(warnings).append(']');
        return text.toString();
    }
}
