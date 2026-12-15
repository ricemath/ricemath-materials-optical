with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Tabulated is
   package Check is new Checks;
   package Math renames Check.Math;
   package Errors is new Check.Errors (Complex_Results);
   Outside : constant String :=
     "must be inside the wavelength range of the table";
   function Failure (R : Real_Result) return Complex_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function Interpolate_Nk
     (Lambda : Real; Table : Table3) return Complex_Result
   is
      Rules : constant array (1 .. 3) of Check.Rule :=
        [Check.P, Check.N, Check.N];
      L     : constant Real_Result :=
        Check.Validate ("lambda", Lambda, Check.P);
   begin
      if not L.Is_Ok then
         return Failure (L);
      end if;
      for Row of Table loop
         for C in Row'Range loop
            declare
               R : constant Real_Result :=
                 Check.Validate ("table", Row (C), Rules (C));
            begin
               if not R.Is_Ok then
                  return Failure (R);
               end if;
            end;
         end loop;
      end loop;
      if Table'Length < 2 then
         return Errors.Invalid ("table", "needs at least 2 rows");
      end if;
      for I in Table'First .. Table'Last - 1 loop
         if not (Table (I) (1) < Table (I + 1) (1)) then
            return
              Errors.Invalid
                ("table", "the wavelengths must increase strictly");
         end if;
      end loop;
      declare
         First : constant Row3 := Table (Table'First);
         Last  : constant Row3 := Table (Table'Last);
      begin
         if Lambda < First (1) or else Lambda > Last (1) then
            return Errors.Invalid ("lambda", Outside);
         end if;
         if Lambda >= Last (1) then
            return (True, No_Value, 0, 0, (Last (2), Last (3)));
         end if;
      end;
      for I in Table'First .. Table'Last - 1 loop
         if Lambda < Table (I + 1) (1) then
            declare
               A : constant Row3 := Table (I);
               B : constant Row3 := Table (I + 1);
               T : constant Real := (Lambda - A (1)) / (B (1) - A (1));
            begin
               return
                 (True,
                  No_Value,
                  0,
                  0,
                  (Math.Fma (B (2) - A (2), T, A (2)),
                   Math.Fma (B (3) - A (3), T, A (3))));
            end;
         end if;
      end loop;
      return Errors.Invalid ("lambda", Outside);
   exception
      when Constraint_Error =>
         return Errors.Fail;
   end Interpolate_Nk;
   --  Signed endpoint loss is zero at interior nodes; slope is the left
   --  slope minus the right slope.
   function Log_Term (Coefficient, Argument : Real) return Real
   is (if abs Coefficient <= 0.0
       then 0.0
       else Coefficient * Math.Ln (abs Argument));
   function Kk_Node (Energy, X, Loss, Slope : Real) return Real
   is (Log_Term ((Loss + Slope * (Energy - X)) * Half, X - Energy)
       + Log_Term ((Loss - Slope * (X + Energy)) * Half, X + Energy));
   function Kk_Eps1 (Energy, Eps_Inf : Real; Table : Table2) return Real_Result
   is
      E                          : constant Real_Result :=
        Check.Validate ("energy", Energy, Check.P);
      F                          : constant Real_Result :=
        Check.Validate ("eps_inf", Eps_Inf, Check.F);
      Sum, Previous, Slope, Edge : Real;
   begin
      if not E.Is_Ok then
         return E;
      elsif not F.Is_Ok then
         return F;
      end if;
      for Row of Table loop
         for C in Row'Range loop
            declare
               R : constant Real_Result :=
                 Check.Validate
                   ("table", Row (C), (if C = 1 then Check.P else Check.N));
            begin
               if not R.Is_Ok then
                  return R;
               end if;
            end;
         end loop;
      end loop;
      if Table'Length < 2 then
         return Check.Real_Errors.Invalid ("table", "needs at least 2 rows");
      end if;
      for I in Table'First .. Table'Last - 1 loop
         if not (Table (I) (1) < Table (I + 1) (1)) then
            return
              Check.Real_Errors.Invalid
                ("table", "the energies must increase strictly");
         end if;
      end loop;
      declare
         First  : constant Row2 := Table (Table'First);
         Last   : constant Row2 := Table (Table'Last);
         Silent : Boolean := True;
      begin
         if (abs (Energy - First (1)) <= 0.0 and then First (2) > 0.0)
           or else (abs (Energy - Last (1)) <= 0.0 and then Last (2) > 0.0)
         then
            return Check.Fail ("the endpoint integral diverges");
         end if;
         for Row of Table loop
            Silent := Silent and then abs Row (2) <= 0.0;
         end loop;
         if Silent then
            return Check.Success (Eps_Inf);
         end if;
         Sum := Last (2) - First (2);
         Previous := 0.0;
         for I in Table'First .. Table'Last - 1 loop
            Slope :=
              (Table (I + 1) (2) - Table (I) (2))
              / (Table (I + 1) (1) - Table (I) (1));
            Edge :=
              (if abs (Table (I) (1) - First (1)) <= 0.0
               then -Table (I) (2)
               else 0.0);
            Sum :=
              Sum + Kk_Node (Energy, Table (I) (1), Edge, Previous - Slope);
            Previous := Slope;
         end loop;
         Sum := Sum + Kk_Node (Energy, Last (1), Last (2), Previous);
         return Check.Finish (Math.Fma (Two / Pi, Sum, Eps_Inf));
      end;
   exception
      when Constraint_Error =>
         return Check.Fail;
   end Kk_Eps1;
end Ricemath_Materials_Optical.Tabulated;
