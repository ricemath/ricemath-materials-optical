with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Polynomial is
   package Check is new Checks;
   package Math renames Check.Math;
   function Failure (R : Real_Result) return Triple_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Index_From_Square (S : Real) return Real_Result
   is (if not Math.Is_Finite (S)
       then Check.Fail
       elsif S <= 0.0
       then Check.Fail ("n^2 is not greater than 0: no real refractive index")
       else Check.Success (Math.Sqrt (S)));
   function From_Sums (S : Triple) return Triple_Result;
   function From_Sums (S : Triple) return Triple_Result is
      N       : constant Real_Result := Index_From_Square (S (1));
      Dn, D2n : Real;
   begin
      if not N.Is_Ok then
         return Failure (N);
      end if;
      Dn := S (2) / (2.0 * N.Value);
      if not Math.Is_Finite (Dn) then
         return Failure (Check.Fail);
      end if;
      D2n := (S (3) - 2.0 * Dn * Dn) / (2.0 * N.Value);
      if not Math.Is_Finite (D2n) then
         return Failure (Check.Fail);
      end if;
      return (True, No_Value, 0, 0, [N.Value, Dn, D2n]);
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end From_Sums;
   procedure Add_Power
     (S : in out Triple; Lambda, K, E : Real; Derivatives : Boolean);
   procedure Add_Power
     (S : in out Triple; Lambda, K, E : Real; Derivatives : Boolean) is
   begin
      S (1) := S (1) + K * Math.Powf (Lambda, E);
      if Derivatives and then abs E > 0.0 then
         S (2) := S (2) + K * E * Math.Powf (Lambda, E - 1.0);
         if abs (E - 1.0) > 0.0 then
            S (3) := S (3) + K * E * (E - 1.0) * Math.Powf (Lambda, E - 2.0);
         end if;
      end if;
   end Add_Power;
   function Compute_Polynomial
     (Lambda, A : Real; Terms : Term_Array; Derivatives : Boolean)
      return Triple_Result;
   function Compute_Polynomial
     (Lambda, A : Real; Terms : Term_Array; Derivatives : Boolean)
      return Triple_Result
   is
      S    : Triple := [A, 0.0, 0.0];
      L    : constant Real_Result :=
        Check.Validate ("lambda", Lambda, Check.P);
      Head : constant Real_Result := Check.Validate ("a", A, Check.F);
   begin
      if not L.Is_Ok then
         return Failure (L);
      elsif not Head.Is_Ok then
         return Failure (Head);
      end if;
      for Row of Terms loop
         for V of Row loop
            if not Math.Is_Finite (V) then
               return Failure (Check.Invalid ("terms"));
            end if;
         end loop;
      end loop;
      for Row of Terms loop
         if abs Row (1) > 0.0 then
            Add_Power (S, Lambda, Row (1), Row (2), Derivatives);
         end if;
      end loop;
      if Derivatives then
         return From_Sums (S);
      end if;
      declare
         N : constant Real_Result := Index_From_Square (S (1));
      begin
         return
           (if N.Is_Ok
            then (True, No_Value, 0, 0, [N.Value, 0.0, 0.0])
            else Failure (N));
      end;
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Compute_Polynomial;
   function Compute_Formula4
     (Lambda : Real; C : Coefficients; Derivatives : Boolean)
      return Triple_Result;
   function Compute_Formula4
     (Lambda : Real; C : Coefficients; Derivatives : Boolean)
      return Triple_Result
   is
      S          : Triple := [C (1), 0.0, 0.0];
      D, T, U, Q : Real;
      L          : constant Real_Result :=
        Check.Validate ("lambda", Lambda, Check.P);
   begin
      if not L.Is_Ok then
         return Failure (L);
      end if;
      for I in C'Range loop
         declare
            R : constant Real_Result :=
              Check.Validate
                ("c", C (I), (if I in 4 | 8 then Check.N else Check.F));
         begin
            if not R.Is_Ok then
               return Failure (R);
            end if;
         end;
      end loop;
      for J in 0 .. 1 loop
         declare
            I : constant Positive := 2 + J * 4;
         begin
            if abs C (I) > 0.0 then
               D :=
                 Math.Fma (Lambda, Lambda, -Math.Powf (C (I + 2), C (I + 3)));
               if abs D <= 0.0 then
                  return
                    Failure
                      (Check.Fail
                         ("the wavelength is at a resonance of the model"));
               end if;
               T := C (I) * Math.Powf (Lambda, C (I + 1)) / D;
               S (1) := S (1) + T;
               if Derivatives then
                  U := C (I + 1) / Lambda - 2.0 * Lambda / D;
                  Q :=
                    U
                    * U
                    - C (I + 1) / (Lambda * Lambda)
                    - 2.0 / D
                    + 4.0 * (Lambda * Lambda) / (D * D);
                  S (2) := S (2) + T * U;
                  S (3) := S (3) + T * Q;
               end if;
            end if;
         end;
      end loop;
      for J in 0 .. 3 loop
         declare
            I : constant Positive := 10 + 2 * J;
         begin
            if abs C (I) > 0.0 then
               Add_Power (S, Lambda, C (I), C (I + 1), Derivatives);
            end if;
         end;
      end loop;
      if Derivatives then
         return From_Sums (S);
      end if;
      declare
         N : constant Real_Result := Index_From_Square (S (1));
      begin
         return
           (if N.Is_Ok
            then (True, No_Value, 0, 0, [N.Value, 0.0, 0.0])
            else Failure (N));
      end;
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Compute_Formula4;
   function First (R : Triple_Result) return Real_Result
   is (if R.Is_Ok
       then Check.Success (R.Value (1))
       else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
   function Polynomial
     (Lambda, A : Real; Terms : Term_Array) return Real_Result
   is (First (Compute_Polynomial (Lambda, A, Terms, False)));
   function Formula4 (Lambda : Real; C : Coefficients) return Real_Result
   is (First (Compute_Formula4 (Lambda, C, False)));
   function Polynomial_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is (Compute_Polynomial (Lambda, A, Terms, True));
   function Formula4_Derivatives
     (Lambda : Real; C : Coefficients) return Triple_Result
   is (Compute_Formula4 (Lambda, C, True));
end Ricemath_Materials_Optical.Polynomial;
