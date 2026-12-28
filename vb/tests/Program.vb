Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.MaterialsOptical

' Visual Basic checks of the C# assembly: one function of each form, replayed against the data of the C# tests.
Module Program
    Private failures As Integer

    Function Main(args As String()) As Integer
        Run("numbers only: photon_energy_ev", AddressOf NumbersOnly)
        Run("Single: photon_energy_ev", AddressOf SingleForm)
        Run("array: cauchy", AddressOf ArrayForm)
        Run("structure: drude", AddressOf StructureForm)
        Run("record: find and material", AddressOf RecordForm)
        Run("measured number: photon_energy_ev and absorption_coefficient", AddressOf MeasuredForm)
        Run("rejected input has kind and field", AddressOf Rejected)
        Run("each function name of the page exists", AddressOf PageNames)
        Console.WriteLine(If(failures = 0, "vb tests: all passed", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch e As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.ToString())
        End Try
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Num(text As String) As Double
        Select Case text
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case "nan", "-nan"
                Return Double.NaN
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Nums(text As String) As Double()
        If text.Length = 0 OrElse text = "-" Then
            Return New Double() {}
        End If
        Return text.Split(","c).Select(AddressOf Num).ToArray()
    End Function

    ' The rows of one function in a tsv file of the C# tests: the columns of the line.
    Private Function Rows(path As String, [function] As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadLines(path)
            If line.Length > 0 AndAlso line(0) <> "#"c Then
                Dim f As String() = line.Split(ControlChars.Tab)
                If f(0) = [function] Then
                    result.Add(f)
                End If
            End If
        Next
        Check(result.Count > 0, "no row of " & [function] & " in " & path)
        Return result
    End Function

    Private Function Bound(f As String(), isSingle As Boolean, i As Integer) As Double
        Dim eps As Double = If(isSingle, Math.Pow(2, -23), Math.Pow(2, -52))
        Dim tiny As Double = If(isSingle, CDbl(BitConverter.Int32BitsToSingle(&H800000)), BitConverter.Int64BitsToDouble(&H10000000000000L))
        Return Double.Parse(f(5), CultureInfo.InvariantCulture) * (eps * Nums(f(4))(i) + tiny)
    End Function

    Private Sub CheckError(e As MaterialsOpticalException, expected As String)
        Dim parts As String() = expected.Split(":"c)
        Dim kind As OpticalErrorKind = If(parts(0) = "NoValue", OpticalErrorKind.NoValue, OpticalErrorKind.InvalidInput)
        Check(e.Kind = kind, expected & " got " & e.Message)
        If parts.Length = 2 Then
            Check(e.Field = parts(1), expected & " got " & e.Message)
        End If
    End Sub

    Private Sub Compare(label As String, actual As Double(), f As String(), isSingle As Boolean)
        Dim oracle As Double() = Nums(f(3))
        Check(actual.Length = oracle.Length, label & ": result length")
        For i As Integer = 0 To actual.Length - 1
            Check(Double.IsFinite(actual(i)) AndAlso Math.Abs(actual(i) - oracle(i)) <= Bound(f, isSingle, i),
                  label & " " & f(1) & " -> " & actual(i).ToString("R", CultureInfo.InvariantCulture) & " expected " & oracle(i).ToString("R", CultureInfo.InvariantCulture))
        Next
    End Sub

    Private Sub Replay(path As String, [function] As String, isSingle As Boolean, call_ As Func(Of Double(), Double()))
        Dim ok As Integer = 0
        Dim rejected As Integer = 0
        For Each f As String() In Rows(path, [function])
            Try
                Dim actual As Double() = call_(Nums(f(1)))
                Check(f(2) = "-", "expected an error: " & f(1))
                Compare([function], actual, f, isSingle)
                ok += 1
            Catch e As MaterialsOpticalException
                Check(f(2) <> "-", "unexpected " & e.Message)
                CheckError(e, f(2))
                rejected += 1
            End Try
        Next
        Check(ok >= 3, [function] & ": too few rows replayed")
    End Sub

    Private Sub NumbersOnly()
        Replay("tests/fixtures/values.tsv", "photon_energy_ev", False, Function(a) New Double() {Optical.PhotonEnergyEv(a(0))})
    End Sub

    Private Sub SingleForm()
        Replay("tests/fixtures/values_f32.tsv", "photon_energy_ev", True, Function(a) New Double() {CDbl(Optical.PhotonEnergyEv(CSng(a(0))))})
    End Sub

    Private Sub ArrayForm()
        Replay("tests/fixtures/values.tsv", "cauchy", False,
               Function(a)
                   Dim terms As Double() = a.Skip(2).ToArray()
                   Return New Double() {Optical.Cauchy(a(0), a(1), terms)}
               End Function)
    End Sub

    Private Sub StructureForm()
        Replay("tests/fixtures/values.tsv", "drude", False,
               Function(a)
                   Dim z As ComplexNumber = Optical.Drude(a(0), a(1), a(2), a(3))
                   Return New Double() {z.Re, z.Im}
               End Function)
    End Sub

    Private Sub RecordForm()
        Dim findRows As List(Of String()) = Rows("tests/fixtures/exact.tsv", "find")
        Dim found As Integer = 0
        For Each f As String() In findRows
            Dim m As MaterialRecord = Optical.Find(f(1).Replace("\\", "\"))
            If f(3) = "none" Then
                Check(m Is Nothing, "find " & f(1) & " should find nothing")
            Else
                Check(m IsNot Nothing, "find " & f(1) & " found nothing")
                Check(Optical.Material(CULng(f(3))).Name = m.Name, "find " & f(1) & " names another material")
                found += 1
            End If
        Next
        Check(found > 0, "no material found")
    End Sub

    Private Function Near(actual As Double, expected As Double, tolerance As Double, floor As Double) As Boolean
        Return Math.Abs(actual - expected) <= Math.Max(tolerance * Math.Abs(expected), floor)
    End Function

    Private Sub MeasuredForm()
        Dim count As Integer = 0
        For Each name As String In New String() {"photon_energy_ev_u", "absorption_coefficient_u"}
            For Each f As String() In Rows("tests/data/uncertain_reference.tsv", name)
                If f(0) = "function" Then
                    Continue For
                End If
                Dim a As Double() = Nums(f(2))
                Dim s As Double() = Nums(f(3))
                Dim tol As Double = Double.Parse(f(8), CultureInfo.InvariantCulture)
                Dim r As UncertainResult
                If a.Length = 1 Then
                    r = Optical.PhotonEnergyEv(New Measured(a(0), s(0)))
                Else
                    r = Optical.AbsorptionCoefficient(New Measured(a(0), s(0)), New Measured(a(1), s(1)))
                End If
                Dim grad As Double() = Nums(f(6))
                Check(Near(r.Value, Num(f(5)), tol, 1.0E-13), name & " value")
                Check(Near(r.StdDev, Num(f(7)), tol, 1.0E-13), name & " standard deviation")
                Check(r.Gradient.Count = grad.Length, name & " gradient length")
                For i As Integer = 0 To grad.Length - 1
                    Check(Near(r.Gradient(i), grad(i), tol, 1.0E-13), name & " gradient " & i.ToString(CultureInfo.InvariantCulture))
                Next
                count += 1
            Next
        Next
        Check(count >= 2, "too few measured rows")
        Dim near_ As UncertainResult = Optical.AbsorptionCoefficient(New Measured(0.003, 0.002), New Measured(1.0, 0.01))
        Check(near_.Warnings.Count > 0 AndAlso near_.Warnings(0).Contains("near_limit"), "near_limit warning")
    End Sub

    Private Sub Rejected()
        Dim caught As Boolean = False
        Try
            Optical.PhotonEnergyEv(-1.0)
        Catch e As MaterialsOpticalException
            caught = True
            Check(e.Kind = OpticalErrorKind.InvalidInput, "kind " & e.Kind.ToString())
            Check(e.Field = "lambda_um", "field " & e.Field)
            Check(e.Reason.Length > 0, "reason")
        End Try
        Check(caught, "no exception for a negative wavelength")
        caught = False
        Try
            Dim m As New Measured(1.0, -0.5)
            Check(m.Value = 1.0, "unreachable")
        Catch e As MaterialsOpticalException
            caught = True
            Check(e.Kind = OpticalErrorKind.StdDev AndAlso e.Field = "std_dev", "std_dev error: " & e.Message)
        End Try
        Check(caught, "no exception for a negative standard deviation")
    End Sub

    Private Sub PageNames()
        Dim methods As New HashSet(Of String)(GetType(Optical).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim text As String = File.ReadAllText("vb/README.md")
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such function")
            count += 1
        Next
        Check(count > 40, "the page has too few function names: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub
End Module
