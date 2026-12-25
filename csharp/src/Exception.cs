using System.Text;

namespace RiceMath.MaterialsOptical;

/// <summary>The one exception of the library. It carries the error kind and the fields of the C error detail.</summary>
public sealed class MaterialsOpticalException : Exception
{
    internal MaterialsOpticalException(OpticalErrorKind kind, int? parameterPosition, string field, string reason,
        ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        ParameterPosition = parameterPosition;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the error kind.</summary>
    public OpticalErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the faulty argument in the C signature, when the library names one.</summary>
    public int? ParameterPosition { get; }

    /// <summary>Gets the name of the faulty argument, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count found, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the faulty element, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value found, when the library gives one.</summary>
    public double? FoundValue { get; }

    internal static unsafe MaterialsOpticalException FromCode(int code, NativeDetail detail)
    {
        int kindCode = code & 0xFF;
        var kind = kindCode is >= 1 and <= 5 ? (OpticalErrorKind)kindCode : OpticalErrorKind.Unknown;
        int? position = code >= 256 ? (code >> 8) - 1 : null;
        string field = Text(detail.Field, 32);
        if (kind == OpticalErrorKind.InvalidInput && field == "std_dev")
        {
            kind = OpticalErrorKind.StdDev;
        }

        string reason = Text(detail.Reason, 128);
        uint set = detail.Set;
        return new MaterialsOpticalException(
            kind,
            position,
            field,
            reason,
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null);
    }

    internal static MaterialsOpticalException InvalidArgument(string field, string reason, ulong? expected = null, ulong? found = null)
        => new(OpticalErrorKind.InvalidInput, null, field, reason, expected, found, null, null, null);

    internal static MaterialsOpticalException StdDev(string reason, int? position = null)
        => new(OpticalErrorKind.StdDev, position, "std_dev", reason, null, null, null, null, null);

    internal static MaterialsOpticalException Unavailable(string reason)
        => new(OpticalErrorKind.Unavailable, null, "output", reason, null, null, null, null, null);

    private static unsafe string Text(byte* bytes, int capacity)
    {
        int length = 0;
        while (length < capacity && bytes[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(bytes, length);
    }
}

internal static class Check
{
    internal static void Multiple(int length, int width, string name)
    {
        if (length % width != 0)
        {
            throw MaterialsOpticalException.InvalidArgument(name, $"the length must be a multiple of {width}", (ulong)width, (ulong)length);
        }
    }

    internal static void Exact(int length, int width, string name)
    {
        if (length != width)
        {
            throw MaterialsOpticalException.InvalidArgument(name, $"the length must be {width}", (ulong)width, (ulong)length);
        }
    }
}
