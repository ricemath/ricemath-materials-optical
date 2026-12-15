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
   --  n=1+a+sum(b/(c-lambda^-2)); coefficient wavelength units.
   --  Invalid_Input: lambda positive, then a and terms finite.
   --  No_Value: pole or nonfinite/nonpositive index.
   function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n=sqrt((1+2r)/(1-r)), r=c1+c2*l^2/(l^2-c3)+c4*l^2; um.
   --  Invalid_Input: lambda positive, then c finite.
   --  No_Value: pole, r>=1, or nonfinite/nonpositive square.
   function Retro (Lambda : Real; C : Four) return Real_Result;
   --  n=sqrt(c1+c2/(l^2-c3)+c4*(l-c5)/((l-c5)^2+c6)); um.
   --  Invalid_Input: lambda positive, then c finite.
   --  No_Value: either pole or nonfinite/nonpositive square.
   function Exotic (Lambda : Real; C : Six) return Real_Result;
   --  [n,n',n'']; differentiate u=l^-2 and b/(c-u).
   --  Units: index, 1/wavelength, 1/wavelength^2 in coefficient units.
   --  Gas errors apply first; nonfinite derivatives give No_Value.
   function Gas_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  Differentiate r, then s=(1+2r)/(1-r), then sqrt(s).
   --  Units: index, 1/um, 1/um^2.
   --  Retro errors apply first; nonfinite derivatives give No_Value.
   function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result;
   --  Differentiate s=n^2, then n'=s'/(2n), n''=(s''-2n'^2)/(2n).
   --  Units: index, 1/um, 1/um^2.
   --  Exotic errors apply first; nonfinite derivatives give No_Value.
   function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result;
end Ricemath_Materials_Optical.Forms;
