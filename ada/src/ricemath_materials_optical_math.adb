with Interfaces.C;

package body Ricemath_Materials_Optical_Math is
   subtype C32 is Interfaces.C.C_float;
   subtype C64 is Interfaces.C.double;
   function Fma_32 (X, Y, Z : C32) return C32
   with Import, Convention => C, External_Name => "fmaf";
   function Fma_64 (X, Y, Z : C64) return C64
   with Import, Convention => C, External_Name => "fma";

   function Fma (X, Y, Z : Real) return Real is
   begin
      if Real'Machine_Mantissa = Float'Machine_Mantissa then
         return Real (Fma_32 (C32 (X), C32 (Y), C32 (Z)));
      end if;
      return Real (Fma_64 (C64 (X), C64 (Y), C64 (Z)));
   end Fma;

   function Atan2 (Y, X : Real) return Real is
   begin
      if Y = 0.0 and then X > 0.0 then
         return Y;
      end if;
      return Elementary.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      Large : constant Real := Real'Max (abs X, abs Y);
      Small : constant Real := Real'Min (abs X, abs Y);
   begin
      if Large = 0.0 then
         return 0.0;
      end if;
      return Large * Sqrt (1.0 + (Small / Large) * (Small / Large));
   end Hypot;
end Ricemath_Materials_Optical_Math;
