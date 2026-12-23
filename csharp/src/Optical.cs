using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.MaterialsOptical;

/// <summary>The functions of the library. Each one calls the C library and throws <see cref="MaterialsOpticalException"/> on an error.</summary>
public static unsafe partial class Optical
{
    /// <summary>Gets the version of the C library as text.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_materialsoptical_version()) ?? string.Empty;

    /// <summary>Gets the error kind of an encoded status code of the C library.</summary>
    /// <param name="code">The encoded status code.</param>
    /// <returns>The error kind.</returns>
    public static OpticalErrorKind ErrorKind(int code)
    {
        int kind = Native.rm_materialsoptical_error_kind(code);
        return kind is >= 1 and <= 5 ? (OpticalErrorKind)kind : OpticalErrorKind.Unknown;
    }

    /// <summary>Gets the C name of the error kind of an encoded status code.</summary>
    /// <param name="code">The encoded status code.</param>
    /// <returns>The name as text.</returns>
    public static string ErrorKindName(int code) => Marshal.PtrToStringUTF8(Native.rm_materialsoptical_error_kind_name(code)) ?? string.Empty;

    /// <summary>Evaluates a numbered formula.</summary>
    /// <param name="formula">The formula number.</param>
    /// <param name="coefficients">The coefficients.</param>
    /// <param name="lambda">The wavelength.</param>
    /// <returns>The index.</returns>
    public static double Evaluate(byte formula, ReadOnlySpan<double> coefficients, double lambda)
    {
        NativeDetail detail = default;
        double result = default;
        double dummy = default;
        int code;
        fixed (double* q = coefficients)
        {
            double* p = q == null ? &dummy : q;
            code = Native.rm_materialsoptical_evaluate(formula, p, (nuint)coefficients.Length, lambda, &result, &detail);
        }

        return code == 0 ? result : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Evaluates a numbered formula in single precision.</summary>
    /// <param name="formula">The formula number.</param>
    /// <param name="coefficients">The coefficients.</param>
    /// <param name="lambda">The wavelength.</param>
    /// <returns>The index.</returns>
    public static float Evaluate(byte formula, ReadOnlySpan<float> coefficients, float lambda)
    {
        NativeDetail detail = default;
        float result = default;
        float dummy = default;
        int code;
        fixed (float* q = coefficients)
        {
            float* p = q == null ? &dummy : q;
            code = Native.rm_materialsoptical_evaluate_f32(formula, p, (nuint)coefficients.Length, lambda, &result, &detail);
        }

        return code == 0 ? result : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Parses the first formula of a text.</summary>
    /// <param name="text">The text.</param>
    /// <returns>The formula entry.</returns>
    public static FormulaEntry ParseFormula(string text)
    {
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(text), out int length);
        NativeDetail detail = default;
        NativeFormulaEntry entry = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_materialsoptical_parse_formula(p, (nuint)length, &entry, &detail);
            if (code != 0)
            {
                throw MaterialsOpticalException.FromCode(code, detail);
            }

            int count = (int)entry.Count;
            double[] coefficients = new double[17];
            for (int i = 0; i < 17; i++)
            {
                coefficients[i] = entry.Coefficients[i];
            }

            return new FormulaEntry(entry.Formula, count, entry.Range[0], entry.Range[1], coefficients, Borrowed(p, length, entry.References, entry.ReferencesLen));
        }
    }

    /// <summary>Parses the first formula of a text, in single precision.</summary>
    /// <param name="text">The text.</param>
    /// <returns>The formula entry.</returns>
    public static FormulaEntryF32 ParseFormulaF32(string text)
    {
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(text), out int length);
        NativeDetail detail = default;
        NativeFormulaEntry32 entry = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_materialsoptical_parse_formula_f32(p, (nuint)length, &entry, &detail);
            if (code != 0)
            {
                throw MaterialsOpticalException.FromCode(code, detail);
            }

            int count = (int)entry.Count;
            float[] coefficients = new float[17];
            for (int i = 0; i < 17; i++)
            {
                coefficients[i] = entry.Coefficients[i];
            }

