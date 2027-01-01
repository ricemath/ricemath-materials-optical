with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Derived
  with SPARK_Mode => Off --  Derived values use floating arithmetic and FMA.
is
   package Check is new Checks;
   K_Gvd         : constant Long_Float := 1_770.837_563_524_078;
   Conrady_Power : constant Long_Float := 3.5;
   package Cy is new Ricemath_Materials_Optical.Cauchy;
   K_D           : constant Long_Float := 3_335.640_951_981_520_6;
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
   type Std_Dev_Result is record
      Is_Ok : Boolean;
      Value : Real;
   end record;
   function Scaled_Std_Dev
     (G : Gradient_4; U : Gradient_4; Corr : Correlation_4; Count : Positive)
      return Std_Dev_Result;
   function Scaled_Std_Dev
     (G : Gradient_4; U : Gradient_4; Corr : Correlation_4; Count : Positive)
      return Std_Dev_Result
   is
      M   : Real := 0.0;
      Sum : Real := 0.0;
      A   : Real;
      B   : Real;
      Sd  : Real;
   begin
      for I in 1 .. Count loop
         if U (I) > 0.0 then
            A := G (I) * U (I);
            if not Check.Math.Is_Finite (A) then
               return (False, 0.0);
            end if;
            M := Real'Max (M, abs A);
         end if;
      end loop;
      if M = 0.0 then
         return (True, 0.0);
      end if;
      for I in 1 .. Count loop
         if U (I) > 0.0 then
            A := G (I) * U (I) / M;
            for J in 1 .. Count loop
               if U (J) > 0.0 and then Corr (I, J) /= 0.0 then
                  B := G (J) * U (J) / M;
                  Sum := Sum + A * B * Corr (I, J);
               end if;
            end loop;
         end if;
      end loop;
      if not Check.Math.Is_Finite (Sum) or else Sum < -64.0 * Epsilon then
         return (False, 0.0);
      end if;
      Sd := M * Check.Math.Sqrt (if Sum > 0.0 then Sum else 0.0);
      return (Check.Math.Is_Finite (Sd), Sd);
   end Scaled_Std_Dev;
   function Propagate
     (Plain : Real_Result; L, D : Measured; Corr : Correlation; G : Pair)
      return Output_Result;
   function Propagate
     (Plain : Real_Result; L, D : Measured; Corr : Correlation; G : Pair)
      return Output_Result
   is
      function Ok (X : Measured) return Boolean
      is (Check.Math.Is_Finite (X.Std_Dev) and then X.Std_Dev >= 0.0);
      Sd     : Real;
      Var    : Real;
      Scaled : Std_Dev_Result;
      Note   : Ricemath_Materials_Optical.Note;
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
      Var := 0.0;
      if L.Std_Dev > 0.0 then
         Var := Var + G (1) * G (1) * L.Std_Dev * L.Std_Dev;
      end if;
      if D.Std_Dev > 0.0 then
         Var := Var + G (2) * G (2) * D.Std_Dev * D.Std_Dev;
      end if;
      if L.Std_Dev > 0.0 and then D.Std_Dev > 0.0 and then Corr (1, 2) /= 0.0
      then
         Var :=
           Var + Two * G (1) * G (2) * Corr (1, 2) * L.Std_Dev * D.Std_Dev;
      end if;
      --  Reject NaN before the conditional square root can turn it into zero.
      if not Check.Math.Is_Finite (Var) then
         Scaled :=
           Scaled_Std_Dev
             ([G (1), G (2), 0.0, 0.0],
              [L.Std_Dev, D.Std_Dev, 0.0, 0.0],
              [[1.0, Corr (1, 2), 0.0, 0.0],
               [Corr (2, 1), 1.0, 0.0, 0.0],
               [0.0, 0.0, 1.0, 0.0],
               [0.0, 0.0, 0.0, 1.0]],
              2);
         if not Scaled.Is_Ok then
            return Output_Errors.Fail;
         end if;
         Sd := Scaled.Value;
      else
         Sd := Check.Math.Sqrt (if Var > 0.0 then Var else 0.0);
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
   type Boolean_Mask is array (1 .. 4) of Boolean;
   package Output_4_Errors is new Check.Errors (Output_4_Results);
   function Std_Devs_Valid (X : Measured_4; Count : Positive) return Boolean;
   function Correlation_Valid
     (Corr : Correlation_4; Count : Positive) return Boolean;
   procedure Set_Near_Limit_Note
     (X     : Measured_4;
      Count : Positive;
      Names : String;
      Open  : Boolean_Mask;
      Note  : in out Ricemath_Materials_Optical.Note);
   function Std_Devs_Valid (X : Measured_4; Count : Positive) return Boolean is
   begin
      for I in 1 .. Count loop
         if not Check.Math.Is_Finite (X (I).Std_Dev)
           or else X (I).Std_Dev < 0.0
         then
            return False;
         end if;
      end loop;
      return True;
   end Std_Devs_Valid;
   function Correlation_Valid
     (Corr : Correlation_4; Count : Positive) return Boolean is
   begin
      for I in 1 .. Count loop
         if Corr (I, I) /= 1.0 then
            return False;
         end if;
         for J in 1 .. Count loop
            if Corr (I, J) /= Corr (J, I)
              or else not Check.Math.Is_Finite (Corr (I, J))
              or else abs Corr (I, J) > 1.0
            then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Correlation_Valid;
   procedure Set_Near_Limit_Note
     (X     : Measured_4;
      Count : Positive;
      Names : String;
      Open  : Boolean_Mask;
      Note  : in out Ricemath_Materials_Optical.Note)
   is
      First : Positive := 1;
   begin
      for I in 1 .. Count loop
         if Open (I)
           and then X (I).Std_Dev > 0.0
           and then X (I).Value - Two * X (I).Std_Dev <= 0.0
         then
            declare
               Last : Natural := First;
            begin
               --  Names holds the input names separated by spaces.
               for K in 1 .. I - 1 loop
                  while Names (First) /= ' ' loop
                     First := First + 1;
                  end loop;
                  First := First + 1;
               end loop;
               Last := First;
               while Last < Names'Last and then Names (Last + 1) /= ' ' loop
                  Last := Last + 1;
               end loop;
               declare
                  Text : constant String :=
                    "near_limit: " & Names (First .. Last);
               begin
                  Note.Kind := Near_Limit;
                  Note.Length := Text'Length;
                  Note.Text (1 .. Text'Length) := Text;
               end;
            end;
            exit;
         end if;
      end loop;
   end Set_Near_Limit_Note;
   function Propagate_4
     (Plain : Real_Result;
      Count : Positive;
      X     : Measured_4;
      Names : String;
      Corr  : Correlation_4;
      G     : Gradient_4;
      Open  : Boolean_Mask) return Output_4_Result;
   function Propagate_4
     (Plain : Real_Result;
      Count : Positive;
      X     : Measured_4;
      Names : String;
      Corr  : Correlation_4;
      G     : Gradient_4;
      Open  : Boolean_Mask) return Output_4_Result
   is
      Sd     : Real;
      Var    : Real := 0.0;
      Scaled : Std_Dev_Result;
      Note   : Ricemath_Materials_Optical.Note;
   begin
      if not Std_Devs_Valid (X, Count) then
         return
           Output_4_Errors.Invalid
             ("std_dev", "must be finite and not negative");
      end if;
      if not Correlation_Valid (Corr, Count) then
         return
           Output_4_Errors.Invalid ("corr", "must be a valid correlation");
      end if;
      if not Plain.Is_Ok then
         return
           (False,
            Plain.Kind,
            Plain.Name_Length,
            Plain.Reason_Length,
            Plain.Failure);
      end if;
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            if X (I).Std_Dev > 0.0
              and then X (J).Std_Dev > 0.0
              and then Corr (I, J) /= 0.0
            then
               Var :=
                 Var
                 + G (I) * G (J) * Corr (I, J) * X (I).Std_Dev * X (J).Std_Dev;
            end if;
         end loop;
      end loop;
      --  Reject NaN before the conditional square root can turn it into zero.
      if not Check.Math.Is_Finite (Var) then
         Scaled :=
           Scaled_Std_Dev (G, [for I in 1 .. 4 => X (I).Std_Dev], Corr, Count);
         if not Scaled.Is_Ok then
            return Output_4_Errors.Fail;
         end if;
         Sd := Scaled.Value;
      else
         Sd := Check.Math.Sqrt (if Var > 0.0 then Var else 0.0);
      end if;
      Set_Near_Limit_Note (X, Count, Names, Open, Note);
      return (True, No_Value, 0, 0, (Plain.Value, Sd, G, Note));
   exception
      when Constraint_Error =>
         return Output_4_Errors.Fail;
   end Propagate_4;
   function Group_Index
     (Lambda, N, Dn_Dlambda : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result
   is (Propagate_4
         (Group_Index (Lambda.Value, N.Value, Dn_Dlambda.Value),
          3,
          [Lambda, N, Dn_Dlambda, Exact (0.0)],
          "lambda n dn_dlambda",
          Corr,
          [-Dn_Dlambda.Value, 1.0, -Lambda.Value, 0.0],
          [True, True, False, False]));
   function Abbe_Number
     (N_D, N_F, N_C : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result
   is (Propagate_4
         (Abbe_Number (N_D.Value, N_F.Value, N_C.Value),
          3,
          [N_D, N_F, N_C, Exact (0.0)],
          "n_d n_f n_c",
          Corr,
          [1.0 / (N_F.Value - N_C.Value),
           -(N_D.Value - 1.0) / ((N_F.Value - N_C.Value)**2),
           (N_D.Value - 1.0) / ((N_F.Value - N_C.Value)**2),
           0.0],
          [True, True, True, False]));
   function Conrady
     (Lambda, A, B, C : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result
   is
      L : constant Real := Lambda.Value;
   begin
      return
        Propagate_4
          (Cy.Conrady (L, A.Value, B.Value, C.Value),
           4,
           [Lambda, A, B, C],
           "lambda a b c",
           Corr,
           [-B.Value / (L * L)
            - Real (Conrady_Power)
              * C.Value
              / Check.Math.Powf (L, Real (Conrady_Power) + 1.0),
            1.0,
            1.0 / L,
            1.0 / Check.Math.Powf (L, Real (Conrady_Power))],
           [True, False, False, False]);
   exception
      when Constraint_Error =>
         return Output_4_Errors.Fail;
   end Conrady;
end Ricemath_Materials_Optical.Derived;
