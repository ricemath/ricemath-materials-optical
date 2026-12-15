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
   function Differentiate
     (N : Real_Result; Lambda : Real; Terms : Term_Array) return Triple_Result;

   function Positive_Index (N : Real) return Real_Result
   is (if not Math.Is_Finite (N)
       then Check.Fail
       elsif N <= 0.0
       then Check.Fail ("n is not greater than 0: no refractive index")
       else Check.Success (N));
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
   function Differentiate
     (N : Real_Result; Lambda : Real; Terms : Term_Array) return Triple_Result
   is
      Dn, D2n : Real := 0.0;
      C, P    : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      for Row of Terms loop
         C := Row (1);
         P := Row (2);
         if abs C > 0.0 and then abs P > 0.0 then
            Dn := Dn + C * P * Math.Powf (Lambda, P - 1.0);
            if abs (P - 1.0) > 0.0 then
               D2n := D2n + C * P * (P - 1.0) * Math.Powf (Lambda, P - 2.0);
            end if;
         end if;
      end loop;
      return Finish (N.Value, Dn, D2n);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Differentiate;
   function Cauchy_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is (Differentiate (Cauchy (Lambda, A, Terms), Lambda, Terms));
   function Conrady_Derivatives (Lambda, A, B, C : Real) return Triple_Result
   is (Differentiate
         (Conrady (Lambda, A, B, C),
          Lambda,
          [[B, -1.0], [C, -Real (Power_64)]]));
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
