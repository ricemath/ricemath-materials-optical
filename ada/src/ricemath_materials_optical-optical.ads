generic
package Ricemath_Materials_Optical.Optical with
    SPARK_Mode => Off --  Conversions use floating arithmetic and square roots.
is
   --  All functions check inputs in signature order. Invalid_Input names the
   --  first invalid input; No_Value means a nonfinite output.
   --  All inputs must be finite.
   function Nk_From_Permittivity (Eps : Complex) return Complex_Result;
   --  n + ik = sqrt(eps), dimensionless, n,k >= 0; eps.im >= 0.
   function Permittivity_From_Nk (N, K : Real) return Complex_Result;
   --  eps = (n+ik)^2, dimensionless; n,k >= 0.
   function Absorption_Coefficient (K, Lambda : Real) return Real_Result;
   --  alpha = 4 pi k / lambda, inverse length; k >= 0, lambda > 0.
   function Extinction_Coefficient (Alpha, Lambda : Real) return Real_Result;
   --  k = alpha lambda / (4 pi), dimensionless; alpha >= 0, lambda > 0.
   function Photon_Energy_Ev (Lambda_Um : Real) return Real_Result;
   --  E = hc/(e lambda), eV from um; lambda_um > 0.
   function Wavelength_Um (Energy_Ev : Real) return Real_Result;
   --  lambda = hc/(e E), um from eV; energy_ev > 0.
   function Wavenumber_Per_Cm (Lambda_Um : Real) return Real_Result;
   --  nu = 10000/lambda, per cm from um; lambda_um > 0.
   function Wavelength_From_Wavenumber_Um
     (Wavenumber_Per_Cm : Real) return Real_Result;
   --  lambda = 10000/nu, um from per cm; wavenumber_per_cm > 0.
   function Frequency_Thz (Lambda_Um : Real) return Real_Result;
   --  f = 299.792458/lambda, THz from um; lambda_um > 0.
   function Wavelength_From_Frequency_Um
     (Frequency_Thz : Real) return Real_Result;
   --  lambda = 299.792458/f, um from THz; frequency_thz > 0.
   --  Measured overloads. Each takes inputs in plain argument order, each
   --  with a standard deviation, and an optional correlation matrix (default
   --  identity). Value is bit-identical to the plain result. An invalid
   --  Std_Dev or Corr gives Invalid_Input naming std_dev or corr. A valid
   --  nominal input whose 2-sigma interval leaves its range gives a Note
   --  of kind Near_Limit whose Image is "near_limit: <input>".
   function Absorption_Coefficient
     (K, Lambda : Measured; Corr : Correlation := Identity)
      return Output_Result;
   function Extinction_Coefficient
     (Alpha, Lambda : Measured; Corr : Correlation := Identity)
      return Output_Result;
   function Photon_Energy_Ev (Lambda_Um : Measured) return Output_Result;
   function Wavelength_Um (Energy_Ev : Measured) return Output_Result;
   function Wavenumber_Per_Cm (Lambda_Um : Measured) return Output_Result;
   function Wavelength_From_Wavenumber_Um
     (Wavenumber_Per_Cm : Measured) return Output_Result;
   function Frequency_Thz (Lambda_Um : Measured) return Output_Result;
   function Wavelength_From_Frequency_Um
     (Frequency_Thz : Measured) return Output_Result;
   function Permittivity_From_Nk
     (N, K : Measured; Corr : Correlation := Identity) return Pair_Result;
   --  Output (1) is eps.re, output (2) is eps.im.
   function Nk_From_Permittivity
     (Eps_Re, Eps_Im : Measured; Corr : Correlation := Identity)
      return Pair_Result;
   --  Output (1) is n, output (2) is k. Only eps.im is range limited. At the
   --  origin the slope is infinite and the result is No_Value.
end Ricemath_Materials_Optical.Optical;