            return new FormulaEntryF32(entry.Formula, count, entry.Range[0], entry.Range[1], coefficients, Borrowed(p, length, entry.References, entry.ReferencesLen));
        }
    }

    /// <summary>Parses a table text into rows of wavelength, n and k.</summary>
    /// <param name="text">The text.</param>
    /// <param name="capacity">The most rows to read.</param>
    /// <returns>The rows.</returns>
    public static NkRow[] ParseTabulated(string text, int capacity)
    {
        CheckCapacity(capacity);
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(text), out int length);
        double[] rows = new double[Math.Max(capacity, 1) * 3];
        NativeDetail detail = default;
        nuint written = 0;
        int code;
        fixed (byte* p = bytes)
        fixed (double* o = rows)
        {
            code = Native.rm_materialsoptical_parse_tabulated(p, (nuint)length, o, (nuint)capacity, &written, &detail);
        }

        if (code != 0)
        {
            throw MaterialsOpticalException.FromCode(code, detail);
        }

        var result = new NkRow[(int)written];
        for (int i = 0; i < result.Length; i++)
        {
            result[i] = new NkRow(rows[3 * i], rows[(3 * i) + 1], rows[(3 * i) + 2]);
        }

        return result;
    }

    /// <summary>Parses a table text into rows of wavelength, n and k, in single precision.</summary>
    /// <param name="text">The text.</param>
    /// <param name="capacity">The most rows to read.</param>
    /// <returns>The rows.</returns>
    public static NkRowF32[] ParseTabulatedF32(string text, int capacity)
    {
        CheckCapacity(capacity);
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(text), out int length);
        float[] rows = new float[Math.Max(capacity, 1) * 3];
        NativeDetail detail = default;
        nuint written = 0;
        int code;
        fixed (byte* p = bytes)
        fixed (float* o = rows)
        {
            code = Native.rm_materialsoptical_parse_tabulated_f32(p, (nuint)length, o, (nuint)capacity, &written, &detail);
        }

        if (code != 0)
        {
            throw MaterialsOpticalException.FromCode(code, detail);
        }

        var result = new NkRowF32[(int)written];
        for (int i = 0; i < result.Length; i++)
        {
            result[i] = new NkRowF32(rows[3 * i], rows[(3 * i) + 1], rows[(3 * i) + 2]);
        }

        return result;
    }

    /// <summary>Looks up a built-in material by position.</summary>
    /// <param name="index">The position, from 0.</param>
    /// <returns>The material, or null when the position is past the end.</returns>
    public static MaterialRecord? Material(ulong index)
    {
        NativeDetail detail = default;
        NativeOptionalMaterial result = default;
        int code = Native.rm_materialsoptical_material((nuint)index, &result, &detail);
        return code == 0 ? Copy(result) : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Looks up a built-in material by position, through the single-precision export.</summary>
    /// <param name="index">The position, from 0.</param>
    /// <returns>The material, or null when the position is past the end.</returns>
    public static MaterialRecord? MaterialF32(ulong index)
    {
        NativeDetail detail = default;
        NativeOptionalMaterial result = default;
        int code = Native.rm_materialsoptical_material_f32((nuint)index, &result, &detail);
        return code == 0 ? Copy(result) : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Finds a built-in material by its exact name.</summary>
    /// <param name="name">The name.</param>
    /// <returns>The material, or null when there is none of that name.</returns>
    public static MaterialRecord? Find(string name)
    {
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(name), out int length);
        NativeDetail detail = default;
        NativeOptionalMaterial result = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_materialsoptical_find(p, (nuint)length, &result, &detail);
        }

        return code == 0 ? Copy(result) : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Finds a built-in material by its exact name, through the single-precision export.</summary>
    /// <param name="name">The name.</param>
    /// <returns>The material, or null when there is none of that name.</returns>
    public static MaterialRecord? FindF32(string name)
    {
        byte[] bytes = Padded(Encoding.UTF8.GetBytes(name), out int length);
        NativeDetail detail = default;
        NativeOptionalMaterial result = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_materialsoptical_find_f32(p, (nuint)length, &result, &detail);
        }

        return code == 0 ? Copy(result) : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Gets the refractive index of a material at a wavelength.</summary>
    /// <param name="material">The material.</param>
    /// <param name="lambdaUm">The wavelength in micrometres.</param>
    /// <returns>The index.</returns>
    public static double RefractiveIndex(MaterialRecord material, double lambdaUm)
    {
        ArgumentNullException.ThrowIfNull(material);
        double result = default;
        NativeDetail detail = default;
        int code = CallRefractive(material, false, lambdaUm, &result, &detail);
        return code == 0 ? result : throw MaterialsOpticalException.FromCode(code, detail);
    }

    /// <summary>Gets the refractive index of a material at a wavelength, in single precision.</summary>
    /// <param name="material">The material.</param>
    /// <param name="lambdaUm">The wavelength in micrometres.</param>
    /// <returns>The index.</returns>
    public static float RefractiveIndex(MaterialRecord material, float lambdaUm)
    {
        ArgumentNullException.ThrowIfNull(material);
        float result = default;
        NativeDetail detail = default;
        int code = CallRefractive(material, true, lambdaUm, &result, &detail);
        return code == 0 ? result : throw MaterialsOpticalException.FromCode(code, detail);
    }

    private static int CallRefractive(MaterialRecord material, bool single, double lambda, void* result, NativeDetail* detail)
    {
        byte[] name = Padded(Encoding.UTF8.GetBytes(material.Name), out int nameLength);
        byte[] references = Padded(Encoding.UTF8.GetBytes(material.References), out int referencesLength);
        double[] coefficients = material.Coefficients.Length == 0 ? new double[1] : material.Coefficients;
        fixed (byte* pn = name)
        fixed (byte* pr = references)
        fixed (double* pc = coefficients)
        {
            NativeMaterial native = default;
            native.Name = pn;
            native.NameLen = (nuint)nameLength;
            native.Formula = material.Formula;
            native.Coefficients = pc;
            native.CoefficientsLen = (nuint)material.Coefficients.Length;
            native.Range[0] = material.MinWavelengthUm;
            native.Range[1] = material.MaxWavelengthUm;
            native.References = pr;
            native.ReferencesLen = (nuint)referencesLength;
            return single
                ? Native.rm_materialsoptical_refractive_index_f32(&native, (float)lambda, (float*)result, detail)
                : Native.rm_materialsoptical_refractive_index(&native, lambda, (double*)result, detail);
        }
    }

    private static void CheckCapacity(int capacity)
    {
        if (capacity < 0)
        {
            throw MaterialsOpticalException.InvalidArgument("capacity", "must not be negative");
        }
    }

    private static byte[] Padded(byte[] bytes, out int length)
    {
        length = bytes.Length;
        return length == 0 ? new byte[1] : bytes;
    }

    private static string Borrowed(byte* start, int length, byte* references, nuint referencesLength)
    {
        if (references == null || referencesLength == 0)
        {
            return string.Empty;
        }

        long offset = references - start;
        if (offset < 0 || offset + (long)referencesLength > length)
        {
            return string.Empty;
        }

        return Encoding.UTF8.GetString(references, (int)referencesLength);
    }

    private static MaterialRecord? Copy(NativeOptionalMaterial optional)
    {
        if (optional.Present == 0)
        {
            return null;
        }

        NativeMaterial m = optional.Value;
        double[] coefficients = new double[(int)m.CoefficientsLen];
        for (int i = 0; i < coefficients.Length; i++)
        {
            coefficients[i] = m.Coefficients[i];
        }

        return new MaterialRecord(
            Encoding.UTF8.GetString(m.Name, (int)m.NameLen),
            m.Formula,
            coefficients,
            m.Range[0],
            m.Range[1],
            Encoding.UTF8.GetString(m.References, (int)m.ReferencesLen));
    }
}
