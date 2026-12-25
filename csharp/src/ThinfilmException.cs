using System;
using System.Runtime.InteropServices;

namespace RiceMath.Thinfilm;

/// <summary>The kind of an error of the C library.</summary>
public enum ThinfilmErrorKind
{
    /// <summary>An input is outside its limits.</summary>
    InvalidInput = 1,

    /// <summary>The result is not a finite number or does not exist.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library stopped a failure inside the call.</summary>
    Panic = 4,

    /// <summary>Another error.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or not a number.</summary>
    BadStdDev = 6,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 7,

    /// <summary>No output is available, or an unavailable output was read.</summary>
    Unavailable = 8,
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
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

/// <summary>The error of a call. It holds the error kind and the fields of the C error detail.</summary>
public sealed class ThinfilmException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal unsafe ThinfilmException(int code, in ErrorDetail detail)
        : base(null)
    {
        Kind = KindOf(code & 255);
        ArgumentPosition = code >= 256 ? (code >> 8) - 1 : null;
        fixed (ErrorDetail* d = &detail)
        {
            Field = Marshal.PtrToStringUTF8((nint)d->Field, 32).Split('\0')[0];
            Reason = Marshal.PtrToStringUTF8((nint)d->Reason, 128).Split('\0')[0];
            uint set = d->Set;
            Expected = (set & HasExpected) != 0 ? d->Expected : null;
            Found = (set & HasFound) != 0 ? d->Found : null;
            Index = (set & HasIndex) != 0 ? d->Index : null;
            ExpectedValue = (set & HasExpectedValue) != 0 ? d->ExpectedValue : null;
            FoundValue = (set & HasFoundValue) != 0 ? d->FoundValue : null;
        }
    }

    internal ThinfilmException(ThinfilmErrorKind kind, string field, string reason, int? position = null)
        : base(null)
    {
        Kind = kind;
        ArgumentPosition = position;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public ThinfilmErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the argument that the library names, or null.</summary>
    public int? ArgumentPosition { get; }

    /// <summary>Gets the name of the argument that the library names. It is empty when none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected integer, or null when the library gives none.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found integer, or null when the library gives none.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the item index, or null when the library gives none.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected real value, or null when the library gives none.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found real value, or null when the library gives none.</summary>
    public double? FoundValue { get; }

    /// <inheritdoc />
    public override string Message =>
        Field.Length == 0 ? $"{Kind}: {Reason}" : $"{Kind}: {Field}: {Reason}";

    internal static ThinfilmErrorKind KindOf(int kind) =>
        kind is >= 1 and <= 8 ? (ThinfilmErrorKind)kind : ThinfilmErrorKind.UnknownError;
}
