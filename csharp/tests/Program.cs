using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using RiceMath.MaterialsOptical;
using RiceMath.MaterialsOptical.Tests;

// Individual C exports without a C# method; deferred number forms use the shared coverage table.
var noMethod = new Dictionary<string, string>();

if (args.Length > 0 && args[0] == "--example")
{
    Example.Run();
    return 0;
}

if (args.Length > 0 && args[0] == "--loader-missing")
{
    return Loader.Missing();
}

int failures = 0;

void Run(string name, Action test)
{
    var clock = Stopwatch.StartNew();
    try
    {
        test();
        Console.WriteLine($"ok   {name} ({clock.ElapsedMilliseconds} ms)");
    }
    catch (Exception e)
    {
        failures++;
        Console.WriteLine($"FAIL {name}: {e}");
    }
}

Run("number form exceptions require a plain export and a C# reason", Coverage.NumberFormExceptions);
Run("header functions have a method or a reason", () => Coverage.Verify(noMethod));
Run("replay of tests/fixtures/values.tsv", () => Replay.Floats(false));
Run("replay of tests/fixtures/values_f32.tsv", () => Replay.Floats(true));
Run("replay of tests/fixtures/exact.tsv", Replay.Exact);
Run("plain calls compile with double and float and keep their bits", Uncertain.PlainCalls);
Run("replay of tests/data/uncertain_reference.tsv", () => Uncertain.Replay());
Run("warnings and uncertainty errors", Uncertain.WarningsAndErrors);
Run("errors carry kind and fields", Replay.Errors);
Run("4 threads agree", Replay.Threads);
Run("loader names variable and file", Loader.Verify);
Run("callback exceptions: the header has no callback", () => Coverage.NoCallbacks());
Console.WriteLine(failures == 0 ? "csharp tests: all passed" : $"csharp tests: {failures} failed");
return failures == 0 ? 0 : 1;

internal static class Check
{
    internal static void That(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }
}

internal static class Coverage
{
    internal static IEnumerable<string> HeaderFunctions()
    {
        foreach (string line in File.ReadLines("capi/include/ricemath_materialsoptical.h"))
        {
            int at = line.IndexOf("rm_materialsoptical_", StringComparison.Ordinal);
            int open = line.IndexOf('(', StringComparison.Ordinal);
            if (at >= 0 && open > at && !line.StartsWith('#') && !line.StartsWith("/*", StringComparison.Ordinal) && !line.StartsWith(" *", StringComparison.Ordinal))
            {
                yield return line[(at + "rm_materialsoptical_".Length)..open];
            }
        }
    }

    internal static string Pascal(string name) => string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void Verify(Dictionary<string, string> noMethod)
    {
        var methods = typeof(Optical).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        var exports = HeaderFunctions().ToHashSet();
        string exceptions = File.ReadAllText("docs/language-coverage.md");
        int seen = 0;
        foreach (string name in exports)
        {
            if (DeferredNumberForm(name, exports, exceptions))
            {
                continue;
            }

            seen++;
            string baseName = name.EndsWith("_f32", StringComparison.Ordinal) ? name[..^4] : name;
            string pascal = Pascal(baseName);
            bool found = methods.Contains(pascal) || (name.EndsWith("_f32", StringComparison.Ordinal) && methods.Contains(pascal + "F32"));
            bool listed = noMethod.TryGetValue(name, out string? reason) && !string.IsNullOrWhiteSpace(reason);
            Check_(found || listed, $"{name} has neither a method nor an entry in the exception list");
        }

        Check_(seen > 90, "the header list is too short: " + seen);
        foreach (string name in noMethod.Keys)
        {
            Check_(File.ReadAllText("csharp/README.md").Contains(name, StringComparison.Ordinal), $"README does not name {name}");
        }
    }

    internal static bool DeferredNumberForm(string name, HashSet<string> exports, string exceptions)
    {
        foreach (string ending in new[] { "_ratio", "_i64" })
        {
            if (name.EndsWith(ending, StringComparison.Ordinal))
            {
                string baseName = name[..^ending.Length];
                return exports.Contains(baseName) && exceptions.Contains(
                    $"| csharp | *{ending} | the forms of this language come with its own task |",
                    StringComparison.Ordinal);
            }
        }

        return false;
    }

