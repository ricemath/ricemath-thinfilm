Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Thinfilm

Namespace VbTests
    Public Module Program
        Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

        Private Sub Check(condition As Boolean, message As String)
            If Not condition Then
                Throw New InvalidOperationException(message)
            End If
        End Sub

        Private Function Hex(value As Double) As String
            Return BitConverter.DoubleToInt64Bits(value).ToString("x16", Inv)
        End Function

        Private Function Join(ParamArray values() As Double) As String
            Dim parts As New List(Of String)()
            For Each v As Double In values
                parts.Add(Hex(v))
            Next
            Return String.Join(";", parts)
        End Function

        Private Function Wire(text As String) As Double()
            Dim result As New List(Of Double)()
            If text <> "-" Then
                For Each w As String In text.Split(";"c)
                    Dim bits As ULong = ULong.Parse(w, NumberStyles.HexNumber, Inv)
                    result.Add(BitConverter.UInt64BitsToDouble(bits))
                Next
            End If
            Return result.ToArray()
        End Function

        ' Row of the replay data: symbol, precision, wire values, expected text, status and field.
        Private Class Row
            Public Symbol As String = ""
            Public Single32 As Boolean
            Public Values() As Double = Array.Empty(Of Double)()
            Public Expected As String = ""
            Public Status As Integer
            Public Field As String = ""
        End Class

        Private Function Load(path As String) As List(Of Row)
            Dim source As String = File.ReadAllText("wasm/src/lib.rs")
            Dim names As String = source.Split({"names! {"}, 2, StringSplitOptions.None)(1).Split("}"c)(0)
            Dim order As New List(Of String)()
            For Each m As Match In Regex.Matches(names, "c""(\w+)""")
                order.Add(m.Groups(1).Value)
            Next
            Dim rows As New List(Of Row)()
            For Each line As String In File.ReadAllLines(path)
                If line.StartsWith("END ", StringComparison.Ordinal) Then
                    Check(Integer.Parse(line.Substring(4), Inv) = rows.Count, "END count differs")
                    Continue For
                End If
                Dim c() As String = line.Split(ControlChars.Tab)
                Check(c.Length = 8 AndAlso c(0) = "R", "bad replay row")
                Dim r As New Row()
                r.Single32 = (c(1) = "f32")
                r.Symbol = order(Integer.Parse(c(2), Inv))
                r.Values = Wire(c(4))
                r.Expected = c(5)
                r.Status = Integer.Parse(c(6), Inv)
                r.Field = c(7)
                rows.Add(r)
            Next
            Return rows
        End Function

        Private Function Call_(r As Row) As String
            Dim v() As Double = r.Values
            Select Case r.Symbol
                Case "brewster_angle"
                    If r.Single32 Then
                        Return Join(CDbl(Thinfilm.BrewsterAngle(CSng(v(0)), CSng(v(1)))))
                    End If
                    Return Join(Thinfilm.BrewsterAngle(v(0), v(1)))
                Case "interface_reflectance"
                    Dim pol As Polarization = If(CInt(v(0)) = 0, Polarization.S, Polarization.P)
                    Return Join(Thinfilm.InterfaceReflectance(pol, New Complex(v(1), v(2)), New Complex(v(3), v(4)), v(5)))
                Case "chromaticity"
                    Dim input() As Double = {v(0), v(1), v(2)}
                    Return Join(Thinfilm.Chromaticity(input))
                Case Else
                    Throw New InvalidOperationException("no call for " & r.Symbol)
            End Select
        End Function

        ' Compares each replay row of the forms: numbers only, Single, array and structure.
        Private Sub Replay(rows As List(Of Row))
            Dim ok As Integer = 0
            Dim rejected As Integer = 0
            For Each r As Row In rows
                If r.Symbol <> "brewster_angle" AndAlso r.Symbol <> "interface_reflectance" AndAlso r.Symbol <> "chromaticity" Then
                    Continue For
                End If
                If r.Single32 AndAlso r.Symbol <> "brewster_angle" Then
                    Continue For
                End If
                If r.Status = 0 Then
                    Check(Call_(r) = r.Expected, r.Symbol & " result differs from the replay data")
                    ok += 1
                Else
                    Try
                        Call_(r)
                        Throw New InvalidOperationException(r.Symbol & " accepted a rejected input")
                    Catch failure As ThinfilmException
                        Check(CInt(failure.Kind) = (r.Status And 255), r.Symbol & " kind " & failure.Kind.ToString())
                        Check(If(failure.Field.Length = 0, "-", failure.Field) = r.Field, r.Symbol & " field " & failure.Field)
                        rejected += 1
                    End Try
                End If
            Next
            Check(ok > 10 AndAlso rejected > 0, "too few rows replayed")
            Console.WriteLine("Visual Basic replay passed: " & ok & " results, " & rejected & " rejected")
        End Sub

        Private Sub Errors()
            Try
                Thinfilm.BrewsterAngle(-1.0, 1.5)
                Throw New InvalidOperationException("negative index accepted")
            Catch failure As ThinfilmException
                Check(failure.Kind = ThinfilmErrorKind.InvalidInput, "error kind")
                Check(failure.Field = "incident", "error field")
                Check(failure.ArgumentPosition.HasValue AndAlso failure.ArgumentPosition.Value = 0, "error position")
                Check(failure.Reason.Trim().Length > 0, "error reason")
            End Try
            Check(Thinfilm.BrewsterAngle(1.0, 1.5) > 0.0, "process did not recover")
            Console.WriteLine("Visual Basic errors passed")
        End Sub

        Private Function Close(a As Double, b As Double) As Boolean
            Return Math.Abs(a - b) <= 1.0E-9 * (1.0 + Math.Abs(b))
        End Function

        Private Function Numbers(text As String) As Double()
            Dim result As New List(Of Double)()
            For Each w As String In text.Split(";"c)
                result.Add(Double.Parse(w, Inv))
            Next
            Return result.ToArray()
        End Function

        ' Measured numbers: the rows of brewster_angle of the reference data, at the tolerance of the C# test.
        Private Sub Uncertain(path As String)
            Dim count As Integer = 0
            For Each line As String In File.ReadLines(path)
                If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then
                    Continue For
                End If
                Dim f() As String = line.Split(ControlChars.Tab)
                If f(0) <> "brewster_angle" OrElse Double.Parse(f(5), Inv) <> 0.0 Then
                    Continue For
                End If
                Dim values() As Double = Numbers(f(3))
                Dim spread() As Double = Numbers(f(4))
                Dim gradient() As Double = Numbers(f(6))
                Dim expected As Double = Double.Parse(f(7), Inv)
                Dim result As UncertainResult = Thinfilm.BrewsterAngle(
                    New Measured(values(0), spread(0)), New Measured(values(1), spread(1)))
                Check(Close(result.StdDev, expected), "std dev " & result.StdDev.ToString("R", Inv))
                Check(result.Gradient.Length = gradient.Length, "gradient length")
                For i As Integer = 0 To gradient.Length - 1
                    Check(Close(result.Gradient(i), gradient(i)), "gradient " & i)
                Next
                Check(BitConverter.DoubleToInt64Bits(result.Value) = BitConverter.DoubleToInt64Bits(Thinfilm.BrewsterAngle(values(0), values(1))), "value bits")
                count += 1
            Next
            Check(count > 0, "no uncertain row replayed")
            Dim bad As ThinfilmException = Nothing
            Try
                Thinfilm.BrewsterAngle(New Measured(1.0, -1.0), Measured.Exact(1.5))
            Catch failure As ThinfilmException
                bad = failure
            End Try
            Check(bad IsNot Nothing AndAlso bad.Kind = ThinfilmErrorKind.BadStdDev, "bad standard deviation")
            Console.WriteLine("Visual Basic uncertain replay passed: " & count & " rows")
        End Sub

        Private Function VbName(symbol As String) As String
            Dim parts As New List(Of String)()
            For Each p As String In symbol.Split("_"c)
                parts.Add(Char.ToUpperInvariant(p(0)) & p.Substring(1))
            Next
            Return String.Concat(parts)
        End Function

        ' Each function name of the page must exist in the assembly.
        Private Sub Page()
            Dim page As String = File.ReadAllText("vb/README.md")
            page = page.Substring(0, page.IndexOf("## Release notes", StringComparison.Ordinal))
            Dim methods() As MethodInfo = GetType(Global.RiceMath.Thinfilm.Thinfilm).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            Dim known As New HashSet(Of String)()
            For Each m As MethodInfo In methods
                known.Add(m.Name)
            Next
            Dim count As Integer = 0
            For Each m As Match In Regex.Matches(page, "^### (\w+)", RegexOptions.Multiline)
                Check(known.Contains(m.Groups(1).Value), "the page names a function that the assembly lacks: " & m.Groups(1).Value)
                count += 1
            Next
            Check(count > 50, "the page has too few functions")
            Check(VbName("brewster_angle") = "BrewsterAngle", "name rule")
            Console.WriteLine("Visual Basic page passed: " & count & " functions")
        End Sub

        Public Function Main(args() As String) As Integer
            Try
                Check(args.Length = 2, "usage: tests <replay data> <uncertain data>")
                Replay(Load(args(0)))
                Errors()
                Uncertain(args(1))
                Page()
                Return 0
            Catch failure As Exception
                Console.Error.WriteLine("FAIL: " & failure.ToString())
                Return 1
            End Try
        End Function
    End Module
End Namespace
