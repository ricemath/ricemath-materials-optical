package com.ricemath.materialsoptical;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Optical material models and conversions backed by the C library. All wavelengths
 * use the coefficient unit (micrometres for built-in materials). Arrays contain flat rows.
 * Every call owns a confined arena; results contain Java values only.
 */
public final class MaterialsOptical {
    private MaterialsOptical() {}
    /** A double precision complex value.
     *
     * @param re re value
     *
     * @param im im value
     */
    public record Complex(double re, double im) {}

    /** A single precision complex value.
     *
     * @param re re value
     *
     * @param im im value
     */
    public record Complex32(float re, float im) {}

    /** Index and its first two wavelength derivatives.
     *
     * @param n n value
     *
     * @param dn dn value
     *
     * @param d2n d2n value
     */
    public record Derivatives(double n, double dn, double d2n) {}

    /** Single precision index and its derivatives.
     *
     * @param n n value
     *
     * @param dn dn value
     *
     * @param d2n d2n value
     */
    public record Derivatives32(float n, float dn, float d2n) {}

    /** A parsed formula with copied references.
     *
     * @param formula formula value
     *
     * @param minWavelengthUm minWavelengthUm value
     *
     * @param maxWavelengthUm maxWavelengthUm value
     *
     * @param coefficients coefficients value
     *
     * @param count count value
     *
     * @param references references value
     */
    public record FormulaEntry(int formula, double minWavelengthUm, double maxWavelengthUm, double[] coefficients, long count, String references) {
        /** Copies the coefficient array. */
        public FormulaEntry { coefficients = coefficients.clone(); }
        /** Returns a copy of the coefficients.
     * @return coefficient copy */
        @Override public double[] coefficients() { return coefficients.clone(); }
    }

    /** A single precision parsed formula.
     *
     * @param formula formula value
     *
     * @param minWavelengthUm minWavelengthUm value
     *
     * @param maxWavelengthUm maxWavelengthUm value
     *
     * @param coefficients coefficients value
     *
     * @param count count value
     *
     * @param references references value
     */
    public record FormulaEntry32(int formula, float minWavelengthUm, float maxWavelengthUm, float[] coefficients, long count, String references) {
        /** Copies the coefficient array. */
        public FormulaEntry32 { coefficients = coefficients.clone(); }
        /** Returns a copy of the coefficients.
     * @return coefficient copy */
        @Override public float[] coefficients() { return coefficients.clone(); }
    }

    /** A material whose arrays and text are owned by Java.
     *
     * @param name name value
     *
     * @param formula formula value
     *
     * @param coefficients coefficients value
     *
     * @param minWavelengthUm minWavelengthUm value
     *
     * @param maxWavelengthUm maxWavelengthUm value
     *
     * @param references references value
     */
    public record Material(String name, int formula, double[] coefficients, double minWavelengthUm, double maxWavelengthUm, String references) {
        /** Copies the coefficient array. */
        public Material { coefficients = coefficients.clone(); }
        /** Returns a copy of the coefficients.
     * @return coefficient copy */
        @Override public double[] coefficients() { return coefficients.clone(); }
    }

