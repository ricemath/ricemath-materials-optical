generic
package Ricemath_Materials_Optical.Cauchy with
    SPARK_Mode => Off --  Models use floating arithmetic and elementary powers.
is
   type Term_Array is array (Positive range <>) of Pair;
   type Six is array (1 .. 6) of Real;
   type Triple is array (1 .. 3) of Real;
   package Triple_Results is new Results (Triple);
   subtype Triple_Result is Triple_Results.Result;
   --  All functions: Invalid_Input names the first bad input in signature
   --  order (lambda positive, coefficients finite). No_Value: nonfinite or
   --  nonpositive index, model pole, or nonfinite derivative.
   function Cauchy (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n=a+sum(c lambda^p), terms [c,p]; coefficient wavelength units.
   function Conrady (Lambda, A, B, C : Real) return Real_Result;
   --  n=a+b/lambda+c/lambda^3.5; lambda in um.
   function Herzberger (Lambda : Real; C : Six) return Real_Result;
   --  n=c1+c2 L+c3 L^2+c4 lambda^2+c5 lambda^4+c6 lambda^6,
   --  L=1/(lambda^2-0.028); lambda in um.
   --  Derivatives below return [n,n',n''] in index, inverse wavelength and
   --  inverse square wavelength units, with the errors stated above.
   function Cauchy_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  n'=sum(c p lambda^(p-1)); n''=sum(c p (p-1) lambda^(p-2)).
   function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result;
   --  Differentiate the powers -1 and -3.5 of Conrady; wavelength in um.
   function Herzberger_Derivatives
     (Lambda : Real; C : Six) return Triple_Result;
   --  Differentiate Herzberger with L'=-2 lambda L^2 and
   --  L''=8 lambda^2 L^3-2 L^2; wavelength in um.
end Ricemath_Materials_Optical.Cauchy;
