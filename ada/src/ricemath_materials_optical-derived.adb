with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Derived
  with SPARK_Mode => Off --  Derived values use floating arithmetic and FMA.
is
   package Check is new Checks;
   K_Gvd : constant Long_Float := 1_770.837_563_524_078;
   K_D   : constant Long_Float := 3_335.640_951_981_520_6;
   function Group_Index (Lambda, N, Dn_Dlambda : Real) return Real_Result is
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Check.Positive (N) then
         return Check.Invalid ("n", True);
      elsif not Check.Math.Is_Finite (Dn_Dlambda) then
         return Check.Invalid ("dn_dlambda");
      end if;
      return Check.Finish (Check.Math.Fma (-Lambda, Dn_Dlambda, N));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Group_Index;
   function Dispersion (Lambda, D2n : Real; Gvd : Boolean) return Real_Result;
   function Dispersion (Lambda, D2n : Real; Gvd : Boolean) return Real_Result
   is
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Check.Math.Is_Finite (D2n) then
         return Check.Invalid ("d2n_dlambda2");
      end if;
      return
        Check.Finish
          (if Gvd
           then (((Lambda * Lambda) * Lambda) * D2n) * Real (K_Gvd)
           else -((Lambda * D2n) * Real (K_D)));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Dispersion;
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Real) return Real_Result
   is (Dispersion (Lambda, D2n_Dlambda2, True));
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Real) return Real_Result
   is (Dispersion (Lambda, D2n_Dlambda2, False));
   function Abbe_Number (N_D, N_F, N_C : Real) return Real_Result is
      D : Real;
   begin
      if not Check.Positive (N_D) then
         return Check.Invalid ("n_d", True);
      elsif not Check.Positive (N_F) then
         return Check.Invalid ("n_f", True);
      elsif not Check.Positive (N_C) then
         return Check.Invalid ("n_c", True);
      end if;
      D := N_F - N_C;
      if abs D <= 0.0 then
         return Check.Fail ("n_f equals n_c: the Abbe number has no value");
      end if;
      return Check.Finish ((N_D - 1.0) / D);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Abbe_Number;
   package Output_Errors is new Check.Errors (Output_Results);
   function Propagate
     (Plain : Real_Result; L, D : Measured; Corr : Correlation; G : Pair)
      return Output_Result;
   function Propagate
     (Plain : Real_Result; L, D : Measured; Corr : Correlation; G : Pair)
      return Output_Result
   is
      function Ok (X : Measured) return Boolean
      is (Check.Math.Is_Finite (X.Std_Dev) and then X.Std_Dev >= 0.0);
      Var  : Real;
      Sd   : Real;
      Note : Ricemath_Materials_Optical.Note;
   begin
      if not Ok (L) or else not Ok (D) then
         return
           Output_Errors.Invalid
             ("std_dev", "must be finite and not negative");
      elsif Corr (1, 1) /= 1.0
        or else Corr (2, 2) /= 1.0
        or else Corr (1, 2) /= Corr (2, 1)
        or else not Check.Math.Is_Finite (Corr (1, 2))
        or else abs Corr (1, 2) > 1.0
      then
         return Output_Errors.Invalid ("corr", "must be a valid correlation");
      elsif not Plain.Is_Ok then
         return
           (False,
            Plain.Kind,
            Plain.Name_Length,
            Plain.Reason_Length,
            Plain.Failure);
      end if;
      Var :=
        G (1)
        * G (1)
        * L.Std_Dev
        * L.Std_Dev
        + G (2) * G (2) * D.Std_Dev * D.Std_Dev
        + Two * G (1) * G (2) * Corr (1, 2) * L.Std_Dev * D.Std_Dev;
      Sd := Check.Math.Sqrt (if Var > 0.0 then Var else 0.0);
      if not Check.Math.Is_Finite (Sd) then
         return Output_Errors.Fail;
      end if;
      if L.Value - Two * L.Std_Dev <= 0.0 then
         declare
            Text : constant String := "near_limit: lambda";
         begin
            Note.Kind := Near_Limit;
            Note.Length := Text'Length;
            Note.Text (1 .. Text'Length) := Text;
         end;
      end if;
      return (True, No_Value, 0, 0, (Plain.Value, Sd, G, Note));
   exception
      when Constraint_Error =>
         return Output_Errors.Fail;
   end Propagate;
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Measured; Corr : Correlation := Identity)
      return Output_Result
   is (Propagate
         (Group_Velocity_Dispersion (Lambda.Value, D2n_Dlambda2.Value),
          Lambda,
          D2n_Dlambda2,
          Corr,
          [3.0
           * Real (K_Gvd)
           * Lambda.Value
           * Lambda.Value
           * D2n_Dlambda2.Value,
           Real (K_Gvd) * Lambda.Value * Lambda.Value * Lambda.Value]));
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Measured; Corr : Correlation := Identity)
      return Output_Result
   is (Propagate
         (Dispersion_Parameter (Lambda.Value, D2n_Dlambda2.Value),
          Lambda,
          D2n_Dlambda2,
          Corr,
          [-Real (K_D) * D2n_Dlambda2.Value, -Real (K_D) * Lambda.Value]));
end Ricemath_Materials_Optical.Derived;
