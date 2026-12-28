Imports System.Globalization
Imports RiceMath.MaterialsOptical

Module Program
    Sub Main()
        Dim silica = Optical.Find("fused_silica")
        Dim n As Double = Optical.RefractiveIndex(silica, 0.5876)
        Console.WriteLine(silica.Name & " at 0.5876 um: n = " & n.ToString("F6", CultureInfo.InvariantCulture))
        Dim energy As Double = Optical.PhotonEnergyEv(0.5876)
        Console.WriteLine("photon energy: " & energy.ToString("F4", CultureInfo.InvariantCulture) & " eV")
        Try
            Optical.PhotonEnergyEv(-1.0)
        Catch e As MaterialsOpticalException
            Console.WriteLine("error kind " & e.Kind.ToString() & ", field " & e.Field & ": " & e.Reason)
        End Try
        Dim measured = Optical.AbsorptionCoefficient(New Measured(0.1, 0.002), New Measured(1.0, 0.01))
        Console.WriteLine("uncertain: " & measured.ToString())
        Console.WriteLine("near a limit: " & Optical.AbsorptionCoefficient(New Measured(0.003, 0.002), New Measured(1.0, 0.01)).ToString())
    End Sub
End Module
