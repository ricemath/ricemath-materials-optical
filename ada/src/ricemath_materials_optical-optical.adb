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
   package Output_Errors is new Check.Errors (Output_Results);
   function Make_Note (Name : String; Hit : Boolean) return Note;
   function Output_Of
     (Value : Real; G : Pair; A, B : Measured; C : Correlation; Notes : Note)
      return Output_Result;
   function One_Input
     (Name : String; Plain : Real_Result; X : Measured; Grad : Real)
      return Output_Result;
   function Two_Input
     (Plain  : Real_Result;
      Na, Nb : String;
      A, B   : Measured;
      Sa, Sb : Boolean;
      C      : Correlation;
      G      : Pair) return Output_Result;
   function Std_Dev_Ok (X : Measured) return Boolean
   is (Math.Is_Finite (X.Std_Dev) and then X.Std_Dev >= 0.0);
   function Corr_Ok (C : Correlation) return Boolean
   is (C (1, 1) = 1.0
       and then C (2, 2) = 1.0
       and then C (1, 2) = C (2, 1)
       and then Math.Is_Finite (C (1, 2))
       and then abs C (1, 2) <= 1.0);
   function Make_Note (Name : String; Hit : Boolean) return Note is
      Text : constant String := "near_limit: " & Name;
      R    : Note;
   begin
      if Hit then
         R.Kind := Near_Limit;
         R.Length := Text'Length;
         R.Text (1 .. Text'Length) := Text;
      end if;
      return R;
   end Make_Note;
   function Near (X : Measured; Strict : Boolean) return Boolean
   is (if Strict
       then X.Value - Two * X.Std_Dev <= 0.0
       else X.Value - Two * X.Std_Dev < 0.0);
   function Stable_Std_Dev
     (G : Pair; A, B : Measured; C : Correlation) return Real_Result;
   function Stable_Std_Dev
     (G : Pair; A, B : Measured; C : Correlation) return Real_Result
   is
      M               : Real := 0.0;
      WA, WB, Var, Sd : Real;
   begin
      if A.Std_Dev > 0.0 then
         WA := G (1) * A.Std_Dev;
         if not Math.Is_Finite (WA) then
            return Check.Fail;
         end if;
         M := Real'Max (M, abs WA);
      else
         WA := 0.0;
      end if;
      if B.Std_Dev > 0.0 then
         WB := G (2) * B.Std_Dev;
         if not Math.Is_Finite (WB) then
            return Check.Fail;
         end if;
         M := Real'Max (M, abs WB);
      else
         WB := 0.0;
      end if;
      if M = 0.0 then
         return Check.Finish (0.0);
      end if;
      WA := WA / M;
      WB := WB / M;
      Var := WA * WA + WB * WB + Two * WA * WB * C (1, 2);
      if not Math.Is_Finite (Var) then
         return Check.Fail;
      end if;
      Sd := M * Math.Sqrt (if Var > 0.0 then Var else 0.0);
      return Check.Finish (Sd);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Stable_Std_Dev;
   --  Shared propagation. Gradient G (1 .. 2) belongs to inputs A and B;
   --  Count is the number of inputs. Strict means the range is open at 0.
   function Output_Of
     (Value : Real; G : Pair; A, B : Measured; C : Correlation; Notes : Note)
      return Output_Result
   is
      Var : constant Real :=
        G (1)
        * G (1)
        * A.Std_Dev
        * A.Std_Dev
        + G (2) * G (2) * B.Std_Dev * B.Std_Dev
        + Two * G (1) * G (2) * C (1, 2) * A.Std_Dev * B.Std_Dev;
      Sd  : Real;
   begin
      if not Math.Is_Finite (Var) then
         declare
            Stable : constant Real_Result := Stable_Std_Dev (G, A, B, C);
         begin
            if not Stable.Is_Ok then
               return Output_Errors.Fail;
            end if;
            Sd := Stable.Value;
         end;
      else
         Sd := Math.Sqrt (if Var > 0.0 then Var else 0.0);
      end if;
      if not (Math.Is_Finite (Sd)
              and then Math.Is_Finite (G (1))
              and then Math.Is_Finite (G (2)))
      then
         return Output_Errors.Fail;
      end if;
      return (True, No_Value, 0, 0, (Value, Sd, G, Notes));
   exception
      when Constraint_Error =>
         return Output_Errors.Fail;
   end Output_Of;
   function Bad_Input
     (A, B : Measured; C : Correlation; Two_Inputs : Boolean) return Boolean
   is (not Std_Dev_Ok (A)
       or else (Two_Inputs and then not Std_Dev_Ok (B))
       or else (Two_Inputs and then not Corr_Ok (C)));
   function Reject (A, B : Measured; Two_Inputs : Boolean) return Output_Result
   is (if not Std_Dev_Ok (A) or else (Two_Inputs and then not Std_Dev_Ok (B))
       then
         Output_Errors.Invalid ("std_dev", "must be finite and not negative")
       else Output_Errors.Invalid ("corr", "must be a valid correlation"));
   function Lift (R : Real_Result) return Output_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function One_Input
     (Name : String; Plain : Real_Result; X : Measured; Grad : Real)
      return Output_Result is
   begin
      if not Std_Dev_Ok (X) then
         return Reject (X, X, False);
      elsif not Plain.Is_Ok then
         return Lift (Plain);
      end if;
      return
        Output_Of
          (Plain.Value,
           [Grad, 0.0],
           X,
           Exact (0.0),
           Identity,
           Make_Note (Name, Near (X, True)));
   end One_Input;
   function Ratio_Grad (C, X : Real) return Real
   is (-(C / X) / X);
   function Photon_Energy_Ev (Lambda_Um : Measured) return Output_Result
   is (One_Input
         ("lambda_um",
          Photon_Energy_Ev (Lambda_Um.Value),
          Lambda_Um,
          Ratio_Grad (Real (Hc), Lambda_Um.Value)));
   function Wavelength_Um (Energy_Ev : Measured) return Output_Result
   is (One_Input
         ("energy_ev",
          Wavelength_Um (Energy_Ev.Value),
          Energy_Ev,
          Ratio_Grad (Real (Hc), Energy_Ev.Value)));
   function Wavenumber_Per_Cm (Lambda_Um : Measured) return Output_Result
   is (One_Input
         ("lambda_um",
          Wavenumber_Per_Cm (Lambda_Um.Value),
          Lambda_Um,
          Ratio_Grad (10_000.0, Lambda_Um.Value)));
   function Wavelength_From_Wavenumber_Um
     (Wavenumber_Per_Cm : Measured) return Output_Result
   is (One_Input
         ("wavenumber_per_cm",
          Wavelength_From_Wavenumber_Um (Wavenumber_Per_Cm.Value),
          Wavenumber_Per_Cm,
          Ratio_Grad (10_000.0, Wavenumber_Per_Cm.Value)));
   function Frequency_Thz (Lambda_Um : Measured) return Output_Result
   is (One_Input
         ("lambda_um",
          Frequency_Thz (Lambda_Um.Value),
          Lambda_Um,
          Ratio_Grad (Real (Speed), Lambda_Um.Value)));
   function Wavelength_From_Frequency_Um
     (Frequency_Thz : Measured) return Output_Result
   is (One_Input
         ("frequency_thz",
          Wavelength_From_Frequency_Um (Frequency_Thz.Value),
          Frequency_Thz,
          Ratio_Grad (Real (Speed), Frequency_Thz.Value)));
   function Two_Input
     (Plain  : Real_Result;
      Na, Nb : String;
      A, B   : Measured;
      Sa, Sb : Boolean;
      C      : Correlation;
      G      : Pair) return Output_Result is
   begin
      if Bad_Input (A, B, C, True) then
         return Reject (A, B, True);
      elsif not Plain.Is_Ok then
         return Lift (Plain);
      end if;
      return
        Output_Of
          (Plain.Value,
           G,
           A,
           B,
           C,
           (if Near (A, Sa)
            then Make_Note (Na, True)
            else Make_Note (Nb, Near (B, Sb))));
   end Two_Input;
   function Absorption_Coefficient
     (K, Lambda : Measured; Corr : Correlation := Identity)
      return Output_Result
   is (Two_Input
         (Absorption_Coefficient (K.Value, Lambda.Value),
          "k",
          "lambda",
          K,
          Lambda,
          False,
          True,
          Corr,
          [4.0 * Pi / Lambda.Value,
           -(4.0 * Pi * K.Value / Lambda.Value) / Lambda.Value]));
   function Extinction_Coefficient
     (Alpha, Lambda : Measured; Corr : Correlation := Identity)
      return Output_Result
   is (Two_Input
         (Extinction_Coefficient (Alpha.Value, Lambda.Value),
          "alpha",
          "lambda",
          Alpha,
          Lambda,
          False,
          True,
          Corr,
          [Lambda.Value / (4.0 * Pi), Alpha.Value / (4.0 * Pi)]));
   function Component
     (Plain : Complex_Result;
      Im    : Boolean;
      N, K  : Measured;
      Corr  : Correlation;
      G     : Pair) return Output_Result
   is (Two_Input
         ((if not Plain.Is_Ok
           then
             (False,
              Plain.Kind,
              Plain.Name_Length,
              Plain.Reason_Length,
              Plain.Failure)
           else Check.Finish (if Im then Plain.Value.Im else Plain.Value.Re)),
          "n",
          "k",
          N,
          K,
          False,
          False,
          Corr,
          G));
   function Permittivity_From_Nk
     (N, K : Measured; Corr : Correlation := Identity) return Pair_Result
   is
      Plain : constant Complex_Result :=
        Permittivity_From_Nk (N.Value, K.Value);
      Re    : constant Output_Result :=
        Component (Plain, False, N, K, Corr, [Two * N.Value, -Two * K.Value]);
      Im    : constant Output_Result :=
        Component (Plain, True, N, K, Corr, [Two * K.Value, Two * N.Value]);
   begin
      if not Re.Is_Ok then
         return (False, Re.Kind, Re.Name_Length, Re.Reason_Length, Re.Failure);
      elsif not Im.Is_Ok then
         return (False, Im.Kind, Im.Name_Length, Im.Reason_Length, Im.Failure);
      end if;
      return (True, No_Value, 0, 0, [Re.Value, Im.Value]);
   end Permittivity_From_Nk;
   function Nk_From_Permittivity
     (Eps_Re, Eps_Im : Measured; Corr : Correlation := Identity)
      return Pair_Result
   is
      Plain : constant Complex_Result :=
        Nk_From_Permittivity ((Eps_Re.Value, Eps_Im.Value));
      M     : constant Real := Math.Hypot (Eps_Re.Value, Eps_Im.Value);
      Wide  : constant Complex := Root ((Eps_Re.Value, Eps_Im.Value));
      S     : constant Real :=
        (if M > 0.0 then 1.0 / (Two * M) else Real'Last * Two);
      Hit   : constant Boolean :=
        Eps_Im.Std_Dev > 0.0 and then Near (Eps_Im, True);
      Notes : constant Note := Make_Note ("eps.im", Hit);
      function Part (Im : Boolean; G : Pair) return Output_Result;
      function Part (Im : Boolean; G : Pair) return Output_Result is
      begin
         if Bad_Input (Eps_Re, Eps_Im, Corr, True) then
            return Reject (Eps_Re, Eps_Im, True);
         elsif not Plain.Is_Ok then
            return
              (False,
               Plain.Kind,
               Plain.Name_Length,
               Plain.Reason_Length,
               Plain.Failure);
         end if;
         return
           Output_Of
             ((if Im then Plain.Value.Im else Plain.Value.Re),
              G,
              Eps_Re,
              Eps_Im,
              Corr,
              Notes);
      end Part;
      Re    : constant Output_Result :=
        Part (False, [Wide.Re * S, Wide.Im * S]);
      Im    : constant Output_Result :=
        Part (True, [-Wide.Im * S, Wide.Re * S]);
   begin
      if not Re.Is_Ok then
         return (False, Re.Kind, Re.Name_Length, Re.Reason_Length, Re.Failure);
      elsif not Im.Is_Ok then
         return (False, Im.Kind, Im.Name_Length, Im.Reason_Length, Im.Failure);
      end if;
      return (True, No_Value, 0, 0, [Re.Value, Im.Value]);
   end Nk_From_Permittivity;
end Ricemath_Materials_Optical.Optical;
