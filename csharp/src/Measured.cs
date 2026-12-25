namespace RiceMath.MaterialsOptical;

/// <summary>A nominal number and its standard deviation, in the unit of the number.</summary>
public readonly record struct Measured
{
    /// <summary>Initializes a measured number and checks the standard deviation.</summary>
    /// <param name="value">The nominal value.</param>
    /// <param name="stdDev">The standard deviation: finite and not negative.</param>
    /// <exception cref="MaterialsOpticalException">The standard deviation is negative, infinite or NaN (kind <see cref="OpticalErrorKind.StdDev"/>).</exception>
    public Measured(double value, double stdDev)
    {
        if (!(stdDev >= 0) || double.IsInfinity(stdDev))
        {
            throw MaterialsOpticalException.StdDev("must be finite and not negative");
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>Gets the nominal value.</summary>
    public double Value { get; }

    /// <summary>Gets the standard deviation.</summary>
    public double StdDev { get; }

    /// <summary>Makes a measured number with standard deviation zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and an optional warning.</summary>
public sealed class UncertainOutput
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? unavailable;

    internal UncertainOutput(double value, double stdDev, double[] gradient, string? warning, string? unavailable)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warning = warning;
        this.unavailable = unavailable;
    }

    /// <summary>Gets a value that tells whether Value, StdDev and Gradient can be read.</summary>
    public bool IsAvailable => unavailable is null;

    /// <summary>Gets the nominal value; it has the bits of the plain result.</summary>
    /// <exception cref="MaterialsOpticalException">The output is unavailable (kind <see cref="OpticalErrorKind.Unavailable"/>).</exception>
    public double Value => Require(value);

    /// <summary>Gets the standard deviation of the output, in the unit of the output.</summary>
    /// <exception cref="MaterialsOpticalException">The output is unavailable (kind <see cref="OpticalErrorKind.Unavailable"/>).</exception>
    public double StdDev => Require(stdDev);

    /// <summary>Gets the partial derivatives of the output by each input, in the order of the plain function.</summary>
    /// <exception cref="MaterialsOpticalException">The output is unavailable (kind <see cref="OpticalErrorKind.Unavailable"/>).</exception>
    public IReadOnlyList<double> Gradient => Require(gradient);

    /// <summary>Gets the near_limit warning that names an input, or null.</summary>
    public string? Warning { get; }

    /// <inheritdoc />
    public override string ToString()
    {
        if (unavailable is not null)
        {
            return "unavailable: " + unavailable;
        }

        string text = FormattableString.Invariant($"{value:R} +/- {stdDev:R}");
        return Warning is null ? text : text + " (warning: " + Warning + ")";
    }

    private T Require<T>(T item) => unavailable is null ? item : throw MaterialsOpticalException.Unavailable(unavailable);
}

/// <summary>The outputs of an uncertain call, in the order of the C library (for example re then im).</summary>
public sealed class UncertainResult
{
    internal UncertainResult(UncertainOutput[] outputs)
    {
        Outputs = outputs;
        Warnings = outputs.Where(o => o.Warning is not null).Select(o => o.Warning!).ToArray();
    }

    /// <summary>Gets the outputs.</summary>
    public IReadOnlyList<UncertainOutput> Outputs { get; }

    /// <summary>Gets the warnings of all outputs. It is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the first output.</summary>
    public UncertainOutput First => Outputs[0];

    /// <summary>Gets the value of the first output.</summary>
    public double Value => First.Value;

    /// <summary>Gets the standard deviation of the first output.</summary>
    public double StdDev => First.StdDev;

    /// <summary>Gets the gradient of the first output.</summary>
    public IReadOnlyList<double> Gradient => First.Gradient;

    /// <summary>Gets one output.</summary>
    /// <param name="index">The zero-based output position.</param>
    public UncertainOutput this[int index] => Outputs[index];

    /// <inheritdoc />
    public override string ToString() => string.Join("; ", Outputs.Select(o => o.ToString()));
}
