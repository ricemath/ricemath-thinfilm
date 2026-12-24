using System;
using System.Collections.Generic;
using System.Globalization;

namespace RiceMath.Thinfilm;

/// <summary>A measured number: a value and its standard deviation in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. It is zero for an exact number.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact number: its standard deviation is zero.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The exact number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks that the standard deviation is a finite number that is not negative.</summary>
    /// <exception cref="ThinfilmException">The standard deviation is negative, infinite or not a number.</exception>
    public void Check()
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new ThinfilmException(ThinfilmErrorKind.BadStdDev, "std_dev", "the standard deviation must be finite and not negative");
        }
    }
}

/// <summary>A measured complex number.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
public readonly record struct MeasuredComplex(Measured Re, Measured Im)
{
    /// <summary>Makes an exact complex number.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The exact number.</returns>
    public static MeasuredComplex Exact(Complex value) => new(Measured.Exact(value.Re), Measured.Exact(value.Im));
}

/// <summary>A measured layer.</summary>
/// <param name="Index">The complex refractive index.</param>
/// <param name="Thickness">The thickness.</param>
public readonly record struct MeasuredLayer(MeasuredComplex Index, Measured Thickness)
{
    /// <summary>Makes an exact layer.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The exact layer.</returns>
    public static MeasuredLayer Exact(Layer value) => new(MeasuredComplex.Exact(value.Index), Measured.Exact(value.Thickness));
}

/// <summary>One output of a call with measured inputs.</summary>
public sealed class UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string[] warnings;
    private readonly string reason;

    internal UncertainResult(double value, double stdDev, double[] gradient, string[] warnings, bool available, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        IsAvailable = available;
        this.reason = reason;
    }

    /// <summary>Gets a value that tells if this output is available.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason why the output is unavailable. It is empty when it is available.</summary>
    public string Reason => reason;

    /// <summary>Gets the warnings (near_limit). It is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings => warnings;

    /// <summary>Gets the value, the same bits as the plain call.</summary>
    /// <exception cref="ThinfilmException">The output is unavailable.</exception>
    public double Value => Require(value);

    /// <summary>Gets the standard deviation.</summary>
    /// <exception cref="ThinfilmException">The output is unavailable.</exception>
    public double StdDev => Require(stdDev);

    /// <summary>Gets a copy of the gradient: the partial derivatives of this output by the inputs in the order of the call.</summary>
    /// <exception cref="ThinfilmException">The output is unavailable.</exception>
    public double[] Gradient
    {
        get
        {
            Require(0.0);
            return (double[])gradient.Clone();
        }
    }

    /// <inheritdoc />
    public override string ToString()
    {
        string head = IsAvailable
            ? value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture)
            : "unavailable (" + reason + ")";
        return warnings.Length == 0 ? head : head + " [" + string.Join("; ", warnings) + "]";
    }

    private double Require(double x)
    {
        if (!IsAvailable)
        {
            throw new ThinfilmException(ThinfilmErrorKind.Unavailable, "result", reason);
        }

        return x;
    }
}
