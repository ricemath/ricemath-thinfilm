Imports System
Imports System.Globalization
Imports RiceMath.Thinfilm

Namespace Examples
    Public Module Example
        Public Sub Main()
            Dim reflected As Double = Thinfilm.InterfaceReflectance(
                Polarization.S, New Complex(1.0, 0.0), New Complex(1.5, 0.0), 0.0)
            Console.WriteLine("Reflectance: " & reflected.ToString("F6", CultureInfo.InvariantCulture))
            Try
                Thinfilm.BrewsterAngle(-1.0, 1.5)
            Catch failure As ThinfilmException
                Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field)
            End Try
        End Sub
    End Module
End Namespace
