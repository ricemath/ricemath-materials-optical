using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.MaterialsOptical;

public static unsafe partial class Optical
{
    private static readonly Lazy<nint> Library = new(() => NativeLibrary.Load(Native.Lib, typeof(Optical).Assembly, null));

    private static UncertainResult Run(string name, MaterialRecord? material, string[] inputs, int outputs, Measured[] measured)
    {
        var value = new double[measured.Length];
        var stdDev = new double[measured.Length];
        for (int i = 0; i < measured.Length; i++)
        {
            value[i] = measured[i].Value;
            stdDev[i] = measured[i].StdDev;
        }

        return RunSpans(name, material, inputs, outputs, value, stdDev, default);
    }

    private static UncertainResult RunSpans(string name, MaterialRecord? material, string[] inputs, int outputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = inputs.Length;
        Check.Exact(value.Length, n, "value");
        Check.Exact(stdDev.Length, n, "std_dev");
        if (!corr.IsEmpty)
        {
            Check.Exact(corr.Length, n * n, "corr");
        }

        for (int i = 0; i < n; i++)
        {
            if (!(stdDev[i] >= 0) || double.IsInfinity(stdDev[i]))
            {
                throw MaterialsOpticalException.StdDev("must be finite and not negative", i);
            }
        }

        if (material is not null)
        {
            ArgumentNullException.ThrowIfNull(material);
        }

        nint address = NativeLibrary.GetExport(Library.Value, "rm_materials_optical_" + name + "_propagate");
        var outValue = new double[outputs];
        var outStd = new double[outputs];
        var outNote = new int[outputs];
        var outGrad = new double[outputs * n];
        NativeDetail detail = default;
        int code;
        double dummy = default;
        fixed (double* pv = value)
        fixed (double* ps = stdDev)
        fixed (double* pc = corr)
        fixed (double* po = outValue)
        fixed (double* pd = outStd)
        fixed (int* pn = outNote)
        fixed (double* pg = outGrad)
        {
            double* v = pv == null ? &dummy : pv;
            double* s = ps == null ? &dummy : ps;
            double* c = corr.IsEmpty ? null : pc;
            if (material is null)
            {
                code = ((delegate* unmanaged<double*, double*, double*, double*, double*, int*, double*, NativeDetail*, int>)address)(v, s, c, po, pd, pn, pg, &detail);
            }
            else
            {
                code = CallMaterial(address, material, v, s, c, po, pd, pn, pg, &detail);
            }
        }

        if (code != 0)
        {
            throw MaterialsOpticalException.FromCode(code, detail);
        }

        var result = new UncertainOutput[outputs];
        for (int k = 0; k < outputs; k++)
        {
            string? warning = null;
            string? unavailable = null;
            int note = outNote[k];
            if (note != 0)
            {
                int position = (note >> 8) - 1;
                string input = position >= 0 && position < n ? inputs[position] : "unknown";
                string text = Marshal.PtrToStringUTF8(Native.NoteText(note)) ?? string.Empty;
                if ((note & 0xFF) == 2)
                {
                    unavailable = $"{text} (input {input})";
                }
                else
                {
                    warning = $"near_limit: {input}";
                }
            }

            result[k] = new UncertainOutput(outValue[k], outStd[k], outGrad.AsSpan(k * n, n).ToArray(), warning, unavailable);
        }

        if (result.All(o => !o.IsAvailable))
        {
            throw MaterialsOpticalException.Unavailable("no output is available");
        }

        return new UncertainResult(result);
    }

    private static int CallMaterial(nint address, MaterialRecord material, double* v, double* s, double* c, double* po, double* pd, int* pn, double* pg, NativeDetail* detail)
    {
        byte[] name = Padded(Encoding.UTF8.GetBytes(material.Name), out int nameLength);
        byte[] references = Padded(Encoding.UTF8.GetBytes(material.References), out int referencesLength);
        double[] coefficients = material.Coefficients.Length == 0 ? new double[1] : material.Coefficients;
        fixed (byte* pname = name)
        fixed (byte* pr = references)
        fixed (double* pcoef = coefficients)
        {
            NativeMaterial native = default;
            native.Name = pname;
            native.NameLen = (nuint)nameLength;
            native.Formula = material.Formula;
            native.Coefficients = pcoef;
            native.CoefficientsLen = (nuint)material.Coefficients.Length;
            native.Range[0] = material.MinWavelengthUm;
            native.Range[1] = material.MaxWavelengthUm;
            native.References = pr;
            native.ReferencesLen = (nuint)referencesLength;
            return ((delegate* unmanaged<NativeMaterial*, double*, double*, double*, double*, double*, int*, double*, NativeDetail*, int>)address)(&native, v, s, c, po, pd, pn, pg, detail);
        }
    }
}
