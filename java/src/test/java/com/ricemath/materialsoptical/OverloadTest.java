package com.ricemath.materialsoptical;

/** Given the Measured overloads of the plain methods, verifies value bits, exact inputs and errors. */
public final class OverloadTest {
    private OverloadTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void sameBits(double plain, PropagationResult result, int index, String name) {
        UncertainOutput out = result.output(index);
        check(out.isAvailable(), name + " available");
        check(Double.doubleToRawLongBits(out.value()) == Double.doubleToRawLongBits(plain), name + " bits");
        check(out.stdDev() == 0.0, name + " exact inputs give zero std_dev");
    }

    private static void scopedMethods() {
        Measured l = Measured.exact(1.3);
        sameBits(MaterialsOptical.photonEnergyEv(1.3), MaterialsOptical.photonEnergyEv(l), 0, "photonEnergyEv");
        sameBits(MaterialsOptical.wavelengthUm(1.3), MaterialsOptical.wavelengthUm(l), 0, "wavelengthUm");
        sameBits(MaterialsOptical.wavenumberPerCm(1.3), MaterialsOptical.wavenumberPerCm(l), 0, "wavenumberPerCm");
        sameBits(MaterialsOptical.frequencyThz(1.3), MaterialsOptical.frequencyThz(l), 0, "frequencyThz");
        sameBits(MaterialsOptical.wavelengthFromWavenumberUm(1.3),
                MaterialsOptical.wavelengthFromWavenumberUm(l), 0, "wavelengthFromWavenumberUm");
        sameBits(MaterialsOptical.wavelengthFromFrequencyUm(1.3),
                MaterialsOptical.wavelengthFromFrequencyUm(l), 0, "wavelengthFromFrequencyUm");
        sameBits(MaterialsOptical.absorptionCoefficient(0.1, 1.3),
                MaterialsOptical.absorptionCoefficient(Measured.exact(0.1), l), 0, "absorptionCoefficient");
        sameBits(MaterialsOptical.extinctionCoefficient(0.1, 1.3),
                MaterialsOptical.extinctionCoefficient(Measured.exact(0.1), l), 0, "extinctionCoefficient");
        MaterialsOptical.Complex eps = MaterialsOptical.permittivityFromNk(1.5, 0.1);
        PropagationResult perm = MaterialsOptical.permittivityFromNk(Measured.exact(1.5), Measured.exact(0.1));
        sameBits(eps.re(), perm, 0, "permittivityFromNk re");
        sameBits(eps.im(), perm, 1, "permittivityFromNk im");
        sameBits(MaterialsOptical.groupIndex(1.3, 1.5, 0.02),
                MaterialsOptical.groupIndex(l, Measured.exact(1.5), Measured.exact(0.02)), 0, "groupIndex");
        sameBits(MaterialsOptical.groupVelocityDispersion(1.3, 0.02),
                MaterialsOptical.groupVelocityDispersion(l, Measured.exact(0.02)), 0, "gvd");
        sameBits(MaterialsOptical.dispersionParameter(1.3, 0.02),
                MaterialsOptical.dispersionParameter(l, Measured.exact(0.02)), 0, "dispersionParameter");
        sameBits(MaterialsOptical.abbeNumber(1.5, 1.52, 1.51),
                MaterialsOptical.abbeNumber(Measured.exact(1.5), Measured.exact(1.52), Measured.exact(1.51)),
                0, "abbeNumber");
    }

    private static void errors() {
        PropagationResult m = MaterialsOptical.photonEnergyEv(new Measured(1.3, 0.1));
        check(m.output(0).stdDev() > 0.0, "positive std_dev");
        try {
            MaterialsOptical.photonEnergyEv(Measured.exact(-1.0));
            throw new AssertionError("expected an exception");
        } catch (UncertaintyException error) {
            check(error.input() != null, "input named");
        }
    }

    /**
     * Runs the scenarios.
     *
     * @param arguments unused
     */
    public static void main(String[] arguments) {
        scopedMethods();
        errors();
        System.out.println("OverloadTest passed");
    }
}
