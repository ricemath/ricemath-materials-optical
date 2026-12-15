with AUnit.Assertions;
with Brendel_Bormann_Tests;
with Fixture_Reader;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Derived;
with Ricemath_Materials_Optical_Math;

package body Cauchy_Derived_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Brendel_Bormann_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;
   subtype Function_Id is Positive range 1 .. 10;
   function Function_Name (Id : Function_Id) return String
   is (case Id is
         when 1  => "cauchy",
         when 2  => "conrady",
         when 3  => "herzberger",
         when 4  => "cauchy_derivatives",
         when 5  => "conrady_derivatives",
         when 6  => "herzberger_derivatives",
         when 7  => "group_index",
         when 8  => "group_velocity_dispersion",
         when 9  => "dispersion_parameter",
         when 10 => "abbe_number");
   function Items (Text : String) return Field_Vectors.Vector;
   function Items (Text : String) return Field_Vectors.Vector is
      V     : Field_Vectors.Vector;
      Start : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ',' then
            V.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      V.Append (Text (Start .. Text'Last));
      return V;
   end Items;
   generic
      type Real is digits <>;
      Suffix : String;
   package Cases is
      procedure Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Differences (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Silica_Signs (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package C is new Lib.Cauchy;
      package D is new Lib.Derived;
      package Math is new Ricemath_Materials_Optical_Math (Real);
      use type Lib.Error_Kind;
      use type C.Triple;
      type Vector is array (Positive range <>) of Real;
      Nan : constant Real := Real (To_Long_Float ("NaN"));
      Inf : constant Real := Real (To_Long_Float ("Infinity"));
      function Named (R : Lib.Real_Result; N : String) return Boolean
      is (not R.Is_Ok
          and then R.Kind = Lib.Invalid_Input
          and then R.Failure.Name = N);
      function Pack (R : Lib.Real_Result) return C.Triple_Result;
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result;
      procedure Check_Row (Row : Field_Vectors.Vector; Id : Positive);
      function Pack (R : Lib.Real_Result) return C.Triple_Result is
      begin
         if R.Is_Ok then
            return (True, Lib.No_Value, 0, 0, [R.Value, 0.0, 0.0]);
         end if;
         return (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
      end Pack;
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result is
         Terms : C.Term_Array (1 .. (A'Length - 2) / 2);
      begin
         if Id = 1 or else Id = 4 then
            for I in Terms'Range loop
               Terms (I) := [A (2 * I + 1), A (2 * I + 2)];
            end loop;
         end if;
         case Id is
            when 1      =>
               return Pack (C.Cauchy (A (1), A (2), Terms));

            when 2      =>
               return Pack (C.Conrady (A (1), A (2), A (3), A (4)));

            when 3      =>
               return Pack (C.Herzberger (A (1), C.Six (A (2 .. 7))));

            when 4      =>
               return C.Cauchy_Derivatives (A (1), A (2), Terms);

            when 5      =>
               return C.Conrady_Derivatives (A (1), A (2), A (3), A (4));

            when 6      =>
               return C.Herzberger_Derivatives (A (1), C.Six (A (2 .. 7)));

            when 7      =>
               return Pack (D.Group_Index (A (1), A (2), A (3)));

            when 8      =>
               return Pack (D.Group_Velocity_Dispersion (A (1), A (2)));

            when 9      =>
               return Pack (D.Dispersion_Parameter (A (1), A (2)));

            when others =>
               return Pack (D.Abbe_Number (A (1), A (2), A (3)));
         end case;
      end Evaluate;
      procedure Check_Row (Row : Field_Vectors.Vector; Id : Positive) is
         Args : constant Field_Vectors.Vector := Items (Row (2));
         A    : Vector (1 .. Natural (Args.Length));
      begin
         for I in A'Range loop
            A (I) := Real (To_Long_Float (Args (I)));
         end loop;
         declare
            R   : constant C.Triple_Result := Evaluate (Id, A);
            Msg : constant String := Function_Name (Id) & ": " & Row (2);
         begin
            if Row (3) /= "-" then
               Assert (not R.Is_Ok, Msg & " expected error");
               Assert
                 (Row (3)
                  = (if R.Kind = Lib.Invalid_Input
                     then "InvalidInput:" & R.Failure.Name
                     else "NoValue"),
                  Msg);
               return;
            end if;
            Assert (R.Is_Ok, Msg & " unexpected error");
            declare
               O    : constant Field_Vectors.Vector := Items (Row (4));
               Sc   : constant Field_Vectors.Vector := Items (Row (5));
               X    : constant Field_Vectors.Vector := Items (Row (7));
               K    : constant Long_Float := To_Long_Float (Row (6));
               Tiny : constant Long_Float := Long_Float (Lib.Min_Positive);
            begin
               for I in 1 .. Natural (O.Length) loop
                  declare
                     Y      : constant Long_Float := Long_Float (R.Value (I));
                     Oracle : constant Long_Float := To_Long_Float (O (I));
                     B      : constant Long_Float :=
                       Replay.Bound
                         (K,
                          Long_Float (Lib.Epsilon),
                          To_Long_Float (Sc (I)),
                          Tiny);
                  begin
                     Assert (abs (Y - Oracle) <= B, Msg & " route O");
                     if Row (7) /= "-" then
                        Assert
                          (Replay.Route_X
                             (Y, To_Long_Float (X (I)), Oracle, B),
                           Msg & " route X");
                     end if;
                  end;
               end loop;
               if Id in 4 .. 6 then
                  Assert
                    (Replay.Same_Bits
                       (Long_Float (R.Value (1)),
                        Long_Float (Evaluate (Id - 3, A).Value (1))),
                     Msg & " base");
                  if Row (8) = "down" then
                     Assert (R.Value (2) < 0.0, Msg & " route P");
                  end if;
               end if;
            end;
         end;
      end Check_Row;
      procedure Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Counts : array (Function_Id) of Natural := [others => 0];
         procedure Read_Rows (Path : String);
         procedure Read_Rows (Path : String) is
            Tab : constant Table := Read (Path);
         begin
            for Row of Tab.Rows loop
               for Id in Function_Id loop
                  if Row (1) = Function_Name (Id) then
                     Counts (Id) := Counts (Id) + 1;
                     Check_Row (Row, Id);
                  end if;
               end loop;
            end loop;
         end Read_Rows;
      begin
         --  Given generated rows, when replayed, then O, X and errors agree.
         Read_Rows ("tests/fixtures/values" & Suffix & ".tsv");
         Read_Rows ("tests/data/cauchy_derivatives" & Suffix & ".tsv");
         Assert
           (Counts = [20, 20, 21, 31, 23, 30, 15, 11, 11, 18],
            "every function row replayed");
      end Fixtures;
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Previous : C.Triple := [others => Real'Last];
      begin
         --  Given constants, when models run, then the index is exact.
         for L of Vector'[0.001, 0.5, 1.0, 7.0] loop
            Assert (C.Cauchy (L, 1.5, [[0.25, 0.0]]).Value = 1.75, "power 0");
            Assert (C.Conrady (L, 1.5, 0.0, 0.0).Value = 1.5, "constant");
            Assert
              (C.Herzberger (L, [1.5, others => 0.0]).Value = 1.5, "constant");
         end loop;
         for L of Vector'[0.4, 0.5, 0.6, 0.8, 1.0] loop
            declare
               Now : constant C.Triple :=
                 [C.Cauchy (L, 1.5, [[0.004, -2.0], [0.0001, -4.0]]).Value,
                  C.Conrady (L, 1.5, 0.01, 0.001).Value,
                  C.Herzberger (L, [1.4, 0.01, 0.0001, -0.001, 0.0, 0.0])
                    .Value];
            begin
               for I in Now'Range loop
                  Assert (Now (I) < Previous (I), "index falls");
               end loop;
               Previous := Now;
            end;
         end loop;
         for N of Vector'[1.0, 1.444, 3.5] loop
            Assert (D.Group_Index (1.55, N, 0.0).Value = N, "group index");
         end loop;
         for L of Vector'[0.8, 1.55, 2.0] loop
            declare
               B    : constant Real :=
                 D.Group_Velocity_Dispersion (L, -0.04).Value;
               Want : constant Real :=
                 -(2.0 * Lib.Pi * Real (299.792458) / (L * L))
                 * B
                 * Real (0.001);
               Got  : constant Real := D.Dispersion_Parameter (L, -0.04).Value;
            begin
               Assert
                 (abs (Got - Want) <= 16.0 * Lib.Epsilon * abs Want,
                  "D beta2");
            end;
         end loop;
         Assert
           (C.Cauchy_Derivatives
              (Lib.Min_Positive, 1.5, [[0.25, 0.0], [0.5, 1.0]])
              .Value
            = [1.75, 0.5, 0.0],
            "tiny powers");
         Assert (not D.Abbe_Number (1.5, 1.6, 1.6).Is_Ok, "equal indices");
      end Properties;
      procedure Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         --  Given several bad inputs, when checked, then the first is named.
         Assert
           (Named (C.Cauchy (0.0, Nan, [[Nan, 0.0]]), "lambda"), "lambda");
         Assert (Named (C.Cauchy (1.0, Nan, [[Nan, 0.0]]), "a"), "a");
         Assert (Named (C.Cauchy (1.0, 1.5, [[0.0, Nan]]), "terms"), "terms");
         Assert (Named (C.Conrady (-1.0, Nan, Nan, Nan), "lambda"), "lambda");
         Assert (Named (C.Conrady (1.0, Nan, Nan, Nan), "a"), "a");
         Assert (Named (C.Conrady (1.0, 1.5, Nan, Nan), "b"), "b");
         Assert (Named (C.Conrady (1.0, 1.5, 0.0, Nan), "c"), "c");
         Assert
           (Named (C.Herzberger (Nan, [others => Nan]), "lambda"), "lambda");
         Assert
           (Named (C.Herzberger (1.0, [1.5, 0.0, 0.0, 0.0, 0.0, Nan]), "c"),
            "c");
         for A of Vector'[0.0, -1.0, Inf, Nan] loop
            Assert (not C.Cauchy (1.0, A, []).Is_Ok, "no index");
         end loop;
         Assert (not C.Cauchy (0.001, 1.5, [[1.0, -400.0]]).Is_Ok, "overflow");
         Assert (not C.Conrady (1.0, -1.5, 0.0, 0.0).Is_Ok, "negative index");
         Assert (not C.Herzberger (1.0, [others => 0.0]).Is_Ok, "zero index");
         Assert (Named (D.Group_Index (0.0, Nan, Nan), "lambda"), "order");
         Assert (Named (D.Group_Index (1.0, Nan, Nan), "n"), "order");
         Assert (Named (D.Group_Index (1.0, 1.5, Nan), "dn_dlambda"), "order");
         Assert (Named (D.Abbe_Number (Nan, Nan, Nan), "n_d"), "order");
         Assert (Named (D.Abbe_Number (1.5, Nan, Nan), "n_f"), "order");
         Assert (Named (D.Abbe_Number (1.5, 1.6, Nan), "n_c"), "order");
      end Rules;
      procedure Differences (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         H   : constant Real := (if Real'Digits > 6 then 0.0001 else 0.02);
         Tol : constant Real := (if Real'Digits > 6 then 0.0001 else 0.05);
      begin
         --  Given analytic derivatives, when differenced, then they agree.
         for Id in 4 .. 6 loop
            for L of Vector'[0.4, 0.7, 1.2, 2.0] loop
               declare
                  Args        : Vector :=
                    (case Id is
                       when 4      => [L, 1.5, 0.004, -2.0, 0.0001, -4.0],
                       when 5      => [L, 1.5, 0.01, 0.001],
                       when others =>
                         [L, 1.5, 0.01, 0.0001, -0.001, 0.00001, -0.000001]);
                  Y           : constant C.Triple := Evaluate (Id, Args).Value;
                  Plus, Minus : Real;
               begin
                  Args (1) := L + L * H;
                  Plus := Evaluate (Id - 3, Args).Value (1);
                  Args (1) := L - L * H;
                  Minus := Evaluate (Id - 3, Args).Value (1);
                  Assert
                    (abs ((Plus - Minus) / (2.0 * L * H) - Y (2))
                     <= Tol * abs Y (2),
                     "first difference");
                  Assert
                    (abs ((Plus - 2.0 * Y (1) + Minus)
                          / ((L * H) * (L * H))
                          - Y (3))
                     <= Tol * 10.0 * abs Y (3),
                     "second difference");
               end;
            end loop;
         end loop;
      end Differences;
      procedure Silica_Signs (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         function D2 (L : Real) return Real;
         function D2 (L : Real) return Real is
            S                         : Real := 1.0;
            S1, S2, Q, W, B, R, N, N1 : Real := 0.0;
         begin
            for I in 1 .. 3 loop
               B := Real (Lib.M0_Coefficients (2 * I));
               R := Real (Lib.M0_Coefficients (2 * I + 1));
               Q := (L / (L - R)) * (L / (L + R));
               W := (R / (L - R)) * (R / (L + R));
               S := S + B * Q;
               S1 := S1 - 2.0 * (B * W) * Q / L;
               S2 := S2 + 2.0 * (B * W) * (3.0 * Q + W) * Q / (L * L);
            end loop;
            N := Math.Sqrt (S);
            N1 := S1 / (2.0 * N);
            return (S2 - 2.0 * N1 * N1) / (2.0 * N);
         end D2;
      begin
         --  Given silica derivatives, when converted, then D changes sign.
         Assert
           (D.Dispersion_Parameter (1.55, D2 (1.55)).Value > 0.0,
            "silica anomalous");
         Assert
           (D.Dispersion_Parameter (0.8, D2 (0.8)).Value < 0.0,
            "silica normal");
      end Silica_Signs;
   end Cases;
   package Single is new Cases (Float, "_f32");
   package Double is new Cases (Long_Float, "");
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Single.Fixtures'Access, "fixtures f32");
      Register_Routine (T, Double.Fixtures'Access, "fixtures f64");
      Register_Routine (T, Single.Properties'Access, "properties f32");
      Register_Routine (T, Double.Properties'Access, "properties f64");
      Register_Routine (T, Single.Rules'Access, "rules f32");
      Register_Routine (T, Double.Rules'Access, "rules f64");
      Register_Routine (T, Single.Differences'Access, "differences f32");
      Register_Routine (T, Double.Differences'Access, "differences f64");
      Register_Routine (T, Single.Silica_Signs'Access, "silica signs f32");
      Register_Routine (T, Double.Silica_Signs'Access, "silica signs f64");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada Cauchy and derived"));
end Cauchy_Derived_Tests;
