generic
package Ricemath_Materials_Optical.Sellmeier with
    SPARK_Mode => Off --  Models use floating arithmetic and square roots.
is
   type Term_Array is array (Positive range <>) of Pair;
   --  One term is [b, c].
   type Triple is array (1 .. 3) of Real;
   package Triple_Results is new Results (Triple);
   subtype Triple_Result is Triple_Results.Result;
   --  Invalid_Input: first bad input in signature order (lambda positive;
   --  a finite; each term [b, c] with b finite; an error of a term names
   --  "terms"). No_Value: a term at its pole, or n^2 not finite or not
   --  greater than 0.
   function Sellmeier
     (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  Formula 1: n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c^2); c not
   --  negative, in the unit of lambda (um for refractiveindex.info).
   function Sellmeier2
     (Lambda, A : Real; Terms : Term_Array) return Real_Result;
   --  Formula 2: n^2 = 1 + a + sum b lambda^2 / (lambda^2 - c); c finite,
   --  in the square of the unit of lambda.
   function Sellmeier_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result;
   --  [n, n', n''] of formula 1; units 1, 1/wavelength, 1/wavelength^2.
end Ricemath_Materials_Optical.Sellmeier;
