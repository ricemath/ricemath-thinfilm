using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using RiceMath.Thinfilm;

namespace Tests;

internal static class UncertainTests
{
    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double[] Numbers(string text) =>
        text.Split(';').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-9 * (1.0 + Math.Abs(b));

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(part => char.ToUpperInvariant(part[0]) + part[1..]));

    private static bool IsMeasured(Type t) => t == typeof(Measured) || t == typeof(MeasuredComplex) || t == typeof(MeasuredLayer);

    private static bool IsOther(Type t) =>
        t == typeof(float) || t == typeof(ComplexF32) || t == typeof(LayerF32) || t.Name.StartsWith("ReadOnlySpan", StringComparison.Ordinal);

    // Plain calls with double and float arguments compile with no cast, so no overload is ambiguous.
    internal static void PlainCalls()
    {
        double a = Thinfilm.BrewsterAngle(1.0, 1.5);
        float b = Thinfilm.BrewsterAngle(1.0f, 1.5f);
        double c = Thinfilm.BraggReflectance(2.3, 1.45, 4, 1.0, 1.52);
        float d = Thinfilm.BraggReflectance(2.3f, 1.45f, 4, 1.0f, 1.52f);
        double e = Thinfilm.FilmExtremumWavelength(1.0, 2.0, 275.0, 0.3, 4.0);
        double f = Thinfilm.InterfaceReflectance(Polarization.S, new Complex(1.0, 0.0), new Complex(1.5, 0.0), 0.0);
        double[] g = Thinfilm.EllipsometricAngles(new Complex(0.5, 0.1), new Complex(0.7, 0.2));
        Check(a > 0 && b > 0 && c > 0 && d > 0 && e > 0 && f > 0 && g.Length == 2, "plain calls");
        // The plain value is the value of the uncertain call, bit for bit.
        UncertainResult u = Thinfilm.BrewsterAngle(new Measured(1.0, 0.001), new Measured(1.5, 0.001));
        Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(a), "value bits");
        Console.WriteLine("C# plain calls with double and float passed");
    }

    private static MethodInfo Find(string name, bool measured)
    {
        IEnumerable<MethodInfo> all = typeof(Thinfilm).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(m => m.Name == name);
        return all.Single(m =>
        {
            Type[] t = m.GetParameters().Select(p => p.ParameterType).ToArray();
            return measured ? t.Any(IsMeasured) : !t.Any(IsMeasured) && !t.Any(IsOther);
        });
    }

    private static double Component(object plain, int index) => plain switch
    {
        double x => x,
        double[] x => x[index],
        Complex x => index == 0 ? x.Re : x.Im,
        _ => throw new InvalidOperationException("plain result type"),
    };

    internal static void Replay(string path)
    {
        int replayed = 0;
        int correlated = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            string name = Pascal(f[0]);
            int component = int.Parse(f[1], CultureInfo.InvariantCulture);
            Polarization polarization = f[2] == "P" ? Polarization.P : Polarization.S;
            double[] values = Numbers(f[3]);
            double[] spread = Numbers(f[4]);
            double rho = double.Parse(f[5], CultureInfo.InvariantCulture);
            double[] gradient = Numbers(f[6]);
            double expected = double.Parse(f[7], CultureInfo.InvariantCulture);
            MethodInfo plain = Find(name, false);
            MethodInfo uncertain = Find(name, true);
            ParameterInfo[] ps = plain.GetParameters();
            object?[] plainArgs = new object?[ps.Length];
            object?[] measuredArgs = new object?[ps.Length];
            int at = 0;
            for (int i = 0; i < ps.Length; i++)
            {
                Type type = ps[i].ParameterType;
                if (type == typeof(Polarization))
                {
                    plainArgs[i] = polarization;
                    measuredArgs[i] = polarization;
                }
                else if (type == typeof(uint))
                {
                    plainArgs[i] = 4u; // the pair count of the reference run
                    measuredArgs[i] = 4u;
                }
                else if (type == typeof(double) && i == ps.Length - 1 && name == "FilmExtremumWavelength")
                {
                    plainArgs[i] = 4.0; // the order of the reference run
                    measuredArgs[i] = 4.0;
                }
                else if (type == typeof(double))
                {
                    plainArgs[i] = values[at];
                    measuredArgs[i] = new Measured(values[at], spread[at]);
                    at++;
                }
                else if (type == typeof(Complex))
                {
                    plainArgs[i] = new Complex(values[at], values[at + 1]);
                    measuredArgs[i] = new MeasuredComplex(new Measured(values[at], spread[at]), new Measured(values[at + 1], spread[at + 1]));
                    at += 2;
                }
                else
                {
                    plainArgs[i] = new Layer(new Complex(values[at], values[at + 1]), values[at + 2]);
                    measuredArgs[i] = new MeasuredLayer(
                        new MeasuredComplex(new Measured(values[at], spread[at]), new Measured(values[at + 1], spread[at + 1])),
                        new Measured(values[at + 2], spread[at + 2]));
                    at += 3;
                }
            }

            Check(at == values.Length, f[0] + ": inputs used");
            string what = f[0] + " " + f[1] + " " + f[2] + " rho " + f[5];
            UncertainResult one;
            if (rho == 0.0)
            {
                object result = uncertain.Invoke(null, measuredArgs)!;
                one = result is UncertainResult[] many ? many[component] : (UncertainResult)result;
                object plainResult = plain.Invoke(null, plainArgs)!;
                Check(BitConverter.DoubleToInt64Bits(one.Value) == BitConverter.DoubleToInt64Bits(Component(plainResult, component)), what + " value bits");
            }
            else
            {
                // The lower-level method takes the correlation matrix: one for the diagonal, rho off it.
                var matrix = new double[values.Length * values.Length];
                for (int i = 0; i < values.Length; i++)
                {
                    for (int j = 0; j < values.Length; j++)
                    {
                        matrix[(i * values.Length) + j] = i == j ? 1.0 : rho;
                    }
                }

                // Spans cannot pass through reflection: call the shared routine of the Propagate methods.
                int kind = 0;
                double lead = 0.0;
                foreach (object? a in plainArgs)
                {
                    if (a is Polarization p)
                    {
                        kind = 1;
                        lead = (double)(int)p;
                    }
                    else if (a is uint)
                    {
                        kind = 2;
                        lead = 4.0;
                    }
                }

                if (name == "FilmExtremumWavelength")
                {
                    kind = 3;
                    lead = 4.0;
                }

                int outputs = uncertain.Invoke(null, measuredArgs) is UncertainResult[] all ? all.Length : 1;
                one = Propagation.Run(f[0], kind, lead, values.Length, outputs, values, spread, matrix, values.Select((_, i) => "input " + i).ToArray())[component];
                correlated++;
            }

            Check(Close(one.StdDev, expected), $"{what} std_dev {one.StdDev} not {expected}");
            double[] g = one.Gradient;
            Check(g.Length == gradient.Length, what + " gradient length");
            for (int i = 0; i < g.Length; i++)
            {
                Check(Close(g[i], gradient[i]), what + " gradient " + i);
            }

            replayed++;
        }

        Check(replayed >= 100 && correlated > 20, "replayed " + replayed);
        Console.WriteLine($"C# uncertain replay passed: {replayed} rows, {correlated} correlated");
    }

    internal static void Behavior()
    {
        UncertainResult exact = Thinfilm.BrewsterAngle(Measured.Exact(1.0), Measured.Exact(1.5));
        Check(exact.StdDev == 0.0 && exact.Warnings.Count == 0, "exact inputs");

        UncertainResult near = Thinfilm.BrewsterAngle(new Measured(1.0, 0.6), Measured.Exact(1.5));
        Check(near.Warnings.Count == 1 && near.Warnings[0].Contains("incident", StringComparison.Ordinal), "near_limit names the input");
        Check(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");

        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            ThinfilmException error = Throws(() => Thinfilm.BrewsterAngle(new Measured(1.0, bad), Measured.Exact(1.5)));
            Check(error.Kind == ThinfilmErrorKind.BadStdDev && error.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev");
        }

        ThinfilmException range = Throws(() => Thinfilm.BrewsterAngle(Measured.Exact(-1.0), Measured.Exact(1.5)));
        Check(range.Kind == ThinfilmErrorKind.InvalidInput, "nominal out of range is an error");

        ThinfilmException wrong = Throws(() => Thinfilm.BrewsterAnglePropagate(new[] { 1.0, 1.5 }, new[] { 0.1, 0.1 }, new[] { 1.0, 2.0, 2.0, 1.0 }));
        Check(wrong.Kind == ThinfilmErrorKind.BadCorrelation, "bad correlation");

        UncertainResult[] jump = Thinfilm.EllipsometricAngles(
            new MeasuredComplex(new Measured(-1.0, 0.001), new Measured(0.0, 0.001)),
            new MeasuredComplex(new Measured(1.0, 0.001), new Measured(0.0, 0.001)));
        Check(jump[0].IsAvailable && !jump[1].IsAvailable && jump[1].Reason.Length > 0, "jump makes one output unavailable");
        ThinfilmException unavailable = Throws(() => _ = jump[1].Value);
        Check(unavailable.Kind == ThinfilmErrorKind.Unavailable && unavailable.Message.Contains(jump[1].Reason, StringComparison.Ordinal), "read of unavailable output");
        Console.WriteLine("C# uncertain behavior passed");
    }

    private static ThinfilmException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (ThinfilmException error)
        {
            return error;
        }

        throw new InvalidOperationException("no exception");
    }
}
