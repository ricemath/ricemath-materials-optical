generic
package Ricemath_Materials_Optical.Cauchy with
    SPARK_Mode => Off --  Models use floating arithmetic and elementary powers.
is
   type Term_Array is array (Positive range <>) of Pair;
   type Six is array (1 .. 6) of Real;
   type Triple is array (1 .. 3) of Real;
   package Triple_Results is new Results (Triple);
   subtype Triple_Result is Triple_Results.Result;
   --  All checks follow signature order. Invalid_Input names the first
   --  argument that fails: lambda positive, all coefficients finite.
   --  No_Value means a nonfinite or nonpositive index, or a model pole.
   function Cauchy (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  n = a + sum(c lambda^p), terms [c,p]. Lambda uses coefficient units.
   --  Invalid_Input names lambda, a or terms; No_Value as stated above.
   function Conrady (Lambda, A, B, C : Real) return Real_Result;
   --  n = a + b/lambda + c/lambda^3.5, lambda in um.
   --  Invalid_Input names lambda, a, b or c; No_Value as stated above.
   function Herzberger (Lambda : Real; C : Six) return Real_Result;
   --  n = c1+c2 L+c3 L^2+c4 lambda^2+c5 lambda^4+c6 lambda^6,
   --  L = 1/(lambda^2-0.028), lambda in um.
   --  Invalid_Input names lambda or c; No_Value as stated above.
   function Cauchy_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  [n, sum(c p lambda^(p-1)), sum(c p (p-1) lambda^(p-2))].
   --  Derivatives use inverse coefficient units and their square.
   --  Errors are those of Cauchy, plus No_Value for nonfinite derivatives.
   function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result;
   --  [n,n',n''] from powers -1 and -3.5, in 1, 1/um and 1/um^2.
   --  Errors are those of Conrady, plus No_Value for nonfinite derivatives.
   function Herzberger_Derivatives
     (Lambda : Real; C : Six) return Triple_Result;
   --  [n,n',n''], L'=-2 lambda L^2, L''=8 lambda^2 L^3-2 L^2;
   --  polynomial terms use direct derivatives. Units: 1, 1/um, 1/um^2.
   --  Errors are those of Herzberger, plus No_Value for nonfinite derivatives.
end Ricemath_Materials_Optical.Cauchy;
