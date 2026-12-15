with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Forms is
   package Check is new Checks;
   package Math renames Check.Math;
   Pole : constant String := "the wavelength is at a pole of the model";
   function Square (S : Real) return Real_Result
   is (if not Math.Is_Finite (S)
       then Check.Fail
       elsif S <= 0.0
       then Check.Fail ("n^2 is not greater than 0: no real refractive index")
       else Check.Success (Math.Sqrt (S)));
   function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result is
      U, M, D, N : Real;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif not Math.Is_Finite (A) then
         return Check.Invalid ("a");
      end if;
      if (for some Row of Terms =>
            (for some V of Row => not Math.Is_Finite (V)))
      then
         return Check.Invalid ("terms");
      end if;
      U := 1.0 / (Lambda * Lambda);
      M := A;
      for Row of Terms loop
         D := Row (2) - U;
         if abs D <= 0.0 then
            return Check.Fail (Pole);
         end if;
         M := M + Row (1) / D;
      end loop;
      N := 1.0 + M;
      return
        (if not Math.Is_Finite (N)
         then Check.Fail
         elsif N <= 0.0
         then Check.Fail ("n is not greater than 0")
         else Check.Success (N));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Gas;
   function Retro (Lambda : Real; C : Four) return Real_Result is
      L2, D, R : Real;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      end if;
      if (for some V of C => not Math.Is_Finite (V)) then
         return Check.Invalid ("c");
      end if;
      L2 := Lambda * Lambda;
      D := Math.Fma (Lambda, Lambda, -C (3));
      if abs D <= 0.0 then
         return Check.Fail (Pole);
      end if;
      R := (C (1) + (C (2) * L2) / D) + C (4) * L2;
      if R >= 1.0 then
         return Check.Fail ("the Lorentz-Lorenz sum is at least 1");
      end if;
      return Square ((1.0 + 2.0 * R) / (1.0 - R));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Retro;
   function Exotic (Lambda : Real; C : Six) return Real_Result is
      D, E, G : Real;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      end if;
      if (for some V of C => not Math.Is_Finite (V)) then
         return Check.Invalid ("c");
      end if;
      D := Math.Fma (Lambda, Lambda, -C (3));
      if abs D <= 0.0 then
         return Check.Fail (Pole);
      end if;
      E := Lambda - C (5);
      G := E * E + C (6);
      if abs G <= 0.0 then
         return Check.Fail (Pole);
      end if;
      return Square ((C (1) + C (2) / D) + (C (4) * E) / G);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Exotic;
   function Failure (R : Real_Result) return Triple_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Finish (N, Dn, D2n : Real) return Triple_Result
   is (if Math.Is_Finite (Dn) and then Math.Is_Finite (D2n)
       then (True, No_Value, 0, 0, [N, Dn, D2n])
       else Failure (Check.Fail));
   function Gas_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is
      N                : constant Real_Result := Gas (Lambda, A, Terms);
      U, Up, Upp, D, Q : Real;
      Dn, D2n          : Real := 0.0;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      U := 1.0 / (Lambda * Lambda);
      Up := -2.0 * U / Lambda;
      Upp := 6.0 * (U / Lambda) / Lambda;
      for Row of Terms loop
         if abs Row (1) > 0.0 then
            D := Row (2) - U;
            Q := (Row (1) / D) / D;
            Dn := Dn + Q * Up;
            D2n := D2n + Q * (Upp + 2.0 * Up * (Up / D));
         end if;
      end loop;
      return Finish (N.Value, Dn, D2n);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Gas_Derivatives;
   function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result is
      N                                    : constant Real_Result :=
        Retro (Lambda, C);
      L2, D, R, Q, Rp, Rpp, H, Sp, Spp, Dn : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      L2 := Lambda * Lambda;
      D := Math.Fma (Lambda, Lambda, -C (3));
      R := (C (1) + (C (2) * L2) / D) + C (4) * L2;
      Q := (C (2) / D) * (C (3) / D);
      Rp := -2.0 * Q * Lambda + 2.0 * C (4) * Lambda;
      Rpp := Q * (8.0 * (L2 / D) - 2.0) + 2.0 * C (4);
      H := 1.0 - R;
      Sp := 3.0 * (Rp / H) / H;
      Spp := (3.0 / H) * ((Rpp + 2.0 * Rp * (Rp / H)) / H);
      Dn := Sp / (2.0 * N.Value);
      return Finish (N.Value, Dn, (Spp - 2.0 * Dn * Dn) / (2.0 * N.Value));
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Retro_Derivatives;
   function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result is
      N                          : constant Real_Result := Exotic (Lambda, C);
      D, E, G, Q, T, Sp, Spp, Dn : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      D := Math.Fma (Lambda, Lambda, -C (3));
      E := Lambda - C (5);
      G := E * E + C (6);
      Q := (C (2) / D) / D;
      T := (C (4) / G) / G;
      Sp := -2.0 * Q * Lambda + T * (C (6) - E * E);
      Spp :=
        Q
        * (8.0 * ((Lambda * Lambda) / D) - 2.0)
        + 2.0 * T * (E / G) * (E * E - 3.0 * C (6));
      Dn := Sp / (2.0 * N.Value);
      return Finish (N.Value, Dn, (Spp - 2.0 * Dn * Dn) / (2.0 * N.Value));
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Exotic_Derivatives;
end Ricemath_Materials_Optical.Forms;
