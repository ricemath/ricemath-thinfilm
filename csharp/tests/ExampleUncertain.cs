using System;
using System.Globalization;
using RiceMath.Thinfilm;

namespace Examples;

public static class ExampleUncertain
{
    public static void Main()
    {
        double plain = Thinfilm.BrewsterAngle(1.0, 1.5);
        Console.WriteLine("Plain: " + plain.ToString("F6", CultureInfo.InvariantCulture));
        UncertainResult measured = Thinfilm.BrewsterAngle(new Measured(1.0, 0.001), new Measured(1.5, 0.001));
        Console.WriteLine("Uncertain: " + measured.Value.ToString("F6", CultureInfo.InvariantCulture)
            + " +/- " + measured.StdDev.ToString("F6", CultureInfo.InvariantCulture));
        UncertainResult near = Thinfilm.BrewsterAngle(new Measured(1.0, 0.6), Measured.Exact(1.5));
        Console.WriteLine("Warnings: " + near.Warnings.Count);
    }
}
