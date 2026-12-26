namespace RiceMath.MaterialsOptical;

/// <summary>A complex number in double precision, such as a permittivity or n + ik.</summary>
public readonly record struct ComplexNumber(double Re, double Im);

/// <summary>A complex number in single precision.</summary>
public readonly record struct ComplexNumberF32(float Re, float Im);

/// <summary>An index n with its first and second derivative by wavelength.</summary>
public readonly record struct Derivatives(double N, double Dn, double D2n);

/// <summary>An index n with its first and second derivative by wavelength, in single precision.</summary>
public readonly record struct DerivativesF32(float N, float Dn, float D2n);

/// <summary>One row of a table: wavelength, n and k.</summary>
public readonly record struct NkRow(double Lambda, double N, double K);

/// <summary>One row of a table: wavelength, n and k, in single precision.</summary>
public readonly record struct NkRowF32(float Lambda, float N, float K);

/// <summary>The first formula of a text: its number, range in micrometres, coefficients and references.</summary>
public readonly record struct FormulaEntry(byte Formula, int Count, double MinWavelengthUm, double MaxWavelengthUm, double[] Coefficients, string References);

/// <summary>The first formula of a text, in single precision.</summary>
public readonly record struct FormulaEntryF32(byte Formula, int Count, float MinWavelengthUm, float MaxWavelengthUm, float[] Coefficients, string References);

/// <summary>A material of the built-in list, copied out of the C library.</summary>
public sealed record MaterialRecord(string Name, byte Formula, double[] Coefficients, double MinWavelengthUm, double MaxWavelengthUm, string References);

/// <summary>The kind of an error of the C library.</summary>
public enum OpticalErrorKind
{
    /// <summary>An argument is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The input is valid but the function has no value for it.</summary>
    NoValue = 2,

    /// <summary>A pointer is null.</summary>
    NullPointer = 3,

    /// <summary>The C library stopped with an internal error that it caught.</summary>
    Panic = 4,

    /// <summary>An error of a kind that this version does not know.</summary>
    Unknown = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    StdDev = 6,

    /// <summary>An output of an uncertain call has no finite single linear uncertainty.</summary>
    Unavailable = 7,
}
