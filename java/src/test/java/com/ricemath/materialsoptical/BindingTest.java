package com.ricemath.materialsoptical;

/** Plain Java binding checks. */
public final class BindingTest {
    private BindingTest() {}

    /** Runs the binding checks. @param args unused */
    public static void main(String[] args) {
        if (!MaterialsOptical.version().matches("[0-9]+\\.[0-9]+\\.[0-9]+")) {
            throw new AssertionError("version");
        }
        System.out.println("Java binding: ok");
    }
}
