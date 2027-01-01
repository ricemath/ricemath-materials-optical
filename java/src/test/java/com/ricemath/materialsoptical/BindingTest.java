package com.ricemath.materialsoptical;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Given the C header and repository data, verifies coverage, replay, errors and threads. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String name) {
        String[] words = name.split("_");
        StringBuilder result = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            result.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return result.toString();
    }

    private static String methodName(String name, boolean single) {
        return camel(name) + (single && List.of("parse_formula", "parse_tabulated", "material", "find").contains(name) ? "F32" : "");
    }

    private static Method method(String name, boolean single) {
        for (Method method : MaterialsOptical.class.getDeclaredMethods()) {
            if (!method.getName().equals(methodName(name, single)) || Arrays.asList(method.getParameterTypes()).contains(Measured.class)) continue;
            Class<?>[] types = method.getParameterTypes();
            boolean isSingle = Arrays.stream(types).anyMatch(t -> t == float.class || t == float[].class || t == MaterialsOptical.Complex32.class);
            if (isSingle == single || List.of("material", "find", "parse_formula", "parse_tabulated").contains(name)) return method;
        }
        throw new AssertionError("No Java method: " + name + " single=" + single);
    }

    private static boolean deferredNumberForm(String name, String header, String exceptions) {
        for (String ending : List.of("_ratio", "_i64")) {
            if (name.endsWith(ending)) {
                String base = name.substring(0, name.length() - ending.length());
                return header.contains("rm_materialsoptical_" + base + "(")
                        && exceptions.contains("| java | *" + ending
                                + " | the forms of this language come with its own task |");
            }
        }
        return false;
    }

    private static void numberFormExceptions() {
        String header = "rm_materialsoptical_conrady(";
        String exceptions = "| java | *_ratio | the forms of this language come with its own task |\n"
                + "| java | *_i64 | the forms of this language come with its own task |";
        for (String ending : List.of("_ratio", "_i64")) {
            check(deferredNumberForm("conrady" + ending, header, exceptions), "Documented number form: " + ending);
            check(!deferredNumberForm("unknown" + ending, header, exceptions), "Number form needs a plain C export");
            check(!deferredNumberForm("conrady" + ending, header, ""), "Number form needs a documented reason");
            check(!deferredNumberForm("conrady" + ending, header, exceptions.replace("java", "go")),
                    "Number form needs a Java exception");
        }
        check(!deferredNumberForm("conrady", header, exceptions), "Plain functions still need coverage");
        check(!deferredNumberForm("conrady_f32", header, exceptions), "Float functions still need coverage");
        check(!deferredNumberForm("conrady_u", header, exceptions), "Measured functions still need coverage");
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_materialsoptical.h"));
        String page = Files.readString(Path.of("java/README.md"));
        String exceptions = Files.readString(Path.of("docs/language-coverage.md"));
        check(page.contains("## Example") && page.contains("```java") && page.contains("```text")
                && page.contains("catch (OpticalException error)"), "Complete page example");
        var matcher = Pattern.compile("rm_materialsoptical_([a-z0-9_]+)\\(").matcher(header);
        int count = 0;
        int deferred = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (deferredNumberForm(name, header, exceptions)) {
                deferred++;
                continue;
            }
            check(page.contains("`rm_materialsoptical_" + name + "`"), "Undocumented C export: " + name);
            if (List.of("error_kind", "error_kind_name", "version").contains(name)) {
                check(Arrays.stream(MaterialsOptical.class.getMethods()).anyMatch(m -> m.getName().equals(camel(name))), name);
            } else {
                method(name.replaceFirst("_f32$", ""), name.endsWith("_f32"));
            }
            count++;
        }
        check(count > 90, "Header coverage unexpectedly small");
        System.out.println("Java coverage: " + count + " C functions; " + deferred + " documented number forms deferred");
    }

    private static double[] numbers(String text) {
        if (text.equals("-")) return new double[0];
        return Arrays.stream(text.split(",")).mapToDouble(v -> Double.parseDouble(v.replace("nan", "NaN").replace("-inf", "-Infinity").replace("inf", "Infinity"))).toArray();
    }

    private static Object invoke(Method method, Object[] args) throws Exception {
        try {
            return method.invoke(null, args);
        } catch (InvocationTargetException error) {
            if (error.getCause() instanceof Exception cause) throw cause;
            throw error;
        }
    }

    private static Object numericCall(String name, double[] values, boolean single) throws Exception {
        Method method = method(name, single);
        if (name.equals("evaluate")) {
            double[] reordered = new double[values.length];
            reordered[0] = values[0];
            System.arraycopy(values, 2, reordered, 1, values.length - 2);
            reordered[values.length - 1] = values[1];
            values = reordered;
        }
        Object[] args = new Object[method.getParameterCount()];
        Class<?>[] types = method.getParameterTypes();
        int cursor = 0;
        for (int i = 0; i < args.length; i++) {
            Class<?> type = types[i];
            if (type == double[].class || type == float[].class) {
                int end = values.length - (args.length - i - 1);
                double[] tail = Arrays.copyOfRange(values, cursor, end);
                // Match the existing Rust Brendel-Bormann adapter's retained-strength layout.
                if (name.equals("brendel_bormann") && values.length == 9) {
                    tail = Arrays.copyOfRange(values, 5, end);
                }
                // Match the Rust adapter for the fixture with a partial invalid oscillator row.
                if (name.equals("drude_lorentz") && tail.length % 3 != 0) {
                    tail = Arrays.copyOf(tail, ((tail.length + 2) / 3) * 3);
                }
                if (single) {
                    float[] array = new float[tail.length];
                    for (int j = 0; j < tail.length; j++) array[j] = (float) tail[j];
                    args[i] = array;
                } else args[i] = tail;
                cursor = end;
            } else if (type == MaterialsOptical.Material.class) {
                args[i] = MaterialsOptical.material((long) values[cursor++]);
            } else if (type == MaterialsOptical.Complex.class) {
                args[i] = new MaterialsOptical.Complex(values[cursor++], values[cursor++]);
            } else if (type == MaterialsOptical.Complex32.class) {
                args[i] = new MaterialsOptical.Complex32((float) values[cursor++], (float) values[cursor++]);
            } else if (type == int.class) args[i] = (int) values[cursor++];
            else if (single) args[i] = Float.valueOf((float) values[cursor++]);
            else args[i] = Double.valueOf(values[cursor++]);
        }
        return invoke(method, args);
    }

    private static double[] result(Object value) {
        if (value instanceof Number number) return new double[] {number.doubleValue()};
        if (value instanceof MaterialsOptical.Complex c) return new double[] {c.re(), c.im()};
        if (value instanceof MaterialsOptical.Complex32 c) return new double[] {c.re(), c.im()};
        if (value instanceof MaterialsOptical.Derivatives d) return new double[] {d.n(), d.dn(), d.d2n()};
        if (value instanceof MaterialsOptical.Derivatives32 d) return new double[] {d.n(), d.dn(), d.d2n()};
        throw new AssertionError("Unexpected result " + value);
    }

    private static void error(OpticalException error, String expected) {
        String[] parts = expected.split(":", 2);
        OpticalException.Kind kind = parts[0].equals("NoValue") ? OpticalException.Kind.NO_VALUE : OpticalException.Kind.INVALID_INPUT;
        check(error.kind == kind, expected + " got " + error);
        if (parts.length == 2) check(error.field.equals(parts[1]), expected + " got " + error);
        check(error.getMessage().contains(error.kind.name()), "Error message lacks kind");
        check(error.code != 0 && error.reason != null, "Error detail missing");
    }

    private static void replay(boolean single) throws Exception {
        int count = 0;
        Map<String, double[]> previous = new HashMap<>();
        String file = single ? "values_f32.tsv" : "values.tsv";
        for (String line : Files.readAllLines(Path.of("tests/fixtures", file))) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue;
            String[] fields = line.split("\t", -1);
            try {
                double[] actual = result(numericCall(fields[0], numbers(fields[1]), single));
                check(fields[2].equals("-"), "Expected error: " + line);
                double[] oracle = numbers(fields[3]), scale = numbers(fields[4]), x = numbers(fields[6]);
                double k = Double.parseDouble(fields[5]);
                check(actual.length == oracle.length, "Result arity");
                double firstBound = 0;
                for (int i = 0; i < actual.length; i++) {
                    double bound = k * ((single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52)) * scale[i]
                            + (single ? Float.MIN_NORMAL : Double.MIN_NORMAL));
                    check(Double.isFinite(actual[i]) && Math.abs(actual[i] - oracle[i]) <= bound, file + ": " + line + " actual=" + Arrays.toString(actual));
                    if (x.length > 0) check(Math.abs(actual[i] - x[i]) <= bound + Math.abs(x[i] - oracle[i]), "Route X " + line);
                    if (i == 0) firstBound = bound;
                }
                if (!fields[7].equals("-")) {
                    String key = fields[0] + ":" + fields[8];
                    double[] before = previous.put(key, new double[] {actual[0], firstBound});
                    if (before != null) {
                        double change = actual[0] - before[0];
                        check((fields[7].equals("up") ? -change : change) <= 2 * Math.max(firstBound, before[1]), "Monotonicity " + line);
                    }
                }
            } catch (OpticalException failure) {
                check(!fields[2].equals("-"), "Unexpected " + failure + " in " + line);
                error(failure, fields[2]);
            }
            count++;
        }
        check(count > 100, "Replay too small");
        System.out.println("Java " + file + ": " + count + " rows");
    }

    private static String unescape(String text) {
        StringBuilder value = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '\\') {
                c = text.charAt(++i);
                c = switch (c) { case 'n' -> '\n'; case 't' -> '\t'; case 'r' -> '\r'; default -> c; };
            }
            value.append(c);
        }
        return value.toString();
    }

    private static String hex(double... values) {
        List<String> parts = new ArrayList<>();
        for (double value : values) parts.add(String.format(java.util.Locale.ROOT, "%016x", Double.doubleToRawLongBits(value)));
        return String.join(",", parts);
    }

    private static void exactReplay() throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/exact.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue;
            String[] f = line.split("\t", -1);
            try {
                String actual;
                switch (f[0]) {
                    case "parse_formula" -> {
                        var entry = MaterialsOptical.parseFormula(unescape(f[1]));
                        actual = entry.formula() + "|" + entry.count() + "|" + hex(entry.minWavelengthUm(), entry.maxWavelengthUm()) + "|" + hex(entry.coefficients()) + "|" + entry.references();
                    }
                    case "parse_tabulated" -> {
                        int split = f[1].indexOf(',');
                        int capacity = Integer.parseInt(f[1].substring(0, split));
                        double[] rows = MaterialsOptical.parseTabulated(unescape(f[1].substring(split + 1)), capacity);
                        actual = rows.length / 3 + "|" + hex(rows);
                    }
                    case "material" -> {
                        var material = MaterialsOptical.material(Long.parseUnsignedLong(f[1]));
                        actual = material == null ? "none" : material.name() + "|" + material.formula() + "|" + hex(material.coefficients()) + "|" + hex(material.minWavelengthUm(), material.maxWavelengthUm()) + "|" + material.references();
                    }
                    case "find" -> {
                        var material = MaterialsOptical.find(unescape(f[1]));
                        actual = "none";
                        if (material != null) {
                            for (int i = 0; i < 13; i++) if (MaterialsOptical.material(i).name().equals(material.name())) actual = Integer.toString(i);
                        }
                    }
                    default -> throw new AssertionError(f[0]);
                }
                check(f[2].equals("-"), "Expected exact error " + line);
                check(actual.equals(unescape(f[3])), "Exact mismatch " + f[0] + ": " + actual + " expected " + f[3]);
            } catch (OpticalException failure) {
                check(!f[2].equals("-"), "Unexpected exact error " + failure);
                error(failure, f[2]);
            }
            count++;
        }
        System.out.println("Java exact.tsv: " + count + " rows");
    }

    private static void detailsAndShapes() {
        try {
            MaterialsOptical.photonEnergyEv(-1.0);
            throw new AssertionError("Expected exception");
        } catch (OpticalException error) {
            check(error.kind == OpticalException.Kind.INVALID_INPUT, "Error kind");
            check(error.field.equals("lambda_um") && error.reason.equals("must be finite and greater than 0"), "Error text");
            check(error.set == 0 && error.expected == 0 && error.found == 0 && error.index == 0
                    && error.expectedValue == 0 && error.foundValue == 0, "Unused error fields");
        }
        try {
            MaterialsOptical.herzberger(0.5, new double[5]);
            throw new AssertionError("Short fixed array accepted");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("6"), "Fixed array message");
        }
        try {
            MaterialsOptical.lorentz(1.0, 1.0, new double[2]);
            throw new AssertionError("Partial row accepted");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("3"), "Row message");
        }
        check(MaterialsOptical.lorentz(1.0, 1.0, new double[0]).re() == 1.0, "Empty slice");
        var material = MaterialsOptical.material(0);
        var singleMaterial = MaterialsOptical.materialF32(0);
        check(Arrays.equals(material.coefficients(), singleMaterial.coefficients()), "f32 material coefficients");
        check(MaterialsOptical.findF32(material.name()).name().equals(material.name()), "f32 find");
        double[] coefficients = material.coefficients();
        double first = coefficients[0];
        coefficients[0] = first + 1;
        check(material.coefficients()[0] == first, "Record coefficient copy");
        String text = "DATA:\n  - type: formula 5\n    wavelength_range: 0.3 1.0\n    coefficients: 1.5 0.01 -2\n";
        var formula = MaterialsOptical.parseFormula(text);
        var formula32 = MaterialsOptical.parseFormulaF32(text);
        check(formula32.formula() == formula.formula() && formula32.count() == formula.count(), "f32 formula metadata");
        for (int i = 0; i < 17; i++) check(formula32.coefficients()[i] == (float) formula.coefficients()[i], "f32 formula coefficients");
        String table = "DATA:\n  - type: tabulated nk\n    data: |\n        0.3 1.4 0.0\n        0.5 1.5 0.1\n";
        double[] rows = MaterialsOptical.parseTabulated(table, 2);
        float[] rows32 = MaterialsOptical.parseTabulatedF32(table, 2);
        check(rows.length == rows32.length, "f32 table count");
        for (int i = 0; i < rows.length; i++) check(rows32[i] == (float) rows[i], "f32 table values");
        System.out.println("Java error details, shapes and f32 records: passed");
    }

    private static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> jobs = new ArrayList<>();
            var barrier = new java.util.concurrent.CyclicBarrier(4);
            for (int i = 0; i < 4; i++) jobs.add(() -> {
                barrier.await();
                for (int j = 0; j < 100; j++) {
                    var material = MaterialsOptical.find("fused_silica");
                    check(MaterialsOptical.refractiveIndex(material, 0.5876) > 1, "Thread result");
                    try { MaterialsOptical.photonEnergyEv(-1.0); throw new AssertionError("No error"); }
                    catch (OpticalException failure) { check(failure.field.equals("lambda_um"), "Thread error storage"); }
                }
                return true;
            });
            for (var job : pool.invokeAll(jobs)) check(job.get(), "Thread failed");
        }
        System.out.println("Java threads: 4 passed");
    }

    /** Runs all checks.
     * @param args unused
     * @throws Exception on a failed check */
    public static void main(String[] args) throws Exception {
        numberFormExceptions();
        coverage();
        replay(false);
        replay(true);
        exactReplay();
        detailsAndShapes();
        threads();
        check(MaterialsOptical.version().matches("[0-9]+\\.[0-9]+\\.[0-9]+"), "Version");
        for (int i = 0; i < 6; i++) {
            check(MaterialsOptical.errorKind(i + 768).ordinal() == i, "Kind");
            check(!MaterialsOptical.errorKindName(i).isEmpty(), "Kind name");
        }
        System.out.println("Java binding: ok");
    }
}
