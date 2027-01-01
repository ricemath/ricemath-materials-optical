generic
package Ricemath_Materials_Optical.Oscillator with
    SPARK_Mode => Off --  Models use floating arithmetic and logarithms.
is
   --  Drude relative permittivity, eps_inf - wp**2/(omega*(omega+i*gamma)).
   --  omega is positive, eps_inf finite, omega_p and gamma nonnegative.
   --  Frequencies share one unit. Nonfinite results give No_Value.
   function Drude
     (Omega, Eps_Inf, Omega_P, Gamma : Real) return Complex_Result;
   type Output_Pair_4 is array (1 .. 2) of Uncertain_Output_4;
   package Pair_4_Results is new Results (Output_Pair_4);
   subtype Pair_4_Result is Pair_4_Results.Result;
   --  Measured overload: independent inputs by default; Corr supplies full
   --  correlation for propagation. Results are [real, imaginary], with
   --  gradients in plain argument order. Invalid deviations name std_dev;
   --  invalid correlation names corr. Near boundaries a note names the input.
   function Drude
     (Omega, Eps_Inf, Omega_P, Gamma : Measured;
      Corr                           : Correlation_4 := Identity_4)
      return Pair_4_Result;
   type Oscillator is array (1 .. 3) of Real;
   --  One oscillator: strength f, resonance w, damping g.
   type Oscillator_Array is array (Positive range <>) of Oscillator;
   --  All frequencies and energies use one unit. Result: relative
   --  permittivity eps1 + i eps2, dimensionless. Invalid_Input names the
   --  first bad input in signature order (an oscillator error names
   --  "oscillators"); No_Value: a result part not finite, or an undamped
   --  resonance.
   function Drude_Lorentz
     (Omega       : Real;
      Omega_P     : Real;
      F0          : Real;
      Gamma0      : Real;
      Oscillators : Oscillator_Array) return Complex_Result;
   --  eps = 1 - f0 wp^2 / (omega (omega + i gamma0))
   --        + sum f wp^2 / (w^2 - omega^2 - i omega g).
   --  omega positive; omega_p, f0, gamma0 not negative; oscillator
   --  [finite, not negative, not negative].
   function Tauc_Lorentz
     (Energy, Eps_Inf, A, E0, C, Eg : Real) return Complex_Result;
   --  Tauc-Lorentz permittivity (Jellison and Modine), exp(-i omega t).
   --  energy, e0, c positive; eps_inf finite; a, eg not negative;
   --  c < 2 e0. Absorption is zero at and below eg.
end Ricemath_Materials_Optical.Oscillator;
