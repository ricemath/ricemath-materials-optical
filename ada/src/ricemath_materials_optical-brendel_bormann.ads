generic
package Ricemath_Materials_Optical.Brendel_Bormann with
    SPARK_Mode => Off --  Floating arithmetic and math functions.
is
   type Oscillator is array (1 .. 4) of Real;
   --  One oscillator: strength f, resonance w, damping g, width s.
   type Oscillator_Array is array (Positive range <>) of Oscillator;

   function Evaluate
     (Omega       : Real;
      Omega_P     : Real;
      F0          : Real;
      Gamma0      : Real;
      Oscillators : Oscillator_Array) return Complex_Result;
   --  Brendel-Bormann permittivity (dimensionless):
   --  eps = 1 - f0 wp^2 / (omega (omega + i gamma0)) + sum chi_j,
   --  chi_j = i sqrt(pi) f_j wp^2 (w(x-) + w(x+)) / (2 sqrt(2) a_j s_j),
   --  a_j = sqrt(omega^2 + i omega g_j) (principal root),
   --  x-+ = (a_j -+ w_j) / (sqrt(2) s_j), w the Faddeeva function.
   --  All frequencies use one unit. Rules: omega positive; omega_p, f0,
   --  gamma0 not negative; oscillator [finite, not negative, not negative,
   --  positive]; all finite. Errors, in signature order: Invalid_Input
   --  (an oscillator error names "oscillators"), or No_Value when a part
   --  of the result is not finite.

   function Faddeeva (Z : Complex) return Complex;
   --  w(z) = exp(-z^2) erfc(-i z) for Im z >= 0, dimensionless. Laplace
   --  fraction (24 levels) for |z| > 12, else a shifted Gaussian Cauchy
   --  integral. No errors.
end Ricemath_Materials_Optical.Brendel_Bormann;
