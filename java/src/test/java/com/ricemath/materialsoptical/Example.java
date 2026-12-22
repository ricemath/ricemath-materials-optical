package com.ricemath.materialsoptical;

import java.util.Locale;

/** The complete example on the Java user page. */
public final class Example {
    private Example() {}

    /** Prints an index and an error.
     * @param args unused
     */
    public static void main(String[] args) {
        var silica = MaterialsOptical.find("fused_silica");
        System.out.printf(Locale.ROOT, "n(0.5876 um) = %.6f%n",
                MaterialsOptical.refractiveIndex(silica, 0.5876));
        try {
            MaterialsOptical.photonEnergyEv(-1.0);
        } catch (OpticalException error) {
            System.out.println(error.kind + ": " + error.field + ": " + error.reason);
        }
    }
}
