using System.Runtime.InteropServices;

namespace RiceMath.Thinfilm;

/// <summary>The polarization of the light.</summary>
public enum Polarization
{
    /// <summary>S polarization.</summary>
    S = 0,

    /// <summary>P polarization.</summary>
    P = 1,
}

/// <summary>A complex number in double precision.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex(double Re, double Im);

/// <summary>A complex number in single precision.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexF32(float Re, float Im);

/// <summary>A layer in double precision.</summary>
/// <param name="Index">The complex refractive index.</param>
/// <param name="Thickness">The thickness in the length unit of the caller.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Layer(Complex Index, double Thickness);

/// <summary>A layer in single precision.</summary>
/// <param name="Index">The complex refractive index.</param>
/// <param name="Thickness">The thickness in the length unit of the caller.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LayerF32(ComplexF32 Index, float Thickness);
