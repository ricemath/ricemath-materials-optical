generic
package Ricemath_Materials_Optical.Cauchy with
    SPARK_Mode => Off --  Models use floating arithmetic and elementary powers.
is
   type Term_Array is array (Positive range <>) of Pair;
   type Six is array (1 .. 6) of Real;
   type Triple is array (1 .. 3) of Real;
   package Triple_Results is new Results (Triple);
   subtype Triple_Result is Triple_Results.Result;
   --  Invalid_Input names the first bad input: lambda positive, coefficients
   --  finite. No_Value means a nonfinite/nonpositive index or a model pole.
   function Cauchy (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n = a + sum(c lambda^p), terms [c,p]. Lambda uses coefficient units.
   function Conrady (Lambda, A, B, C : Real) return Real_Result;
   --  n = a + b/lambda + c/lambda^3.5, lambda in um.
   function Herzberger (Lambda : Real; C : Six) return Real_Result;
   --  n = c1+c2 L+c3 L^2+c4 lambda^2+c5 lambda^4+c6 lambda^6,
   --  L = 1/(lambda^2-0.028), lambda in um.
   function Cauchy_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  [n, sum(c p lambda^(p-1)), sum(c p (p-1) lambda^(p-2))].
   --  Units: 1, inverse wavelength and its square. Cauchy errors, plus
   --  No_Value for nonfinite derivatives; likewise for both functions below.
   function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result;
   --  [n,n',n''] from powers -1 and -3.5, in 1, 1/um and 1/um^2.
   function Herzberger_Derivatives
     (Lambda : Real; C : Six) return Triple_Result;
   --  [n,n',n''], L'=-2 lambda L^2, L''=8 lambda^2 L^3-2 L^2;
   --  polynomial terms use direct derivatives. Units: 1, 1/um, 1/um^2.
end Ricemath_Materials_Optical.Cauchy;
