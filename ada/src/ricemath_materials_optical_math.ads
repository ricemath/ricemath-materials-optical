with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Materials_Optical_Math with
    SPARK_Mode => Off --  Floating math uses the Ada runtime.
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function From_F64 (X : Long_Float) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Abs_Value (X : Real) return Real
   is (abs X);
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Sqrt (X : Real) return Real renames Elementary.Sqrt;
   function Powf (X, Y : Real) return Real renames Elementary."**";
   function Exp (X : Real) return Real renames Elementary.Exp;
   function Ln (X : Real) return Real renames Elementary.Log;
   function Sin (X : Real) return Real renames Elementary.Sin;
   function Cos (X : Real) return Real renames Elementary.Cos;
   function Atan2 (Y, X : Real) return Real
   is (if Y = 0.0 and then X > 0.0 then Y else Elementary.Arctan (Y, X));
   function Hypot (X, Y : Real) return Real;
   function Fma (X, Y, Z : Real) return Real;
   --  The runtime fused operation rounds once; elementary functions lack FMA.
end Ricemath_Materials_Optical_Math;
