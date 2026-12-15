with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Forms is
   package Check is new Checks;
   package Math renames Check.Math;
   Pole : constant String := "the wavelength is at a pole of the model";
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
   type Vector is array (Positive range <>) of Real;
   function Differentiate
     (Lambda : Real; C : Vector; Retro : Boolean; N, L2, D, R, E, G : Real)
      return Triple_Result;
   function Differentiate
     (Lambda : Real; C : Vector; Retro : Boolean; N, L2, D, R, E, G : Real)
      return Triple_Result
   is
      Q, Rp, Rpp, H, Sp, Spp, Dn, T : Real;
   begin
      if Retro then
         Q := (C (2) / D) * (C (3) / D);
         Rp := -2.0 * Q * Lambda + 2.0 * C (4) * Lambda;
         Rpp := Q * (8.0 * (L2 / D) - 2.0) + 2.0 * C (4);
         H := 1.0 - R;
         Sp := 3.0 * (Rp / H) / H;
         Spp := (3.0 / H) * ((Rpp + 2.0 * Rp * (Rp / H)) / H);
      else
         Q := (C (2) / D) / D;
         T := (C (4) / G) / G;
         Sp := -2.0 * Q * Lambda + T * (C (6) - E * E);
         Spp :=
           Q
           * (8.0 * ((Lambda * Lambda) / D) - 2.0)
           + 2.0 * T * (E / G) * (E * E - 3.0 * C (6));
      end if;
      Dn := Sp / (2.0 * N);
      return Finish (N, Dn, (Spp - 2.0 * Dn * Dn) / (2.0 * N));
   end Differentiate;
   function Solid
     (Lambda : Real; C : Vector; Retro, Derivatives : Boolean)
      return Triple_Result;
   function Solid
     (Lambda : Real; C : Vector; Retro, Derivatives : Boolean)
      return Triple_Result
   is
      L2, D, R, E, G : Real := 0.0;
      S, N           : Real;
   begin
      if not Check.Positive (Lambda) then
         return Failure (Check.Invalid ("lambda", True));
      elsif (for some V of C => not Math.Is_Finite (V)) then
         return Failure (Check.Invalid ("c"));
      end if;
      if Retro then
         L2 := Lambda * Lambda;
      end if;
      D := Math.Fma (Lambda, Lambda, -C (3));
      if abs D <= 0.0 then
         return Failure (Check.Fail (Pole));
      end if;
      if Retro then
         R := (C (1) + (C (2) * L2) / D) + C (4) * L2;
         if R >= 1.0 then
            return
              Failure (Check.Fail ("the Lorentz-Lorenz sum is at least 1"));
         end if;
         S := (1.0 + 2.0 * R) / (1.0 - R);
      else
         E := Lambda - C (5);
         G := E * E + C (6);
         if abs G <= 0.0 then
            return Failure (Check.Fail (Pole));
         end if;
         S := (C (1) + C (2) / D) + (C (4) * E) / G;
      end if;
      if not Math.Is_Finite (S) then
         return Failure (Check.Fail);
      elsif S <= 0.0 then
         return
           Failure
             (Check.Fail
                ("n^2 is not greater than 0: no real refractive index"));
      end if;
      N := Math.Sqrt (S);
      if not Derivatives then
         return Finish (N, 0.0, 0.0);
      end if;
      return Differentiate (Lambda, C, Retro, N, L2, D, R, E, G);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Solid;
   function Value (R : Triple_Result) return Real_Result
   is (if R.Is_Ok
       then Check.Success (R.Value (1))
       else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
   function Gas (Lambda, A : Real; Terms : Term_Array) return Real_Result
   is (Value (Gas_All (Lambda, A, Terms, False)));
   function Gas_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is (Gas_All (Lambda, A, Terms, True));
   function Retro (Lambda : Real; C : Four) return Real_Result
   is (Value (Solid (Lambda, Vector (C), True, False)));
   function Exotic (Lambda : Real; C : Six) return Real_Result
   is (Value (Solid (Lambda, Vector (C), False, False)));
   function Retro_Derivatives (Lambda : Real; C : Four) return Triple_Result
   is (Solid (Lambda, Vector (C), True, True));
   function Exotic_Derivatives (Lambda : Real; C : Six) return Triple_Result
   is (Solid (Lambda, Vector (C), False, True));
end Ricemath_Materials_Optical.Forms;
