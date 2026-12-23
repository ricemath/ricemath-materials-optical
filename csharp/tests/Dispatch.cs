namespace RiceMath.MaterialsOptical.Tests;

internal static partial class Dispatch
{
    private static double[] Take(double[] v, ref int i, int count)
    {
        var part = v.AsSpan(i, count).ToArray();
        i += count;
        return part;
    }

    private static float[] TakeF32(double[] v, ref int i, int count)
    {
        var part = new float[count];
        for (int k = 0; k < count; k++)
        {
            part[k] = (float)v[i + k];
        }

        i += count;
        return part;
    }

    // The fixture with a retained strength has one more value than the oscillator rows hold.
    private static double[] TakeSkip(double[] v, ref int i, int count, int skip)
    {
        i += skip;
        return Take(v, ref i, count - skip);
    }

    private static float[] TakeSkipF32(double[] v, ref int i, int count, int skip)
    {
        i += skip;
        return TakeF32(v, ref i, count - skip);
    }

    // The fixture with a partial row is padded with zeros to whole rows of three.
    private static double[] TakePad(double[] v, ref int i, int rest)
    {
        int available = v.Length - i - rest;
        var part = new double[((available + 2) / 3) * 3];
        Array.Copy(v, i, part, 0, available);
        i += available;
        return part;
    }

    private static float[] TakePadF32(double[] v, ref int i, int rest)
    {
        int available = v.Length - i - rest;
        var part = new float[((available + 2) / 3) * 3];
        for (int k = 0; k < available; k++)
        {
            part[k] = (float)v[i + k];
        }

        i += available;
        return part;
    }

    private static double[] CallSpecial(string name, double[] v, bool single)
    {
        switch (name)
        {
            case "evaluate":
                {
                    byte formula = (byte)v[0];
                    if (single)
                    {
                        var c = new float[v.Length - 2];
                        for (int k = 0; k < c.Length; k++)
                        {
                            c[k] = (float)v[k + 2];
                        }

                        return new double[] { Optical.Evaluate(formula, c, (float)v[1]) };
                    }

                    return new double[] { Optical.Evaluate(formula, v.AsSpan(2), v[1]) };
                }

            case "refractive_index":
                {
                    var m = Optical.Material((ulong)v[0]) ?? throw new InvalidOperationException("no material");
                    return single
                        ? new double[] { Optical.RefractiveIndex(m, (float)v[1]) }
                        : new double[] { Optical.RefractiveIndex(m, v[1]) };
                }

            default:
                throw new InvalidOperationException("unknown function " + name);
        }
    }
}
