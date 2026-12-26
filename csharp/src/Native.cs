using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.MaterialsOptical;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplex
{
    public double Re;
    public double Im;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeComplex32
{
    public float Re;
    public float Im;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeFormulaEntry
{
    public byte Formula;
    public fixed double Range[2];
    public fixed double Coefficients[17];
    public nuint Count;
    public byte* References;
    public nuint ReferencesLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeFormulaEntry32
{
    public byte Formula;
    public fixed float Range[2];
    public fixed float Coefficients[17];
    public nuint Count;
    public byte* References;
    public nuint ReferencesLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeMaterial
{
    public byte* Name;
    public nuint NameLen;
    public byte Formula;
    public double* Coefficients;
    public nuint CoefficientsLen;
    public fixed double Range[2];
    public byte* References;
    public nuint ReferencesLen;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeOptionalMaterial
{
    public NativeMaterial Value;
    public int Present;
}

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_materials_optical_capi";
    internal const string Variable = "RICEMATH_MATERIALS_OPTICAL_LIB";

    static Native()
    {
        try
        {
            NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
        }
        catch (InvalidOperationException)
        {
            // Another resolver of this assembly exists already; it is the caller's choice.
        }
    }

    internal static readonly Lazy<nint> Handle = new(() => Resolve(Lib, typeof(Native).Assembly, null));

    internal static nint NoteText(int note)
    {
        nint address = NativeLibrary.GetExport(Handle.Value, "rm_materials_optical_note_text");
        return ((delegate* unmanaged<int, nint>)address)(note);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Lib + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib" : "lib" + Lib + ".so";
    }

    private static string PackageRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            var other => other.ToString().ToLowerInvariant(),
        };
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return 0;
        }

        string file = FileName();
        string? fromVariable = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(fromVariable))
        {
            if (NativeLibrary.TryLoad(fromVariable, out nint handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"The file named by the environment variable {Variable} ({fromVariable}) cannot be loaded. Expected file name: {file}.");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", PackageRid(), "native", file);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint packagedHandle))
        {
            return packagedHandle;
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out nint systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException($"The C library {file} was not found. Set the environment variable {Variable} to the full path of {file}, or put {file} in the library search path.");
    }
}
