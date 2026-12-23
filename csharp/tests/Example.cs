using System;
using System.Globalization;
using RiceMath.Thinfilm;

namespace Examples;

public static class Example
{
    public static void Main()
    {
        double reflected = Thinfilm.InterfaceReflectance(
            Polarization.S, new Complex(1.0, 0.0), new Complex(1.5, 0.0), 0.0);
        Console.WriteLine("Reflectance: " + reflected.ToString("F6", CultureInfo.InvariantCulture));
        try
        {
            Thinfilm.BrewsterAngle(-1.0, 1.5);
        }
        catch (ThinfilmException error)
        {
            Console.WriteLine(error.Kind + ": " + error.Field);
        }
    }
}
