package com.ricemath.materialsoptical;

/**
 * A nonfatal qualification of a linear uncertainty estimate.
 *
 * @param kind the category, such as near_limit
 * @param input the affected input or seam quantity
 */
public record Warning(String kind, String input) {
    @Override
    public String toString() {
        return kind + ": " + input;
    }
}
