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
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Real) return Real_Result is
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Check.Math.Is_Finite (D2n_Dlambda2) then
         return Check.Invalid ("d2n_dlambda2");
      end if;
      return
        Check.Finish
          ((((Lambda * Lambda) * Lambda) * D2n_Dlambda2) * Real (K_Gvd));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Group_Velocity_Dispersion;
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Real) return Real_Result is
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Check.Math.Is_Finite (D2n_Dlambda2) then
         return Check.Invalid ("d2n_dlambda2");
      end if;
      return Check.Finish (-((Lambda * D2n_Dlambda2) * Real (K_D)));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Dispersion_Parameter;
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
end Ricemath_Materials_Optical.Derived;
