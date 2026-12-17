with Ada.Long_Float_Text_IO;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Optical;

package body Example_Output is
   package Lib is new Ricemath_Materials_Optical (Long_Float);
   package Cauchy_Model is new Lib.Cauchy;
   package Conversions is new Lib.Optical;
   use type Lib.Error_Kind;

   function Fixed (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Fixed;

   function Text return String is
      Lf     : constant Character := ASCII.LF;
      Index  : constant Lib.Real_Result :=
        Cauchy_Model.Conrady (0.55, 1.5, 0.004, 0.0001);
      Energy : constant Lib.Real_Result := Conversions.Photon_Energy_Ev (0.55);
      Bad    : constant Lib.Real_Result :=
        Cauchy_Model.Conrady (0.0, 1.5, 0.004, 0.0001);
   begin
      if not Index.Is_Ok or not Energy.Is_Ok or Bad.Is_Ok then
         return "unexpected result" & Lf;
      end if;
      return
        "n = "
        & Fixed (Index.Value)
        & Lf
        & "energy = "
        & Fixed (Energy.Value)
        & " eV"
        & Lf
        & "kind: "
        & (if Bad.Kind = Lib.Invalid_Input
           then "invalid input"
           else "no value")
        & Lf
        & "error: "
        & Lib.Display (Bad.Failure)
        & Lf;
   end Text;
end Example_Output;
