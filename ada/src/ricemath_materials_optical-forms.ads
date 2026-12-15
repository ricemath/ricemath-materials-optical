generic
package Ricemath_Materials_Optical.Forms with
    SPARK_Mode => Off --  Models use floating arithmetic and square roots.
is
   type Term_Array is array (Positive range <>) of Pair;
   type Four is array (1 .. 4) of Real;
   type Six is array (1 .. 6) of Real;
   type Triple is array (1 .. 3) of Real;
   package Triple_Results is new Results (Triple);
   subtype Triple_Result is Triple_Results.Result;
   --  All functions check lambda positive then coefficients finite.
   --  Invalid_Input names the first bad input. No_Value means a pole,
   --  a nonpositive index/square, or a nonfinite result.
   function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n=1+a+sum(b/(c-lambda^-2)); coefficient wavelength units.
   function Retro (Lambda : Real; C : Four) return Real_Result;
   --  n=sqrt((1+2r)/(1-r)), r=c1+c2*l^2/(l^2-c3)+c4*l^2; um.
   --  No_Value also means r>=1.
   function Exotic (Lambda : Real; C : Six) return Real_Result;
   --  n=sqrt(c1+c2/(l^2-c3)+c4*(l-c5)/((l-c5)^2+c6)); um.
   function Gas_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  [n,n',n'']; differentiate u=l^-2 and b/(c-u).
   function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result;
   --  Differentiate r, then s=(1+2r)/(1-r), then sqrt(s).
   function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result;
   --  Differentiate s=n^2, then n'=s'/(2n), n''=(s''-2n'^2)/(2n).
   --  Derivative units: index, inverse wavelength, inverse wavelength squared.
   --  Base errors apply first; nonfinite derivatives give No_Value.
end Ricemath_Materials_Optical.Forms;
