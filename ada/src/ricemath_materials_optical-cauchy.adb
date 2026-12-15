with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Cauchy
  with
    SPARK_Mode => Off --  Models use floating arithmetic and elementary powers.
is
   package Check is new Checks;
   package Math renames Check.Math;
   Pole_64  : constant Long_Float := 0.028;
   Power_64 : constant Long_Float := 3.5;
   function Positive_Index (N : Real) return Real_Result;
   function Failure (R : Real_Result) return Triple_Result;
   function Finish (N, Dn, D2n : Real) return Triple_Result;
   function Powers (Lambda : Real; Terms : Term_Array) return Pair;

   function Positive_Index (N : Real) return Real_Result is
   begin
      if not Math.Is_Finite (N) then
         return Check.Fail;
      elsif N <= 0.0 then
         return Check.Fail ("n is not greater than 0: no refractive index");
      end if;
      return Check.Success (N);
   end Positive_Index;
   function Cauchy (Lambda, A : Real; Terms : Term_Array) return Real_Result is
      N : Real := A;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Math.Is_Finite (A) then
         return Check.Invalid ("a");
      end if;
      for Row of Terms loop
         for V of Row loop
            if not Math.Is_Finite (V) then
               return Check.Invalid ("terms");
            end if;
         end loop;
      end loop;
      for Row of Terms loop
         N := N + Row (1) * Math.Powf (Lambda, Row (2));
      end loop;
      return Positive_Index (N);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Cauchy;
   function Conrady (Lambda, A, B, C : Real) return Real_Result is
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Math.Is_Finite (A) then
         return Check.Invalid ("a");
      elsif not Math.Is_Finite (B) then
         return Check.Invalid ("b");
      elsif not Math.Is_Finite (C) then
         return Check.Invalid ("c");
      end if;
      return
        Positive_Index
          ((A + B / Lambda) + C / Math.Powf (Lambda, Real (Power_64)));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Conrady;
   function Herzberger (Lambda : Real; C : Six) return Real_Result is
      D, L, L2, N : Real;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      end if;
      for V of C loop
         if not Math.Is_Finite (V) then
            return Check.Invalid ("c");
         end if;
      end loop;
      D := Math.Fma (Lambda, Lambda, -Real (Pole_64));
      if abs D <= 0.0 then
         return Check.Fail ("the wavelength is at the pole of the model");
      end if;
      L := 1.0 / D;
      L2 := Lambda * Lambda;
      N := C (1) + C (2) * L;
      N := N + (C (3) * L) * L;
      N := N + C (4) * L2;
      N := N + (C (5) * L2) * L2;
      N := N + ((C (6) * L2) * L2) * L2;
      return Positive_Index (N);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Herzberger;
   function Failure (R : Real_Result) return Triple_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Finish (N, Dn, D2n : Real) return Triple_Result is
   begin
      if not Math.Is_Finite (Dn) or else not Math.Is_Finite (D2n) then
         return Failure (Check.Fail);
      end if;
      return (True, No_Value, 0, 0, [N, Dn, D2n]);
   end Finish;
   function Powers (Lambda : Real; Terms : Term_Array) return Pair is
      Dn, D2n : Real := 0.0;
   begin
      for Row of Terms loop
         declare
            C : constant Real := Row (1);
            P : constant Real := Row (2);
         begin
            if abs C > 0.0 and then abs P > 0.0 then
               Dn := Dn + C * P * Math.Powf (Lambda, P - 1.0);
               if abs (P - 1.0) > 0.0 then
                  D2n := D2n + C * P * (P - 1.0) * Math.Powf (Lambda, P - 2.0);
               end if;
            end if;
         end;
      end loop;
      return [Dn, D2n];
   end Powers;
   function Cauchy_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is
      N : constant Real_Result := Cauchy (Lambda, A, Terms);
      D : Pair;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      D := Powers (Lambda, Terms);
      return Finish (N.Value, D (1), D (2));
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Cauchy_Derivatives;
   function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result
   is
      N : constant Real_Result := Conrady (Lambda, A, B, C);
      D : Pair;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      D := Powers (Lambda, [[B, -1.0], [C, -Real (Power_64)]]);
      return Finish (N.Value, D (1), D (2));
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Conrady_Derivatives;
   function Herzberger_Derivatives
     (Lambda : Real; C : Six) return Triple_Result
   is
      N                       : constant Real_Result := Herzberger (Lambda, C);
      L, L2, Lp, Lpp, Dn, D2n : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      L := 1.0 / Math.Fma (Lambda, Lambda, -Real (Pole_64));
      L2 := Lambda * Lambda;
      Lp := -2.0 * Lambda * L * L;
      Lpp := 8.0 * L2 * L * L * L - 2.0 * L * L;
      Dn :=
        C (2)
        * Lp
        + 2.0 * C (3) * L * Lp
        + 2.0 * C (4) * Lambda
        + 4.0 * C (5) * L2 * Lambda
        + 6.0 * C (6) * L2 * L2 * Lambda;
      D2n :=
        C (2)
        * Lpp
        + 2.0 * C (3) * (Lp * Lp + L * Lpp)
        + 2.0 * C (4)
        + 12.0 * C (5) * L2
        + 30.0 * C (6) * L2 * L2;
      return Finish (N.Value, Dn, D2n);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Herzberger_Derivatives;
end Ricemath_Materials_Optical.Cauchy;
