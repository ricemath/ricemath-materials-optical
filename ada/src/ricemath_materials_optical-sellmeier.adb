with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Sellmeier
  with
    SPARK_Mode => Off --  Models use floating arithmetic and square roots.
is
   package Check is new Checks;
   package Math renames Check.Math;
   At_Pole      : constant String :=
     "the wavelength is at a resonance of the model";
   Not_Positive : constant String :=
     "n^2 is not greater than 0: no real refractive index";
   function Failure (R : Real_Result) return Triple_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Terms_Valid
     (Terms : Term_Array; Square : Boolean) return Boolean
   is (for all Row of Terms =>
         Math.Is_Finite (Row (1))
         and then Math.Is_Finite (Row (2))
         and then (Square or else Row (2) >= 0.0));
   function Check_Inputs
     (Lambda, A : Real; Terms : Term_Array; Square : Boolean)
      return Real_Result
   is (if not Check.Positive (Lambda)
       then Check.Invalid ("lambda", True)
       elsif not Math.Is_Finite (A)
       then Check.Invalid ("a")
       elsif not Terms_Valid (Terms, Square)
       then
         Check.Real_Errors.Invalid
           ("terms",
            (if Square
             then "must be finite"
             else "must be finite, with c not negative"))
       else Check.Success (Lambda));
   function Index (S : Real) return Real_Result
   is (if not Math.Is_Finite (S)
       then Check.Fail
       elsif S > 0.0
       then Check.Success (Math.Sqrt (S))
       else Check.Fail (Not_Positive));
   function Sellmeier
     (Lambda, A : Real; Terms : Term_Array) return Real_Result
   is
      Ok    : constant Real_Result := Check_Inputs (Lambda, A, Terms, False);
      S     : Real := One + A;
      Below : Real;
   begin
      if not Ok.Is_Ok then
         return Ok;
      end if;
      for Row of Terms loop
         Below := Lambda - Row (2);
         if abs Below <= 0.0 then
            return Check.Fail (At_Pole);
         end if;
         S :=
           S
           + Row (1)
             * ((Lambda / Below) * (Lambda / (Lambda + Row (2))));
      end loop;
      return Index (S);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Sellmeier;
   function Sellmeier2
     (Lambda, A : Real; Terms : Term_Array) return Real_Result
   is
      Ok     : constant Real_Result := Check_Inputs (Lambda, A, Terms, True);
      Square : constant Real := Lambda * Lambda;
      S      : Real := One + A;
      D      : Real;
   begin
      if not Ok.Is_Ok then
         return Ok;
      end if;
      for Row of Terms loop
         D := Math.Fma (Lambda, Lambda, -Row (2));
         if abs D <= 0.0 then
            return Check.Fail (At_Pole);
         end if;
         S := S + Row (1) * (Square / D);
      end loop;
      return Index (S);
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Sellmeier2;
   function Sellmeier_Derivatives
     (Lambda, A : Real; Terms : Term_Array) return Triple_Result
   is
      Ok             : constant Real_Result :=
        Check_Inputs (Lambda, A, Terms, False);
      S              : Real := One + A;
      S1, S2         : Real := 0.0;
      Below, Q, W, T : Real;
   begin
      if not Ok.Is_Ok then
         return Failure (Ok);
      end if;
      for Row of Terms loop
         Below := Lambda - Row (2);
         if abs Below <= 0.0 then
            return Failure (Check.Fail (At_Pole));
         end if;
         Q := (Lambda / Below) * (Lambda / (Lambda + Row (2)));
         W := (Row (2) / Below) * (Row (2) / (Lambda + Row (2)));
         T := Row (1) * W;
         S := S + Row (1) * Q;
         S1 := S1 - Two * T * Q / Lambda;
         S2 := S2 + Two * T * (3.0 * Q + W) * Q / (Lambda * Lambda);
      end loop;
      declare
         N  : constant Real_Result := Index (S);
         N1 : constant Real_Result :=
           (if N.Is_Ok then Check.Finish (S1 / (Two * N.Value)) else N);
         N2 : constant Real_Result :=
           (if N.Is_Ok and then N1.Is_Ok
            then
              Check.Finish
                ((S2 - Two * N1.Value * N1.Value) / (Two * N.Value))
            else N1);
      begin
         if not N2.Is_Ok then
            return Failure (N2);
         end if;
         return (True, No_Value, 0, 0, [N.Value, N1.Value, N2.Value]);
      end;
   exception
      when Constraint_Error =>
         return Failure (Check.Fail);
   end Sellmeier_Derivatives;
end Ricemath_Materials_Optical.Sellmeier;
