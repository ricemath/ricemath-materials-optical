package com.ricemath.materialsoptical;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

/** Given tests/data/uncertain_reference.tsv, replays the independent-input rows of the scalar methods. */
public final class ReplayTest {
    private ReplayTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void close(double expected, double actual, double tolerance, String name) {
        double limit = Math.max(1e-13, tolerance * Math.abs(expected));
        check(Math.abs(expected - actual) <= limit, name + ": expected " + expected + " got " + actual);
    }

    private static PropagationResult call(String function, Measured[] m) {
        return switch (function) {
            case "photon_energy_ev_u" -> MaterialsOptical.photonEnergyEv(m[0]);
            case "wavelength_um_u" -> MaterialsOptical.wavelengthUm(m[0]);
            case "wavenumber_per_cm_u" -> MaterialsOptical.wavenumberPerCm(m[0]);
            case "frequency_thz_u" -> MaterialsOptical.frequencyThz(m[0]);
            case "absorption_coefficient_u" -> MaterialsOptical.absorptionCoefficient(m[0], m[1]);
            case "extinction_coefficient_u" -> MaterialsOptical.extinctionCoefficient(m[0], m[1]);
            case "permittivity_from_nk_u" -> MaterialsOptical.permittivityFromNk(m[0], m[1]);
            case "nk_from_permittivity_u" -> MaterialsOptical.nkFromPermittivity(m[0], m[1]);
            case "group_index_u" -> MaterialsOptical.groupIndex(m[0], m[1], m[2]);
            case "abbe_number_u" -> MaterialsOptical.abbeNumber(m[0], m[1], m[2]);
            default -> null;
        };
    }

    /**
     * Replays the table.
     *
     * @param arguments the path of the reference table
     * @throws IOException when the table cannot be read
     */
    public static void main(String[] arguments) throws IOException {
        int replayed = 0;
        for (String line : Files.readAllLines(Path.of(arguments[0]))) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] f = line.split("\t");
            if (!f[1].equals("0")) continue;
            String[] args = f[2].split(",");
            String[] sd = f[3].split(",");
            Measured[] m = new Measured[args.length];
            for (int i = 0; i < m.length; i++) {
                m[i] = new Measured(Double.parseDouble(args[i]), Double.parseDouble(sd[i]));
            }
            PropagationResult result = call(f[0], m);
            if (result == null) continue;
            UncertainOutput out = result.output(Integer.parseInt(f[4]));
            double tol = Double.parseDouble(f[8]);
            check(out.isAvailable(), f[0] + " available");
            close(Double.parseDouble(f[5]), out.value(), tol, f[0] + " value");
            close(Double.parseDouble(f[7]), out.stdDev(), tol, f[0] + " stdDev");
            String[] gradient = f[6].split(",");
            check(out.gradient().length == gradient.length, f[0] + " gradient length");
            for (int i = 0; i < gradient.length; i++) {
                close(Double.parseDouble(gradient[i]), out.gradient()[i], tol, f[0] + " gradient " + i);
            }
            replayed++;
        }
        check(replayed >= 10, "rows replayed: " + replayed);
        System.out.println("ReplayTest passed " + replayed);
    }
}