    internal static void NumberFormExceptions()
    {
        var exports = new HashSet<string> { "conrady" };
        const string exceptions = "| csharp | *_ratio | the forms of this language come with its own task |\n"
            + "| csharp | *_i64 | the forms of this language come with its own task |";
        foreach (string ending in new[] { "_ratio", "_i64" })
        {
            Check_(DeferredNumberForm("conrady" + ending, exports, exceptions), "documented number form: " + ending);
            Check_(!DeferredNumberForm("unknown" + ending, exports, exceptions), "number form needs a plain C export");
            Check_(!DeferredNumberForm("conrady" + ending, exports, ""), "number form needs a documented reason");
            Check_(!DeferredNumberForm("conrady" + ending, exports, exceptions.Replace("csharp", "java", StringComparison.Ordinal)),
                "number form needs a C# exception");
        }

        foreach (string name in new[] { "conrady", "conrady_f32", "conrady_u", "conrady_propagate" })
        {
            Check_(!DeferredNumberForm(name, exports, exceptions), name + " still needs coverage");
        }
    }

    internal static void NoCallbacks()
    {
        string header = File.ReadAllText("capi/include/ricemath_materialsoptical.h");
        Check_(!System.Text.RegularExpressions.Regex.IsMatch(header, @"\(\*\w+\)\("), "the header has a callback: add a delegate and a test");
    }

    private static void Check_(bool condition, string message) => Check.That(condition, message);
}

internal static class Replay
{
    private static double[] Numbers(string text) => text.Length == 0 || text == "-" ? Array.Empty<double>() : text.Split(',').Select(Number).ToArray();

    private static double Number(string text) => text switch
    {
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" or "-nan" => double.NaN,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static IEnumerable<string[]> Rows(string file) =>
        File.ReadLines(Path.Combine("tests", "fixtures", file))
            .Where(l => l.Length > 0 && !l.StartsWith('#') && !l.StartsWith("function\t", StringComparison.Ordinal))
            .Select(l => l.Split('\t'));

    private static void ErrorMatches(MaterialsOpticalException e, string expected)
    {
        string[] parts = expected.Split(':', 2);
        var kind = parts[0] == "NoValue" ? OpticalErrorKind.NoValue : OpticalErrorKind.InvalidInput;
        Check.That(e.Kind == kind, $"{expected} got {e.Message}");
        if (parts.Length == 2)
        {
            Check.That(e.Field == parts[1], $"{expected} got {e.Message}");
        }

        Check.That(e.Message.Contains(kind.ToString(), StringComparison.Ordinal) && e.Reason.Length > 0, "error message or reason missing");
    }

    internal static int Floats(bool single)
    {
        int count = 0;
        var previous = new Dictionary<string, (double Value, double Bound)>();
        double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
        double tiny = single ? BitConverter.Int32BitsToSingle(0x00800000) : BitConverter.Int64BitsToDouble(0x0010000000000000);
        foreach (string[] f in Rows(single ? "values_f32.tsv" : "values.tsv"))
        {
            try
            {
                double[] actual = single ? Dispatch.CallSingle(f[0], Numbers(f[1])) : Dispatch.CallDouble(f[0], Numbers(f[1]));
                Check.That(f[2] == "-", "expected an error: " + string.Join('\t', f));
                double[] oracle = Numbers(f[3]), scale = Numbers(f[4]), x = Numbers(f[6]);
                double k = double.Parse(f[5], CultureInfo.InvariantCulture);
                Check.That(actual.Length == oracle.Length, "result arity");
                double firstBound = 0;
                for (int i = 0; i < actual.Length; i++)
                {
                    double bound = k * ((eps * scale[i]) + tiny);
                    Check.That(double.IsFinite(actual[i]) && Math.Abs(actual[i] - oracle[i]) <= bound, $"{f[0]} {f[1]} -> {actual[i]} expected {oracle[i]}");
                    if (x.Length > 0)
                    {
                        Check.That(Math.Abs(actual[i] - x[i]) <= bound + Math.Abs(x[i] - oracle[i]), "route X " + f[0]);
                    }

                    if (i == 0)
                    {
                        firstBound = bound;
                    }
                }

                if (f[7] != "-")
                {
                    string key = f[0] + ":" + f[8];
                    if (previous.TryGetValue(key, out var before))
                    {
                        double change = actual[0] - before.Value;
                        Check.That((f[7] == "up" ? -change : change) <= 2 * Math.Max(firstBound, before.Bound), "monotonic " + key);
                    }

                    previous[key] = (actual[0], firstBound);
                }
            }
            catch (MaterialsOpticalException e)
            {
                Check.That(f[2] != "-", $"unexpected {e.Message} in {f[0]} {f[1]}");
                ErrorMatches(e, f[2]);
            }

            count++;
        }

        Check.That(count > 100, "replay too small");
        return count;
    }

    private static string Unescape(string text) => text.Replace("\\n", "\n", StringComparison.Ordinal).Replace("\\t", "\t", StringComparison.Ordinal).Replace("\\r", "\r", StringComparison.Ordinal).Replace("\\\\", "\\", StringComparison.Ordinal);

    private static string Hex(IEnumerable<double> values) => string.Join(',', values.Select(v => BitConverter.DoubleToInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture)));

