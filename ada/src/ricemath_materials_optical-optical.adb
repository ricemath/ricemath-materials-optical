with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Optical is
   package Check is new Checks;
   package Math renames Check.Math;
   package Errors is new Check.Errors (Complex_Results);
   Hc    : constant Long_Float := 1.239_841_984_332_002_5;
   Speed : constant Long_Float := 299.792_458;
   function Root (Eps : Complex) return Complex;
   function Ratio (Name : String; X, C : Real) return Real_Result;
   function Absorb (X, Lambda : Real; Inverse : Boolean) return Real_Result;
   function Root (Eps : Complex) return Complex is
      M    : constant Real := Math.Hypot (Eps.Re, Eps.Im);
      N, K : Real;
   begin
      if abs M <= 0.0 then
         return (0.0, 0.0);
      elsif Eps.Re >= 0.0 then
         N := Math.Sqrt ((M + Eps.Re) * Half);
         K := Eps.Im / (Two * N);
      else
         K := Math.Sqrt ((M - Eps.Re) * Half);
         N := Eps.Im / (Two * K);
      end if;
      return (N, K);
   end Root;
   function Nk_From_Permittivity (Eps : Complex) return Complex_Result is
      R : constant Real_Result := Check.Validate ("eps", Eps.Re, Check.F);
      I : constant Real_Result := Check.Validate ("eps", Eps.Im, Check.N);
   begin
      if not R.Is_Ok then
         return (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
      elsif not I.Is_Ok then
         return (False, I.Kind, I.Name_Length, I.Reason_Length, I.Failure);
      end if;
      return Check.Finish (Root (Eps));
   exception
      when Constraint_Error =>
         return Errors.Fail;
   end Nk_From_Permittivity;
   function Permittivity_From_Nk (N, K : Real) return Complex_Result is
      R : constant Real_Result := Check.Validate ("n", N, Check.N);
      I : constant Real_Result := Check.Validate ("k", K, Check.N);
   begin
      if not R.Is_Ok then
         return (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
      elsif not I.Is_Ok then
         return (False, I.Kind, I.Name_Length, I.Reason_Length, I.Failure);
      end if;
      return Check.Finish (((N - K) * (N + K), (Two * N) * K));
   exception
      when Constraint_Error =>
         return Errors.Fail;
   end Permittivity_From_Nk;
   function Ratio (Name : String; X, C : Real) return Real_Result is
      R : constant Real_Result := Check.Validate (Name, X, Check.P);
   begin
      if not R.Is_Ok then
         return R;
      end if;
      return Check.Finish (C / X);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Ratio;
   function Photon_Energy_Ev (Lambda_Um : Real) return Real_Result
   is (Ratio ("lambda_um", Lambda_Um, Real (Hc)));
   function Wavelength_Um (Energy_Ev : Real) return Real_Result
   is (Ratio ("energy_ev", Energy_Ev, Real (Hc)));
   function Wavenumber_Per_Cm (Lambda_Um : Real) return Real_Result
   is (Ratio ("lambda_um", Lambda_Um, 10_000.0));
   function Wavelength_From_Wavenumber_Um
     (Wavenumber_Per_Cm : Real) return Real_Result
   is (Ratio ("wavenumber_per_cm", Wavenumber_Per_Cm, 10_000.0));
   function Frequency_Thz (Lambda_Um : Real) return Real_Result
   is (Ratio ("lambda_um", Lambda_Um, Real (Speed)));
   function Wavelength_From_Frequency_Um
     (Frequency_Thz : Real) return Real_Result
   is (Ratio ("frequency_thz", Frequency_Thz, Real (Speed)));
   function Absorb (X, Lambda : Real; Inverse : Boolean) return Real_Result is
      R : constant Real_Result :=
        Check.Validate ((if Inverse then "alpha" else "k"), X, Check.N);
      L : constant Real_Result := Check.Validate ("lambda", Lambda, Check.P);
   begin
      if not R.Is_Ok then
         return R;
      elsif not L.Is_Ok then
         return L;
      end if;
      return
        Check.Finish
          (if Inverse
           then (X * Lambda) / (4.0 * Pi)
           else 4.0 * Pi * X / Lambda);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Absorb;
   function Absorption_Coefficient (K, Lambda : Real) return Real_Result
   is (Absorb (K, Lambda, False));
   function Extinction_Coefficient (Alpha, Lambda : Real) return Real_Result
   is (Absorb (Alpha, Lambda, True));
end Ricemath_Materials_Optical.Optical;
