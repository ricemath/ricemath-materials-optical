package com.ricemath.materialsoptical;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Given the C propagation entry points, verifies the Java measured values and propagation binding. */
public final class UncertainTest {
    private UncertainTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static double[] d(double... values) {
        return values;
    }

    private static UncertaintyException failure(Runnable action) {
        try {
            action.run();
        } catch (UncertaintyException error) {
            return error;
        }
        throw new AssertionError("expected an UncertaintyException");
    }

    private static void measuredInputs() {
        Measured m = new Measured(1.5, 0.25);
        check(m.value() == 1.5 && m.stdDev() == 0.25, "measured fields");
        check(new Measured(2.0, 0.0).stdDev() == 0.0, "zero std_dev");
        Measured exact = Measured.exact(3.0);
        check(exact.value() == 3.0 && exact.stdDev() == 0.0, "exact");
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            UncertaintyException e = failure(() -> new Measured(1.0, bad));
            check(e.kind() == UncertaintyException.Kind.STD_DEV, "kind " + bad);
            check(e.reason().contains("std_dev"), "reason " + bad);
        }
        UncertaintyException e = failure(() -> MaterialsOpticalUncertain.photonEnergyEvPropagate(d(1.0), d(-1.0)));
        check(e.kind() == UncertaintyException.Kind.STD_DEV && e.input().equals("std_dev"), "C std_dev error");
    }

    private static void bindsC() {
        PropagationResult one = MaterialsOpticalUncertain.photonEnergyEvPropagate(d(1.0), d(0.1));
        double plain = MaterialsOptical.photonEnergyEv(1.0);
        UncertainOutput out = one.output(0);
        check(out.isAvailable() && out.value() == plain, "value equals the plain function");
        check(Math.abs(out.stdDev() - 0.1 * Math.abs(out.gradient()[0])) < 1e-15, "std_dev from gradient");
        check(Math.abs(out.gradient()[0] + plain) < 1e-12, "gradient is -E/lambda");
        check(one.warnings().isEmpty(), "no warning");
        // Identity correlation is used when the matrix is omitted.
        double[] value = d(1.5, 0.1);
        double[] spread = d(0.1, 0.01);
        PropagationResult without = MaterialsOpticalUncertain.permittivityFromNkPropagate(value, spread);
        PropagationResult identity = MaterialsOpticalUncertain.permittivityFromNkPropagate(value, spread,
                d(1, 0, 0, 1));
        PropagationResult correlated = MaterialsOpticalUncertain.permittivityFromNkPropagate(value, spread,
                d(1, 0.5, 0.5, 1));
        check(without.outputs().size() == 2, "complex output count");
        check(without.output(0).equals(identity.output(0)) && without.output(1).equals(identity.output(1)),
                "omitted matrix equals identity");
        check(without.output(1).stdDev() != correlated.output(1).stdDev(), "correlation changes std_dev");
        check(correlated.output(0).gradient()[1] == -0.2, "gradient entry");
        MaterialsOptical.Material material = MaterialsOptical.material(0);
        PropagationResult index = MaterialsOpticalUncertain.refractiveIndexPropagate(material, d(0.6), d(0.01));
        check(index.output(0).value() == MaterialsOptical.refractiveIndex(material, 0.6), "refractive index");
        UncertaintyException size = failure(() -> MaterialsOpticalUncertain.photonEnergyEvPropagate(d(1.0, 2.0),
                d(0.1, 0.1)));
        check(size.kind() == UncertaintyException.Kind.INVALID_INPUT, "wrong length");
        UncertaintyException range = failure(() -> MaterialsOpticalUncertain.photonEnergyEvPropagate(d(0.0), d(0.1)));
        check(range.kind() == UncertaintyException.Kind.INVALID_INPUT && range.input().equals("lambda_um")
                && range.reason().contains("greater than 0"), "C reason kept");
    }

    private static void availability() {
        PropagationResult result = MaterialsOpticalUncertain.conradyDerivativesPropagate(
                d(1e-80, 1.5, 0.01, 0.0), d(1e-83, 0.0, 0.0, 0.0));
        check(result.outputs().size() == 3, "three outputs");
        check(result.output(0).isAvailable() && !result.output(1).isAvailable(), "available outputs " + result);
        check(Double.isFinite(result.output(0).value()), "available output stays readable");
        UncertainOutput lost = result.output(2);
        check(!lost.isAvailable(), "unavailable output");
        UncertaintyException e = failure(lost::value);
        check(failure(result.output(1)::value).input().equals("c"), "second unavailable names c");
        check(e.kind() == UncertaintyException.Kind.UNAVAILABLE && e.input().equals("lambda")
                && e.reason().contains("no finite"), "unavailable error");
        check(failure(lost::stdDev).kind() == UncertaintyException.Kind.UNAVAILABLE, "std_dev access");
        check(failure(lost::gradient).kind() == UncertaintyException.Kind.UNAVAILABLE, "gradient access");
        check(e.getMessage().contains("lambda") && e.getMessage().contains("no finite"), "message");
    }

    private static void warnings() {
        Logger logger = Logger.getLogger("com.ricemath.materialsoptical");
        List<LogRecord> records = new ArrayList<>();
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord record) {
                records.add(record);
            }

            @Override
            public void flush() {}

            @Override
            public void close() {}
        };
        logger.addHandler(handler);
        try {
            PropagationResult quiet = MaterialsOpticalUncertain.photonEnergyEvPropagate(d(1.0), d(0.1));
            check(records.isEmpty() && quiet.warnings().isEmpty(), "no log without a warning");
            PropagationResult near = MaterialsOpticalUncertain.photonEnergyEvPropagate(d(0.1), d(0.1));
            check(near.warnings().equals(List.of(new Warning("near_limit", "lambda_um"))), "warnings()");
            check(near.toString().contains("near_limit: lambda_um"), "toString");
            check(records.size() == 1, "one log record, found " + records.size());
            check(records.get(0).getLevel() == java.util.logging.Level.WARNING, "WARNING level");
            check(records.get(0).getMessage().contains("near_limit: lambda_um"), "log text");
            MaterialsOptical.Material material = MaterialsOptical.material(0);
            PropagationResult edge = MaterialsOpticalUncertain.refractiveIndexPropagate(material,
                    d(material.minWavelengthUm() + 0.01), d(0.01));
            check(edge.warnings().size() == 1 && records.size() == 2, "seam warning logs once");
        } finally {
            logger.removeHandler(handler);
        }
    }

    /**
     * Runs the checks.
     *
     * @param arguments unused
     */
    public static void main(String[] arguments) {
        measuredInputs();
        bindsC();
        availability();
        warnings();
        System.out.println("UncertainTest passed");
    }
}