    private static string Show(MaterialRecord m) => $"{m.Name}|{m.Formula}|{Hex(m.Coefficients)}|{Hex(new[] { m.MinWavelengthUm, m.MaxWavelengthUm })}|{m.References}";

    internal static void Exact()
    {
        int count = 0;
        foreach (string[] f in Rows("exact.tsv"))
        {
            try
            {
                string actual;
                switch (f[0])
                {
                    case "parse_formula":
                        {
                            var e = Optical.ParseFormula(Unescape(f[1]));
                            actual = $"{e.Formula}|{e.Count}|{Hex(new[] { e.MinWavelengthUm, e.MaxWavelengthUm })}|{Hex(e.Coefficients)}|{e.References}";
                            break;
                        }

                    case "parse_tabulated":
                        {
                            int split = f[1].IndexOf(',', StringComparison.Ordinal);
                            var rows = Optical.ParseTabulated(Unescape(f[1][(split + 1)..]), int.Parse(f[1][..split], CultureInfo.InvariantCulture));
                            actual = $"{rows.Length}|{Hex(rows.SelectMany(r => new[] { r.Lambda, r.N, r.K }))}";
                            break;
                        }

                    case "material":
                        {
                            var m = Optical.Material(ulong.Parse(f[1], CultureInfo.InvariantCulture));
                            actual = m is null ? "none" : Show(m);
                            break;
                        }

                    case "find":
                        {
                            var m = Optical.Find(Unescape(f[1]));
                            actual = "none";
                            for (ulong i = 0; m is not null && i < 13; i++)
                            {
                                if (Optical.Material(i)!.Name == m.Name)
                                {
                                    actual = i.ToString(CultureInfo.InvariantCulture);
                                }
                            }

                            break;
                        }

                    default:
                        throw new InvalidOperationException(f[0]);
                }

                Check.That(f[2] == "-", "expected an error: " + f[0]);
                Check.That(actual == Unescape(f[3]), $"exact mismatch {f[0]}: {actual} expected {f[3]}");
            }
            catch (MaterialsOpticalException e)
            {
                Check.That(f[2] != "-", "unexpected " + e.Message);
                ErrorMatches(e, f[2]);
            }

            count++;
        }

        Check.That(count > 50, "exact replay too small");
        Check.That(Optical.Version().Length > 0, "version");
        Check.That(Optical.ErrorKind(1 + (256 * 3)) == OpticalErrorKind.InvalidInput, "error kind of an encoded code");
        Check.That(Optical.ErrorKindName(2).Length > 0, "error kind name");
        var f32 = Optical.FindF32("no such material");
        Check.That(f32 is null && Optical.MaterialF32(1000) is null, "absent material");
        var sample = Optical.Material(0)!;
        Check.That(Math.Abs(Optical.RefractiveIndex(sample, (float)sample.MinWavelengthUm + 0.5f) - Optical.RefractiveIndex(sample, sample.MinWavelengthUm + 0.5)) < 1e-4, "f32 index agrees");
        var entry = Optical.ParseFormulaF32("DATA:\n  - type: formula 1\n    wavelength_range: 0.2 5.0\n    coefficients: 0.0 0.5 0.1\n");
        Check.That(entry.Count == 3 && Optical.ParseTabulatedF32("DATA:\n  - type: tabulated nk\n    data: |\n      0.5 1.5 0.0\n", 4).Length == 1, "f32 parse");
    }

