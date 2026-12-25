using System.Globalization;
using System.Reflection;
using RiceMath.MaterialsOptical;

namespace RiceMath.MaterialsOptical.Tests;

internal static class Uncertain
{
    private static double[] Numbers(string text) => text.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    private static string Pascal(string name) => string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool Near(double actual, double expected, double tolerance, double floor)
        => Math.Abs(actual - expected) <= Math.Max(tolerance * Math.Abs(expected), floor);

    // Replays tests/data/uncertain_reference.tsv: the measured overload for the _u rows, the Propagate method for the others.
    internal static int Replay()
    {
        int count = 0;
        foreach (string line in File.ReadLines(Path.Combine("tests", "data", "uncertain_reference.tsv")))
        {
            if (line.Length == 0 || line[0] == '#' || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            bool propagate = f[0].EndsWith("_propagate", StringComparison.Ordinal);
            string function = f[0][..f[0].LastIndexOf('_')];
            if (!propagate)
            {
                function = f[0][..^2];
            }

            double[] value = Numbers(f[2]), std = Numbers(f[3]);
            int n = value.Length, component = int.Parse(f[4], CultureInfo.InvariantCulture);
            var material = function == "refractive_index" ? Optical.Material(ulong.Parse(f[1], CultureInfo.InvariantCulture)) : null;
            UncertainResult result;
            if (propagate)
            {
                double[] corr = new double[n * n];
                for (int i = 0; i < n * n; i++)
                {
                    corr[i] = i / n == i % n ? 1.0 : 0.25;
                }

                result = Call(Pascal(function) + "Propagate", material, new object[] { value, std, corr }, true);
            }
            else
            {
                var args = value.Select((v, i) => (object)new Measured(v, std[i])).ToArray();
                result = Call(Pascal(function), material, args, false);
            }

            double tolerance = double.Parse(f[8], CultureInfo.InvariantCulture);
            var output = result[component];
            Check.That(Near(output.Value, double.Parse(f[5], CultureInfo.InvariantCulture), tolerance, 1e-13), $"value {f[0]} {f[4]}");
            Check.That(Near(output.StdDev, double.Parse(f[7], CultureInfo.InvariantCulture), tolerance, 1e-13), $"std_dev {f[0]} {f[4]}");
            double[] gradient = Numbers(f[6]);
            Check.That(output.Gradient.Count == n, "gradient length");
            for (int i = 0; i < n; i++)
            {
                Check.That(Near(output.Gradient[i], gradient[i], tolerance, 1e-13), $"gradient {f[0]} {f[4]} [{i}]");
            }

            count++;
        }

        Check.That(count > 100, "reference rows replayed");
        return count;
    }

    private static UncertainResult Call(string method, MaterialRecord? material, object[] args, bool spans)
    {
        string name = method;
        MethodInfo? found = typeof(Optical).GetMethods()
            .FirstOrDefault(m => m.Name == name && m.ReturnType == typeof(UncertainResult) && (m.GetParameters().Length > (material is null ? 0 : 1)) && (spans ? m.GetParameters().Any(p => p.ParameterType == typeof(ReadOnlySpan<double>)) : m.GetParameters().All(p => p.ParameterType == typeof(Measured) || p.ParameterType == typeof(MaterialRecord))));
        Check.That(found is not null, "no method " + name);
        if (spans)
        {
            // ReadOnlySpan cannot be boxed by reflection: the typed helper below calls the span form.
            return Spans(name, material, (double[])args[0], (double[])args[1], (double[])args[2]);
        }

        object[] all = material is null ? args : new object[] { material }.Concat(args).ToArray();
        return (UncertainResult)found!.Invoke(null, all)!;
    }

    private static UncertainResult Spans(string name, MaterialRecord? material, double[] v, double[] s, double[] c) => name switch
    {
        "AbsorptionCoefficientPropagate" => Optical.AbsorptionCoefficientPropagate(v, s, c),
        "ExtinctionCoefficientPropagate" => Optical.ExtinctionCoefficientPropagate(v, s, c),
        "PhotonEnergyEvPropagate" => Optical.PhotonEnergyEvPropagate(v, s, c),
        "WavelengthUmPropagate" => Optical.WavelengthUmPropagate(v, s, c),
        "WavenumberPerCmPropagate" => Optical.WavenumberPerCmPropagate(v, s, c),
        "WavelengthFromWavenumberUmPropagate" => Optical.WavelengthFromWavenumberUmPropagate(v, s, c),
        "FrequencyThzPropagate" => Optical.FrequencyThzPropagate(v, s, c),
        "WavelengthFromFrequencyUmPropagate" => Optical.WavelengthFromFrequencyUmPropagate(v, s, c),
        "PermittivityFromNkPropagate" => Optical.PermittivityFromNkPropagate(v, s, c),
        "NkFromPermittivityPropagate" => Optical.NkFromPermittivityPropagate(v, s, c),
        "DrudePropagate" => Optical.DrudePropagate(v, s, c),
        "TaucLorentzPropagate" => Optical.TaucLorentzPropagate(v, s, c),
        "ConradyPropagate" => Optical.ConradyPropagate(v, s, c),
        "ConradyDerivativesPropagate" => Optical.ConradyDerivativesPropagate(v, s, c),
        "GroupIndexPropagate" => Optical.GroupIndexPropagate(v, s, c),
        "GroupVelocityDispersionPropagate" => Optical.GroupVelocityDispersionPropagate(v, s, c),
        "DispersionParameterPropagate" => Optical.DispersionParameterPropagate(v, s, c),
        "AbbeNumberPropagate" => Optical.AbbeNumberPropagate(v, s, c),
        "RefractiveIndexPropagate" => Optical.RefractiveIndexPropagate(material!, v, s, c),
        _ => throw new InvalidOperationException("no method " + name),
    };

    // Plain calls with double and float arguments compile without a cast; the uncertain value has the plain bits.
    internal static void PlainCalls()
    {
        double plain = Optical.PhotonEnergyEv(0.5876);
        float single = Optical.PhotonEnergyEv(0.5876f);
        double conrady = Optical.Conrady(0.8, 1.5, 0.01, 0.001);
        float conradySingle = Optical.Conrady(0.8f, 1.5f, 0.01f, 0.001f);
        Check.That(!double.IsNaN(plain) && !float.IsNaN(single) && !float.IsNaN(conradySingle), "plain calls");
        Check.That(BitConverter.DoubleToInt64Bits(Optical.PhotonEnergyEv(new Measured(0.5876, 1e-4)).Value) == BitConverter.DoubleToInt64Bits(plain), "photon_energy value bits");
        var args = new[] { new Measured(0.8, 1e-4), new Measured(1.5, 1e-4), new Measured(0.01, 1e-4), new Measured(0.001, 1e-4) };
        Check.That(BitConverter.DoubleToInt64Bits(Optical.Conrady(args[0], args[1], args[2], args[3]).Value) == BitConverter.DoubleToInt64Bits(conrady), "conrady value bits");
        var silica = Optical.Find("fused_silica")!;
        Check.That(BitConverter.DoubleToInt64Bits(Optical.RefractiveIndex(silica, Measured.Exact(0.5876)).Value) == BitConverter.DoubleToInt64Bits(Optical.RefractiveIndex(silica, 0.5876)), "refractive_index value bits");
        Check.That(Optical.PhotonEnergyEv(Measured.Exact(0.5876)).StdDev == 0, "exact input gives std_dev 0");
    }

    internal static void WarningsAndErrors()
    {
        var near = Optical.PhotonEnergyEv(new Measured(0.5, 0.3));
        Check.That(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: lambda_um", "near_limit warning names the input: " + string.Join(",", near.Warnings));
        Check.That(near.ToString().Contains("near_limit: lambda_um", StringComparison.Ordinal), "ToString shows the warning");
        Check.That(Optical.PhotonEnergyEv(new Measured(0.5, 0.001)).Warnings.Count == 0, "no warning far from a limit");
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var e = Assert<MaterialsOpticalException>(() => new Measured(1.0, bad));
            Check.That(e.Kind == OpticalErrorKind.StdDev && e.Field == "std_dev", "std_dev error");
        }

        var span = Assert<MaterialsOpticalException>(() => Optical.PhotonEnergyEvPropagate(new[] { 0.5 }, new[] { -1.0 }));
        Check.That(span.Kind == OpticalErrorKind.StdDev && span.Field == "std_dev", "std_dev error from spans");
        var nominal = Assert<MaterialsOpticalException>(() => Optical.PhotonEnergyEv(Measured.Exact(-1.0)));
        Check.That(nominal.Kind == OpticalErrorKind.InvalidInput && nominal.Field == "lambda_um", "nominal error is the plain error");
        var length = Assert<MaterialsOpticalException>(() => Optical.PhotonEnergyEvPropagate(new[] { 0.5, 0.6 }, new[] { 0.0 }));
        Check.That(length.Kind == OpticalErrorKind.InvalidInput, "wrong length");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }
}
