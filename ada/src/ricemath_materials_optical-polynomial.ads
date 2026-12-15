with Ricemath_Materials_Optical.Cauchy;

generic
package Ricemath_Materials_Optical.Polynomial with
    SPARK_Mode => Off --  Models use floating arithmetic and elementary powers.
is
   package Types is new Cauchy;
   subtype Term_Array is Types.Term_Array;
   subtype Triple is Types.Triple;
   subtype Triple_Result is Types.Triple_Result;
   --  Lambda has the coefficient wavelength unit. All coefficients are finite.
   --  Invalid_Input names lambda (positive), a, terms, or c, in that order.
   --  No_Value means a pole, nonpositive n^2, or nonfinite output.
   function Polynomial
     (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n^2 = a + sum(k lambda^e); skip zero k.
   function Formula4 (Lambda : Real; C : Coefficients) return Real_Result;
   --  n^2 = C1 + sum(k lambda^e/(lambda^2-r^f)) + sum(k lambda^e).
   --  C4 and C8 are nonnegative. Zero k skips poles and powers.
   function Polynomial_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  [n,n',n'']; differentiate k lambda^e twice, then n=sqrt(n^2).
   function Formula4_Derivatives
     (Lambda : Real; C : Coefficients) return Triple_Result;
   --  For t=k lambda^e/d, t'=t u, t''=t(u^2+u'), u=e/lambda-2 lambda/d.
   --  Derivative units are inverse wavelength and inverse wavelength squared.
end Ricemath_Materials_Optical.Polynomial;
