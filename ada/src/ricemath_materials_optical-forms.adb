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
   function Failure (R : Real_Result) return Triple_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Finish (N, Dn, D2n : Real) return Triple_Result
   is (if Math.Is_Finite (Dn) and then Math.Is_Finite (D2n)
       then (True, No_Value, 0, 0, [N, Dn, D2n])
       else Failure (Check.Fail));
   function Gas_All
     (Lambda, A : Real; Terms : Term_Array; Derivatives : Boolean)
      return Triple_Result;
   function Gas_All
     (Lambda, A : Real; Terms : Term_Array; Derivatives : Boolean)
      return Triple_Result
   is
      U, M, D, N, Up, Upp, Q : Real;
      Dn, D2n                : Real := 0.0;
   begin
      if not Check.Positive (Lambda) then
         return Failure (Check.Invalid ("lambda", True));
      elsif not Math.Is_Finite (A) then
         return Failure (Check.Invalid ("a"));
      end if;
      if (for some Row of Terms =>
            (for some V of Row => not Math.Is_Finite (V)))
      then
         return Failure (Check.Invalid ("terms"));
      end if;
      U := 1.0 / (Lambda * Lambda);
      M := A;
      for Row of Terms loop
         D := Row (2) - U;
         if abs D <= 0.0 then
            return Failure (Check.Fail (Pole));
         end if;
         M := M + Row (1) / D;
      end loop;
      N := 1.0 + M;
      if not Math.Is_Finite (N) then
         return Failure (Check.Fail);
      elsif N <= 0.0 then
         return Failure (Check.Fail ("n is not greater than 0"));
      end if;
      if Derivatives then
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
      end if;
      return Finish (N, Dn, D2n);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Gas_All;
   function Value (R : Triple_Result) return Real_Result
   is (if R.Is_Ok
       then Check.Success (R.Value (1))
       else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
   function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result
   is (Value (Gas_All (Lambda, A, Terms, False)));
   function Gas_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is (Gas_All (Lambda, A, Terms, True));
   type Vector is array (Positive range <>) of Real;
   function Solid
     (Lambda : Real; C : Vector; Retro : Boolean) return Real_Result;
   function Solid
     (Lambda : Real; C : Vector; Retro : Boolean) return Real_Result
   is
      L2, D, R, E, G : Real;
   begin
      if not Check.Positive (Lambda) then
         return Check.Invalid ("lambda", True);
      elsif (for some V of C => not Math.Is_Finite (V)) then
         return Check.Invalid ("c");
      end if;
      if Retro then
         L2 := Lambda * Lambda;
      end if;
      D := Math.Fma (Lambda, Lambda, -C (3));
      if abs D <= 0.0 then
         return Check.Fail (Pole);
      end if;
      if Retro then
         R := (C (1) + (C (2) * L2) / D) + C (4) * L2;
         return
           (if R >= 1.0
            then Check.Fail ("the Lorentz-Lorenz sum is at least 1")
            else Square ((1.0 + 2.0 * R) / (1.0 - R)));
      end if;
      E := Lambda - C (5);
      G := E * E + C (6);
      return
        (if abs G <= 0.0
         then Check.Fail (Pole)
         else Square ((C (1) + C (2) / D) + (C (4) * E) / G));
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Solid;
   function Retro (Lambda : Real; C : Four) return Real_Result
   is (Solid (Lambda, Vector (C), True));
   function Exotic (Lambda : Real; C : Six) return Real_Result
   is (Solid (Lambda, Vector (C), False));
   function Differentiate
     (Lambda : Real; C : Vector; Retro : Boolean) return Triple_Result;
   function Differentiate
     (Lambda : Real; C : Vector; Retro : Boolean) return Triple_Result
   is
      N                                             : constant Real_Result :=
        Solid (Lambda, C, Retro);
      L2, D, R, Q, Rp, Rpp, H, Sp, Spp, Dn, E, G, T : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      D := Math.Fma (Lambda, Lambda, -C (3));
      if Retro then
         L2 := Lambda * Lambda;
         R := (C (1) + (C (2) * L2) / D) + C (4) * L2;
         Q := (C (2) / D) * (C (3) / D);
         Rp := -2.0 * Q * Lambda + 2.0 * C (4) * Lambda;
         Rpp := Q * (8.0 * (L2 / D) - 2.0) + 2.0 * C (4);
         H := 1.0 - R;
         Sp := 3.0 * (Rp / H) / H;
         Spp := (3.0 / H) * ((Rpp + 2.0 * Rp * (Rp / H)) / H);
      else
         E := Lambda - C (5);
         G := E * E + C (6);
         Q := (C (2) / D) / D;
         T := (C (4) / G) / G;
         Sp := -2.0 * Q * Lambda + T * (C (6) - E * E);
         Spp :=
           Q
           * (8.0 * ((Lambda * Lambda) / D) - 2.0)
           + 2.0 * T * (E / G) * (E * E - 3.0 * C (6));
      end if;
      Dn := Sp / (2.0 * N.Value);
      return Finish (N.Value, Dn, (Spp - 2.0 * Dn * Dn) / (2.0 * N.Value));
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Differentiate;
   function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result
   is (Differentiate (Lambda, Vector (C), True));
   function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result
   is (Differentiate (Lambda, Vector (C), False));
end Ricemath_Materials_Optical.Forms;