    /** Brendel-Bormann permittivity; all frequencies use one common unit.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param f0 f0 (flat rows for arrays)
     *
     * @param gamma0 gamma0 (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex brendelBormann(double omega, double omegaP, double f0, double gamma0, double[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("brendel_bormann", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, omegaP, f0, gamma0, Native.array(arena, oscillators, 4, false), (long) oscillators.length / 4, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Brendel-Bormann permittivity; all frequencies use one common unit.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param f0 f0 (flat rows for arrays)
     *
     * @param gamma0 gamma0 (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 brendelBormann(float omega, float omegaP, float f0, float gamma0, float[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("brendel_bormann_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, omegaP, f0, gamma0, Native.array(arena, oscillators, 4, false), (long) oscillators.length / 4, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Cauchy index with power terms `[coefficient, power]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double cauchy(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("cauchy", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Cauchy index with power terms `[coefficient, power]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float cauchy(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("cauchy_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Conrady index.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param b b (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double conrady(double lambda, double a, double b, double c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("conrady", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, b, c, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Conrady index.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param b b (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float conrady(float lambda, float a, float b, float c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("conrady_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, b, c, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Herzberger index from six coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double herzberger(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("herzberger", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Herzberger index from six coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float herzberger(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("herzberger_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Cauchy index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives cauchyDerivatives(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("cauchy_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Cauchy index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 cauchyDerivatives(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("cauchy_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Conrady index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param b b (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives conradyDerivatives(double lambda, double a, double b, double c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("conrady_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, b, c, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Conrady index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param b b (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 conradyDerivatives(float lambda, float a, float b, float c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("conrady_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, b, c, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Herzberger index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives herzbergerDerivatives(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("herzberger_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Herzberger index and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 herzbergerDerivatives(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("herzberger_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Group index.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param n n (flat rows for arrays)
     *
     * @param dnDlambda dnDlambda (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double groupIndex(double lambda, double n, double dnDlambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("group_index", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, n, dnDlambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Group index.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param n n (flat rows for arrays)
     *
     * @param dnDlambda dnDlambda (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float groupIndex(float lambda, float n, float dnDlambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("group_index_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, n, dnDlambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Group velocity dispersion.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double groupVelocityDispersion(double lambda, double d2nDlambda2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("group_velocity_dispersion", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, d2nDlambda2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Group velocity dispersion.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float groupVelocityDispersion(float lambda, float d2nDlambda2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("group_velocity_dispersion_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, d2nDlambda2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Dispersion parameter.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double dispersionParameter(double lambda, double d2nDlambda2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("dispersion_parameter", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, d2nDlambda2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Dispersion parameter.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float dispersionParameter(float lambda, float d2nDlambda2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("dispersion_parameter_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, d2nDlambda2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Abbe number.
     *
     * @param nD nD (flat rows for arrays)
     *
     * @param nF nF (flat rows for arrays)
     *
     * @param nC nC (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double abbeNumber(double nD, double nF, double nC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("abbe_number", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    nD, nF, nC, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Abbe number.
     *
     * @param nD nD (flat rows for arrays)
     *
     * @param nF nF (flat rows for arrays)
     *
     * @param nC nC (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float abbeNumber(float nD, float nF, float nC) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("abbe_number_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    nD, nF, nC, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Gas refractivity form with terms `[b, c]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double gas(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("gas", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Gas refractivity form with terms `[b, c]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float gas(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("gas_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Retro form with four coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double retro(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("retro", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 4, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Retro form with four coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float retro(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("retro_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 4, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Exotic form with six coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double exotic(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("exotic", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Exotic form with six coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float exotic(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("exotic_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Gas form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives gasDerivatives(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("gas_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Gas form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 gasDerivatives(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("gas_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Retro form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives retroDerivatives(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("retro_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 4, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Retro form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 retroDerivatives(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("retro_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 4, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Exotic form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives exoticDerivatives(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("exotic_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Exotic form and wavelength derivatives `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 exoticDerivatives(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("exotic_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 6, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Parse the first formula from UTF-8 bytes; references borrow text.
     *
     * @param text text (flat rows for arrays)
     *
     * @return FormulaEntry result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static FormulaEntry parseFormula(String text) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] textBytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment textData = arena.allocateFrom(ValueLayout.JAVA_BYTE, textBytes);
            MemorySegment out = arena.allocate(184, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("parse_formula", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    textData, (long) textBytes.length, out, detail);
            OpticalException.check(code, detail);
            return new FormulaEntry(Byte.toUnsignedInt(out.get(ValueLayout.JAVA_BYTE, 0)), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.asSlice(24, 136).toArray(ValueLayout.JAVA_DOUBLE), out.get(Native.SIZE, 160), Native.text(out.get(ValueLayout.ADDRESS, 168), out.get(Native.SIZE, 176)));
        }
    }

    /** Parse the first formula from UTF-8 bytes; references borrow text.
     *
     * @param text text (flat rows for arrays)
     *
     * @return FormulaEntry32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static FormulaEntry32 parseFormulaF32(String text) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] textBytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment textData = arena.allocateFrom(ValueLayout.JAVA_BYTE, textBytes);
            MemorySegment out = arena.allocate(104, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("parse_formula_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    textData, (long) textBytes.length, out, detail);
            OpticalException.check(code, detail);
            return new FormulaEntry32(Byte.toUnsignedInt(out.get(ValueLayout.JAVA_BYTE, 0)), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.asSlice(12, 68).toArray(ValueLayout.JAVA_FLOAT), out.get(Native.SIZE, 80), Native.text(out.get(ValueLayout.ADDRESS, 88), out.get(Native.SIZE, 96)));
        }
    }

    /** Parse UTF-8 table bytes into caller rows and write their count.
     *
     * @param text text (flat rows for arrays)
     *
     * @param capacity capacity (flat rows for arrays)
     *
     * @return double[] result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double[] parseTabulated(String text, int capacity) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] textBytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment textData = arena.allocateFrom(ValueLayout.JAVA_BYTE, textBytes);
            if (capacity < 0) throw new IllegalArgumentException("Negative capacity");
            MemorySegment written = arena.allocate(Native.SIZE);
            MemorySegment out = arena.allocate(Math.max(1L, capacity) * 24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("parse_tabulated", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    textData, (long) textBytes.length, out, (long) capacity, written, detail);
            OpticalException.check(code, detail);
            return out.asSlice(0, Math.multiplyExact(written.get(Native.SIZE, 0), 24L)).toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /** Parse UTF-8 table bytes into caller rows and write their count.
     *
     * @param text text (flat rows for arrays)
     *
     * @param capacity capacity (flat rows for arrays)
     *
     * @return float[] result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float[] parseTabulatedF32(String text, int capacity) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] textBytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment textData = arena.allocateFrom(ValueLayout.JAVA_BYTE, textBytes);
            if (capacity < 0) throw new IllegalArgumentException("Negative capacity");
            MemorySegment written = arena.allocate(Native.SIZE);
            MemorySegment out = arena.allocate(Math.max(1L, capacity) * 12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("parse_tabulated_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    textData, (long) textBytes.length, out, (long) capacity, written, detail);
            OpticalException.check(code, detail);
            return out.asSlice(0, Math.multiplyExact(written.get(Native.SIZE, 0), 12L)).toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /** Refractive index n + i k from permittivity.
     *
     * @param eps eps (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex nkFromPermittivity(Complex eps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment epsData = arena.allocate(Native.COMPLEX);
            epsData.set(ValueLayout.JAVA_DOUBLE, 0, eps.re());
            epsData.set(ValueLayout.JAVA_DOUBLE, 8, eps.im());
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("nk_from_permittivity", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {Native.COMPLEX, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    epsData, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Refractive index n + i k from permittivity.
     *
     * @param eps eps (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 nkFromPermittivity(Complex32 eps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment epsData = arena.allocate(Native.COMPLEX32);
            epsData.set(ValueLayout.JAVA_FLOAT, 0, eps.re());
            epsData.set(ValueLayout.JAVA_FLOAT, 4, eps.im());
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("nk_from_permittivity_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {Native.COMPLEX32, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    epsData, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Permittivity from n and k.
     *
     * @param n n (flat rows for arrays)
     *
     * @param k k (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex permittivityFromNk(double n, double k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("permittivity_from_nk", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    n, k, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Permittivity from n and k.
     *
     * @param n n (flat rows for arrays)
     *
     * @param k k (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 permittivityFromNk(float n, float k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("permittivity_from_nk_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    n, k, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Absorption coefficient in inverse wavelength units.
     *
     * @param k k (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double absorptionCoefficient(double k, double lambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("absorption_coefficient", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    k, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Absorption coefficient in inverse wavelength units.
     *
     * @param k k (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float absorptionCoefficient(float k, float lambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("absorption_coefficient_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    k, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Photon energy in eV from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double photonEnergyEv(double lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("photon_energy_ev", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Photon energy in eV from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float photonEnergyEv(float lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("photon_energy_ev_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Wavelength in um from photon energy in eV.
     *
     * @param energyEv energyEv (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double wavelengthUm(double energyEv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_um", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energyEv, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Wavelength in um from photon energy in eV.
     *
     * @param energyEv energyEv (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float wavelengthUm(float energyEv) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_um_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energyEv, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Extinction coefficient from absorption and wavelength.
     *
     * @param alpha alpha (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double extinctionCoefficient(double alpha, double lambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("extinction_coefficient", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    alpha, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Extinction coefficient from absorption and wavelength.
     *
     * @param alpha alpha (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float extinctionCoefficient(float alpha, float lambda) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("extinction_coefficient_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    alpha, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Wavenumber per cm from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double wavenumberPerCm(double lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavenumber_per_cm", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Wavenumber per cm from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float wavenumberPerCm(float lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavenumber_per_cm_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Wavelength in um from wavenumber per cm.
     *
     * @param wavenumberPerCm wavenumberPerCm (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double wavelengthFromWavenumberUm(double wavenumberPerCm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_from_wavenumber_um", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    wavenumberPerCm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Wavelength in um from wavenumber per cm.
     *
     * @param wavenumberPerCm wavenumberPerCm (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float wavelengthFromWavenumberUm(float wavenumberPerCm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_from_wavenumber_um_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    wavenumberPerCm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Frequency in THz from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double frequencyThz(double lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("frequency_thz", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Frequency in THz from wavelength in um.
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float frequencyThz(float lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("frequency_thz_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Wavelength in um from frequency in THz.
     *
     * @param frequencyThz frequencyThz (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double wavelengthFromFrequencyUm(double frequencyThz) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_from_frequency_um", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    frequencyThz, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Wavelength in um from frequency in THz.
     *
     * @param frequencyThz frequencyThz (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float wavelengthFromFrequencyUm(float frequencyThz) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("wavelength_from_frequency_um_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    frequencyThz, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Drude permittivity.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param gamma gamma (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex drude(double omega, double epsInf, double omegaP, double gamma) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("drude", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, epsInf, omegaP, gamma, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Drude permittivity.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param gamma gamma (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 drude(float omega, float epsInf, float omegaP, float gamma) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("drude_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, epsInf, omegaP, gamma, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Tauc-Lorentz permittivity.
     *
     * @param energy energy (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param e0 e0 (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @param eg eg (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex taucLorentz(double energy, double epsInf, double a, double e0, double c, double eg) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("tauc_lorentz", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energy, epsInf, a, e0, c, eg, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Tauc-Lorentz permittivity.
     *
     * @param energy energy (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param e0 e0 (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @param eg eg (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 taucLorentz(float energy, float epsInf, float a, float e0, float c, float eg) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("tauc_lorentz_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energy, epsInf, a, e0, c, eg, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Oscillator permittivity with triples.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex lorentz(double omega, double epsInf, double[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("lorentz", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, epsInf, Native.array(arena, oscillators, 3, false), (long) oscillators.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Oscillator permittivity with triples.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 lorentz(float omega, float epsInf, float[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("lorentz_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, epsInf, Native.array(arena, oscillators, 3, false), (long) oscillators.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Oscillator permittivity with triples.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param f0 f0 (flat rows for arrays)
     *
     * @param gamma0 gamma0 (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex drudeLorentz(double omega, double omegaP, double f0, double gamma0, double[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("drude_lorentz", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, omegaP, f0, gamma0, Native.array(arena, oscillators, 3, false), (long) oscillators.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Oscillator permittivity with triples.
     *
     * @param omega omega (flat rows for arrays)
     *
     * @param omegaP omegaP (flat rows for arrays)
     *
     * @param f0 f0 (flat rows for arrays)
     *
     * @param gamma0 gamma0 (flat rows for arrays)
     *
     * @param oscillators oscillators (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 drudeLorentz(float omega, float omegaP, float f0, float gamma0, float[] oscillators) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("drude_lorentz_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    omega, omegaP, f0, gamma0, Native.array(arena, oscillators, 3, false), (long) oscillators.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double polynomial(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("polynomial", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float polynomial(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("polynomial_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives polynomialDerivatives(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("polynomial_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 polynomialDerivatives(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("polynomial_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double sellmeier(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float sellmeier(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double sellmeier2(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier2", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float sellmeier2(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier2_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives sellmeierDerivatives(double lambda, double a, double[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Index model; derivatives return `[n, dn, d2n]`.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param a a (flat rows for arrays)
     *
     * @param terms terms (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 sellmeierDerivatives(float lambda, float a, float[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("sellmeier_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, a, Native.array(arena, terms, 2, false), (long) terms.length / 2, out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Formula 4 with 17 coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double formula4(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("formula4", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 17, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Formula 4 with 17 coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float formula4(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("formula4_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 17, true), out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Formula 4 with 17 coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives formula4Derivatives(double lambda, double[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("formula4_derivatives", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 17, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Formula 4 with 17 coefficients.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param c c (flat rows for arrays)
     *
     * @return Derivatives32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Derivatives32 formula4Derivatives(float lambda, float[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("formula4_derivatives_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, c, 17, true), out, detail);
            OpticalException.check(code, detail);
            return new Derivatives32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Evaluate a numbered formula.
     *
     * @param formula formula (flat rows for arrays)
     *
     * @param coefficients coefficients (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double evaluate(int formula, double[] coefficients, double lambda) {
        try (Arena arena = Arena.ofConfined()) {
            if (formula < 0 || formula > 255) throw new IllegalArgumentException("Formula must fit uint8_t");
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("evaluate", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_BYTE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    (byte) formula, Native.array(arena, coefficients, 1, false), (long) coefficients.length / 1, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Evaluate a numbered formula.
     *
     * @param formula formula (flat rows for arrays)
     *
     * @param coefficients coefficients (flat rows for arrays)
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float evaluate(int formula, float[] coefficients, float lambda) {
        try (Arena arena = Arena.ofConfined()) {
            if (formula < 0 || formula > 255) throw new IllegalArgumentException("Formula must fit uint8_t");
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("evaluate_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_BYTE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    (byte) formula, Native.array(arena, coefficients, 1, false), (long) coefficients.length / 1, lambda, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Look up a built-in material; absent records have present = 0.
     *
     * @param index index (flat rows for arrays)
     *
     * @return Material result (null when absent)
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Material material(long index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(80, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("material", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    index, out, detail);
            OpticalException.check(code, detail);
            return Native.material(out);
        }
    }

    /** Look up a built-in material; absent records have present = 0.
     *
     * @param index index (flat rows for arrays)
     *
     * @return Material result (null when absent)
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Material materialF32(long index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(80, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("material_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    index, out, detail);
            OpticalException.check(code, detail);
            return Native.material(out);
        }
    }

    /** Find a material by exact UTF-8 name; absent records have present = 0.
     *
     * @param name name (flat rows for arrays)
     *
     * @return Material result (null when absent)
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Material find(String name) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] nameBytes = name.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment nameData = arena.allocateFrom(ValueLayout.JAVA_BYTE, nameBytes);
            MemorySegment out = arena.allocate(80, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("find", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    nameData, (long) nameBytes.length, out, detail);
            OpticalException.check(code, detail);
            return Native.material(out);
        }
    }

    /** Find a material by exact UTF-8 name; absent records have present = 0.
     *
     * @param name name (flat rows for arrays)
     *
     * @return Material result (null when absent)
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Material findF32(String name) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] nameBytes = name.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment nameData = arena.allocateFrom(ValueLayout.JAVA_BYTE, nameBytes);
            MemorySegment out = arena.allocate(80, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("find_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    nameData, (long) nameBytes.length, out, detail);
            OpticalException.check(code, detail);
            return Native.material(out);
        }
    }

    /** Evaluate a material record at a wavelength in micrometres.
     *
     * @param material material (flat rows for arrays)
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double refractiveIndex(Material material, double lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("refractive_index", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    Native.material(arena, material), lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Evaluate a material record at a wavelength in micrometres.
     *
     * @param material material (flat rows for arrays)
     *
     * @param lambdaUm lambdaUm (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float refractiveIndex(Material material, float lambdaUm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("refractive_index_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    Native.material(arena, material), lambdaUm, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Interpolate wavelength, n, k triples.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param table table (flat rows for arrays)
     *
     * @return Complex result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex interpolateNk(double lambda, double[] table) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("interpolate_nk", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, table, 3, false), (long) table.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Interpolate wavelength, n, k triples.
     *
     * @param lambda lambda (flat rows for arrays)
     *
     * @param table table (flat rows for arrays)
     *
     * @return Complex32 result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static Complex32 interpolateNk(float lambda, float[] table) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("interpolate_nk_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    lambda, Native.array(arena, table, 3, false), (long) table.length / 3, out, detail);
            OpticalException.check(code, detail);
            return new Complex32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Kramers-Kronig real permittivity from energy, eps2 pairs.
     *
     * @param energy energy (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param table table (flat rows for arrays)
     *
     * @return double result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static double kkEps1(double energy, double epsInf, double[] table) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("kk_eps1", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energy, epsInf, Native.array(arena, table, 2, false), (long) table.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Kramers-Kronig real permittivity from energy, eps2 pairs.
     *
     * @param energy energy (flat rows for arrays)
     *
     * @param epsInf epsInf (flat rows for arrays)
     *
     * @param table table (flat rows for arrays)
     *
     * @return float result
     *
     * @throws OpticalException if the C library rejects the call
     */
    public static float kkEps1(float energy, float epsInf, float[] table) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) Native.call("kk_eps1_f32", ValueLayout.JAVA_INT,
                    new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS},
                    energy, epsInf, Native.array(arena, table, 2, false), (long) table.length / 2, out, detail);
            OpticalException.check(code, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Extracts the kind from an encoded C code.
     * @param code C code
     * @return error kind */
    public static OpticalException.Kind errorKind(int code) {
        return OpticalException.kindOf((int) Native.call("error_kind", ValueLayout.JAVA_INT,
                new MemoryLayout[] {ValueLayout.JAVA_INT}, code));
    }

    /** Returns the C name for a kind.
     * @param code encoded C code
     * @return kind name */
    // The C ABI returns a static nul-terminated string.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        MemorySegment text = (MemorySegment) Native.call("error_kind_name", ValueLayout.ADDRESS,
                new MemoryLayout[] {ValueLayout.JAVA_INT}, code);
        return text.reinterpret(32).getString(0);
    }

    /** Returns the C library version.
     * @return semantic version */
    // The C ABI returns a static nul-terminated string.
    @SuppressWarnings("restricted")
    public static String version() {
        MemorySegment text = (MemorySegment) Native.call("version", ValueLayout.ADDRESS, new MemoryLayout[0]);
        return text.reinterpret(64).getString(0);
    }
}
