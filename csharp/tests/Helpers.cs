using System;
using System.Globalization;
using System.Linq;
using RiceMath.Thinfilm;

namespace Tests;

internal static partial class Dispatch
{
    private static string Hex(double value) =>
        BitConverter.DoubleToInt64Bits(value).ToString("x16", CultureInfo.InvariantCulture);

    private static string Join(params double[] values) => string.Join(';', values.Select(Hex));

    private static double[] Take(double[] wire, ref int offset, int count)
    {
        double[] part = wire[offset..(offset + count)];
        offset += count;
        return part;
    }

    private static float[] TakeF(double[] wire, ref int offset, int count) =>
        Take(wire, ref offset, count).Select(v => (float)v).ToArray();

    private static string Enc(double value) => Join(value);

    private static string Enc(float value) => Join(value);

    private static string Enc(Complex value) => Join(value.Re, value.Im);

    private static string Enc(ComplexF32 value) => Join(value.Re, value.Im);

    private static string Enc(double[] values) => Join(values);

    private static string Enc(float[] values) => Join(values.Select(v => (double)v).ToArray());
}