    internal static void Errors()
    {
        var e = Assert<MaterialsOpticalException>(() => Optical.PhotonEnergyEv(-1.0));
        Check.That(e.Kind == OpticalErrorKind.InvalidInput && e.Field == "lambda_um" && e.Reason.Length > 0, "photon energy error: " + e.Message);
        Check.That(e.ParameterPosition == 0, "position of the faulty argument");
        Check.That(e.Expected is null && e.Found is null && e.Index is null && e.ExpectedValue is null && e.FoundValue is null, "unused fields are null");
        Assert<MaterialsOpticalException>(() => Optical.Herzberger(0.5, new double[5]));
        var w = Assert<MaterialsOpticalException>(() => Optical.Cauchy(0.5, 1.0, new double[3]));
        Check.That(w.Kind == OpticalErrorKind.InvalidInput && w.Field == "terms" && w.Expected == 2 && w.Found == 3, "slice length error");
        Check.That(Optical.PhotonEnergyEv(1.0) > 0, "the process goes on after an error");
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

        throw new InvalidOperationException("expected " + typeof(T).Name);
    }

    internal static void Threads()
    {
        var counts = new int[4];
        var errors = new Exception?[4];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            try
            {
                counts[t] = Floats(false);
                Exact();
            }
            catch (Exception e)
            {
                errors[t] = e;
            }
        })).ToArray();
        foreach (var t in threads)
        {
            t.Start();
        }

        foreach (var t in threads)
        {
            t.Join();
        }

        Check.That(errors.All(e => e is null), "thread error: " + errors.FirstOrDefault(e => e is not null));
        Check.That(counts.Distinct().Count() == 1 && counts[0] > 100, "thread counts differ");
    }
}

internal static class Loader
{
    internal static int Missing()
    {
        Environment.SetEnvironmentVariable("RICEMATH_MATERIALS_OPTICAL_LIB", "/nonexistent/none.so");
        try
        {
            _ = Optical.Version();
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 0;
        }

        return 1;
    }

    internal static void Verify()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!, "\"" + typeof(Loader).Assembly.Location + "\" --loader-missing")
        {
            RedirectStandardOutput = true,
            UseShellExecute = false,
        };
        using var process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check.That(process.ExitCode == 0, "the missing library did not throw DllNotFoundException: " + output);
        Check.That(output.Contains("RICEMATH_MATERIALS_OPTICAL_LIB", StringComparison.Ordinal) && output.Contains("ricemath_materials_optical_capi", StringComparison.Ordinal), "message lacks variable or file name: " + output);
    }
}

internal static class Example
{
    internal static void Run()
    {
        var silica = Optical.Find("fused_silica") ?? throw new InvalidOperationException("no fused_silica");
        double n = Optical.RefractiveIndex(silica, 0.5876);
        Console.WriteLine($"{silica.Name} at 0.5876 um: n = {n.ToString("F6", CultureInfo.InvariantCulture)}");
        double energy = Optical.PhotonEnergyEv(0.5876);
        Console.WriteLine($"photon energy: {energy.ToString("F4", CultureInfo.InvariantCulture)} eV");
        try
        {
            _ = Optical.PhotonEnergyEv(-1.0);
        }
        catch (MaterialsOpticalException e)
        {
            Console.WriteLine($"error kind {e.Kind}, field {e.Field}: {e.Reason}");
        }

        double plain = Optical.AbsorptionCoefficient(0.1, 1.0);
        var measured = Optical.AbsorptionCoefficient(new Measured(0.1, 0.002), new Measured(1.0, 0.01));
        Console.WriteLine($"plain: {plain.ToString("R", CultureInfo.InvariantCulture)}");
        Console.WriteLine($"uncertain: {measured}");
        Console.WriteLine($"gradient: {string.Join(", ", measured.Gradient.Select(g => g.ToString("R", CultureInfo.InvariantCulture)))}");
        Console.WriteLine($"near a limit: {Optical.AbsorptionCoefficient(new Measured(0.003, 0.002), new Measured(1.0, 0.01))}");
        try
        {
            _ = new Measured(1.0, -0.5);
        }
        catch (MaterialsOpticalException e)
        {
            Console.WriteLine($"error kind {e.Kind}, field {e.Field}: {e.Reason}");
        }
    }
}
