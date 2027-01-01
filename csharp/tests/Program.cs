using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using RiceMath.Thinfilm;

namespace Tests;

internal sealed record Row(string Symbol, string Kinds, double[] Wire, string Expected, int Status, string Field);

internal static class Program
{
    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(part => char.ToUpperInvariant(part[0]) + part[1..]));

    private static IEnumerable<string> HeaderSymbols()
    {
        string header = File.ReadAllText("capi/include/ricemath_thinfilm.h");
        foreach (Match m in Regex.Matches(header, @"(?:int32_t|const char \*)\s*rm_thinfilm_(\w+)\(([^;]*)\);"))
        {
            string symbol = m.Groups[1].Value;
            // The forms of this language come with its own task; unknown names stay checked.
            if ((symbol.EndsWith("_ratio", StringComparison.Ordinal) || symbol.EndsWith("_i64", StringComparison.Ordinal))
                && header.Contains("rm_thinfilm_" + Regex.Replace(symbol, "_(ratio|i64)$", "") + "(", StringComparison.Ordinal))
            {
                continue;
            }
            yield return symbol;
        }
    }

    private static bool MentionsSingle(MethodInfo method)
    {
        bool Single(Type t) => t.Name.Contains("Single", StringComparison.Ordinal)
            || t.Name.Contains("F32", StringComparison.Ordinal)
            || (t.IsGenericType && t.GetGenericArguments().Any(Single))
            || (t.HasElementType && Single(t.GetElementType()!));
        return Single(method.ReturnType) || method.GetParameters().Any(p => Single(p.ParameterType));
    }

    private static void Coverage()
    {
        string page = File.ReadAllText("csharp/README.md");
        var listed = new HashSet<string>(Regex.Matches(page, @"^Not in this language:(.*)$", RegexOptions.Multiline)
            .SelectMany(m => Regex.Matches(m.Groups[1].Value, @"[A-Za-z_][A-Za-z0-9_]*").Select(w => w.Value.ToLowerInvariant())));
        MethodInfo[] methods = typeof(Thinfilm).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        foreach (string symbol in HeaderSymbols())
        {
            count++;
            if (symbol is "error_kind" or "error_kind_name" or "version")
            {
                Check(methods.Any(m => m.Name == Pascal(symbol)) || listed.Contains(symbol), "no method for " + symbol);
                continue;
            }

            bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(single ? symbol[..^4] : symbol);
            bool found = methods.Any(m => m.Name == name && MentionsSingle(m) == single);
            bool excused = listed.Contains(symbol) || listed.Contains(symbol.Replace("_", string.Empty));
            Check(found || excused, "neither a method nor a reason for " + symbol);
        }

        Check(count > 100, "header was not parsed");
        Check(HeaderSymbols().Where(s => !s.StartsWith("error", StringComparison.Ordinal) && s != "version").All(s => Dispatch.Table.ContainsKey("rm_thinfilm_" + s)), "replay table lacks a function");
        Console.WriteLine($"C# header coverage: {count} exports");
    }

    private static List<Row> Load(string path)
    {
        string source = File.ReadAllText("wasm/src/lib.rs");
        string names = source.Split("names! {", 2)[1].Split('}', 2)[0];
        var order = Regex.Matches(names, "c\"(\\w+)\"").Select(m => m.Groups[1].Value).ToList();
        var rows = new List<Row>();
        var seen = new HashSet<string>();
        bool ended = false;
        foreach (string line in File.ReadAllLines(path))
        {
            Check(!ended, "row after END");
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                Check(int.Parse(line[4..], CultureInfo.InvariantCulture) == rows.Count, "END count differs");
                ended = true;
                continue;
            }

            string[] c = line.Split('\t');
            Check(c.Length == 8 && c[0] == "R", "bad fixture row");
            bool single = c[1] == "f32";
            Check(single || c[1] == "f64", "bad precision");
            string symbol = "rm_thinfilm_" + order[int.Parse(c[2], CultureInfo.InvariantCulture)] + (single ? "_f32" : string.Empty);
            Check(Dispatch.Table.TryGetValue(symbol, out var entry), "unbound fixture function " + symbol);
            double[] wire = c[4] == "-" ? [] : c[4].Split(';').Select(w => BitConverter.Int64BitsToDouble((long)ulong.Parse(w, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();
            int status = int.Parse(c[6], CultureInfo.InvariantCulture);
            int position = status >> 8;
            int slice = entry.Kinds.IndexOf('M', StringComparison.Ordinal);
            string bare = symbol.Replace("rm_thinfilm_", string.Empty).Replace("_f32", string.Empty);
            if (bare is "stack_layer_absorptance" or "stack_flux_at" or "stack_absorption_density" && position > 6)
            {
                status &= 255;
            }
            else if (slice >= 0 && position > slice + 1)
            {
                status += 256;
            }

            rows.Add(new Row(symbol, entry.Kinds, wire, c[5], status, c[7]));
            seen.Add(symbol);
        }

        Check(ended, "no END line");
        Check(seen.SetEquals(Dispatch.Table.Keys), "fixture stream lacks a function");
        return rows;
    }

    private static void Replay(Row row)
    {
        try
        {
            string actual = Dispatch.Table[row.Symbol].Call(row.Wire);
            Check(row.Status == 0, row.Symbol + " expected a failure");
            Check(actual == row.Expected, $"{row.Symbol} result {actual} expected {row.Expected}");
        }
        catch (ThinfilmException error)
        {
            Check((int)error.Kind == (row.Status & 255), $"{row.Symbol} kind {error.Kind} expected {row.Status & 255}: {error.Message} pos {error.ArgumentPosition} wire {string.Join(',', row.Wire)}");
            Check((error.ArgumentPosition ?? -1) + 1 == row.Status >> 8, $"{row.Symbol} position {error.ArgumentPosition} expected {(row.Status >> 8) - 1}");
            Check((error.Field.Length == 0 ? "-" : error.Field) == row.Field, $"{row.Symbol} field {error.Field} expected {row.Field}");
            Check(error.Message.Contains(error.Kind.ToString(), StringComparison.Ordinal) && error.Reason.Trim().Length > 0, "missing error explanation");
        }
    }

    private static void Expect<TException>(Action action)
        where TException : Exception
    {
        try
        {
            action();
        }
        catch (TException)
        {
            return;
        }

        throw new InvalidOperationException("input was accepted");
    }

    private static void Errors()
    {
        try
        {
            Thinfilm.BrewsterAngle(-1.0, 1.5);
            throw new InvalidOperationException("negative index accepted");
        }
        catch (ThinfilmException error)
        {
            Check(error.Kind == ThinfilmErrorKind.InvalidInput && error.Field == "incident" && error.ArgumentPosition == 0, "error kind and field");
            Check(Thinfilm.ErrorKind(0x101) == ThinfilmErrorKind.InvalidInput && Thinfilm.ErrorKindName(1) == "invalid_input", "error utilities");
        }

        Expect<ThinfilmException>(() => Thinfilm.StackLayerAbsorptance(Polarization.S, 1.0, [], new Complex(1.5, 0), 550, 0, 0));
        Expect<ThinfilmException>(() => Thinfilm.BraggReflectance(-2.0f, 1.5f, 2, 1.0f, 1.5f));
        Expect<ArgumentException>(() => Thinfilm.Chromaticity(new double[2]));
        Expect<ArgumentException>(() => Thinfilm.Cielab(new double[4], new double[3]));
        Expect<ArgumentException>(() => Thinfilm.Tristimulus(new double[2], new double[1], new double[2], new double[2]));
        double[] xyz = [1, 2, 3];
        double[] before = (double[])xyz.Clone();
        Thinfilm.Chromaticity(xyz);
        Check(xyz.SequenceEqual(before), "input mutated");
        Check(Thinfilm.Version().Length > 0 && Thinfilm.BrewsterAngle(1.0, 1.5) > 0, "process did not recover");
    }

    private static void Threads(List<Row> rows)
    {
        using var barrier = new Barrier(4);
        var tasks = new List<Task>();
        for (int worker = 0; worker < 4; worker++)
        {
            int offset = worker;
            tasks.Add(Task.Factory.StartNew(
                () =>
                {
                    barrier.SignalAndWait(TimeSpan.FromSeconds(5));
                    for (int i = offset; i < rows.Count; i += 4)
                    {
                        Replay(rows[i]);
                    }

                    Errors();
                },
                TaskCreationOptions.LongRunning));
        }

        Check(Task.WaitAll(tasks.ToArray(), TimeSpan.FromSeconds(45)), "threads timed out");
        Console.WriteLine("C# four-thread replay passed");
    }

    private static void Page()
    {
        string page = File.ReadAllText("csharp/README.md");
        foreach (string symbol in HeaderSymbols().Where(s => !s.EndsWith("_f32", StringComparison.Ordinal)))
        {
            Check(page.Contains("### " + Pascal(symbol), StringComparison.Ordinal), "undocumented " + symbol);
        }

        string source = File.ReadAllText("csharp/tests/Example.cs");
        Check(page.Contains("```csharp\n" + source + "```", StringComparison.Ordinal), "README example differs from the tested source");
        TextWriter previous = Console.Out;
        var buffer = new StringWriter { NewLine = "\n" };
        Console.SetOut(buffer);
        try
        {
            Examples.Example.Main();
        }
        finally
        {
            Console.SetOut(previous);
        }

        Check(page.Contains("```text\n" + buffer + "```", StringComparison.Ordinal), "README output differs");
        Check(page.Contains("```csharp\n" + File.ReadAllText("csharp/tests/ExampleUncertain.cs") + "```", StringComparison.Ordinal), "README uncertain example differs from the tested source");
        buffer = new StringWriter { NewLine = "\n" };
        Console.SetOut(buffer);
        try
        {
            Examples.ExampleUncertain.Main();
        }
        finally
        {
            Console.SetOut(previous);
        }

        Check(page.Contains("```text\n" + buffer + "```", StringComparison.Ordinal), "README uncertain output differs");
        Console.WriteLine("C# user page and example passed");
    }

    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!, [typeof(Program).Assembly.Location, "--loader-probe"])
        {
            RedirectStandardOutput = true,
        };
        info.Environment["RICEMATH_THINFILM_LIB"] = "/nonexistent/none.so";
        using Process process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
#if PACKAGE_TEST
        // The package holds the library: a bad variable falls back to runtimes/RID/native.
        Check(process.ExitCode == 2 && output.StartsWith("loaded ", StringComparison.Ordinal), "package fallback: " + output);
#else
        Check(process.ExitCode == 0 && output.Contains("RICEMATH_THINFILM_LIB", StringComparison.Ordinal) && output.Contains("ricemath_thinfilm_capi", StringComparison.Ordinal), "loader message: " + output);
#endif
        Console.WriteLine("C# loader message passed");
    }

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--loader-probe")
        {
            try
            {
#if PACKAGE_TEST
                Console.WriteLine("loaded " + Thinfilm.Version());
                return 2;
#else
                Thinfilm.Version();
                return 1;
#endif
            }
            catch (DllNotFoundException error)
            {
                Console.WriteLine(error.Message);
                return 0;
            }
        }

        try
        {
            Check(args.Length == 1, "usage: Tests <fixture results file>");
            Coverage();
            List<Row> rows = Load(args[0]);
            foreach (Row row in rows)
            {
                Replay(row);
            }

            Console.WriteLine($"C# replay passed: {rows.Count} rows");
            Errors();
            Console.WriteLine("C# errors passed");
            UncertainTests.PlainCalls();
            UncertainTests.Replay("tests/data/uncertain_reference.tsv");
            UncertainTests.Behavior();
            Threads(rows);
            Page();
            Loader();
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("FAIL: " + error);
            return 1;
        }
    }
}
