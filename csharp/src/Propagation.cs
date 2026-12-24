using System;
using System.Collections.Concurrent;
using System.Runtime.InteropServices;

namespace RiceMath.Thinfilm;

internal static unsafe class Propagation
{
    private static readonly ConcurrentDictionary<string, nint> Exports = new();
    private static nint handle;

    internal static void Put(Measured x, Span<double> v, Span<double> s, ref int at)
    {
        x.Check();
        v[at] = x.Value;
        s[at] = x.StdDev;
        at++;
    }

    internal static void Put(MeasuredComplex x, Span<double> v, Span<double> s, ref int at)
    {
        Put(x.Re, v, s, ref at);
        Put(x.Im, v, s, ref at);
    }

    internal static void Put(MeasuredLayer x, Span<double> v, Span<double> s, ref int at)
    {
        Put(x.Index, v, s, ref at);
        Put(x.Thickness, v, s, ref at);
    }

    private static nint Export(string name)
    {
        if (handle == 0)
        {
            handle = NativeLibrary.Load("ricemath_thinfilm_capi", typeof(Native).Assembly, null);
        }

        return Exports.GetOrAdd(name, n => NativeLibrary.GetExport(handle, n));
    }

    internal static UncertainResult[] Run(string name, int leadKind, double lead, int n, int outputs, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation, string[] names)
    {
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new ArgumentException($"values and stdDevs must each have {n} entries");
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new ArgumentException($"correlation must be empty or have {n * n} entries");
        }

        double[] outValue = new double[outputs];
        double[] outStd = new double[outputs];
        int[] notes = new int[outputs];
        double[] grad = new double[outputs * n];
        ErrorDetail detail = default;
        nint f = Export("rm_thinfilm_" + name + "_propagate");
        int code;
        fixed (double* pv = values)
        fixed (double* ps = stdDevs)
        fixed (double* pc = correlation)
        fixed (double* po = outValue)
        fixed (double* pos = outStd)
        fixed (int* pn = notes)
        fixed (double* pg = grad)
        {
            double* corr = correlation.Length == 0 ? null : pc;
            code = leadKind switch
            {
                0 => ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)f)(pv, ps, corr, po, pos, pn, pg, &detail),
                3 => ((delegate* unmanaged[Cdecl]<double, double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)f)(lead, pv, ps, corr, po, pos, pn, pg, &detail),
                _ => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)f)(unchecked((int)(uint)lead), pv, ps, corr, po, pos, pn, pg, &detail),
            };
        }

        if (code != 0)
        {
            throw new ThinfilmException(code, in detail);
        }

        UncertainResult[] results = new UncertainResult[outputs];
        for (int i = 0; i < outputs; i++)
        {
            string text = notes[i] == 0 ? string.Empty : NoteText(notes[i], names);
            bool unavailable = (notes[i] & 255) == 2;
            results[i] = new UncertainResult(
                outValue[i],
                outStd[i],
                grad.AsSpan(i * n, n).ToArray(),
                notes[i] == 0 || unavailable ? Array.Empty<string>() : new[] { text },
                !unavailable,
                unavailable ? text : string.Empty);
        }

        return results;
    }

    private static string NoteText(int note, string[] names)
    {
        delegate* unmanaged[Cdecl]<int, byte*> f = (delegate* unmanaged[Cdecl]<int, byte*>)Export("rm_thinfilm_uncertain_note_text");
        string text = Marshal.PtrToStringUTF8((nint)f(note)) ?? string.Empty;
        int position = (note >> 8) - 1;
        return position >= 0 && position < names.Length ? text + " [input " + names[position] + "]" : text;
    }
}
