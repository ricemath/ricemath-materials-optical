with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Derived;
with Ada.Exceptions;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Containers;
with AUnit.Assertions;
with Fixture_Reader;
with Foundation_Tests;
with Ricemath_Materials_Optical_Math;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   use type Replay.Values;
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Foundation_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;

   function Number (Text : String; I : Positive := 1) return Long_Float;
   function Number (Text : String; I : Positive := 1) return Long_Float
   is (To_Long_Float (Split (Text, ',') (I)));
   procedure Replay_Model (File, Name : String; Counts : Replay.Values) is
      Seen : Replay.Values (1 .. 3) := [others => 0.0];
   begin
      for Row of Read (File).Rows loop
         if Row (1) = Name then
            Seen (1) := Seen (1) + 1.0;
            declare
               R     : constant Replay.Outcome := Evaluate (Row (2));
               Error : constant String :=
                 Ada.Strings.Unbounded.To_String (R.Error);
               Msg   : constant String := Name & ": " & Row (2);
            begin
               if Row (3) /= "-" then
                  Seen (2) := Seen (2) + 1.0;
                  Assert (Error = Row (3), Msg & " error");
               else
                  Assert (Error = "", Msg & " unexpected error");
                  if Row (7) /= "-" then
                     Seen (3) := Seen (3) + 1.0;
                  end if;
                  if R.Length = 3 and then Row (8) = "down" then
                     Assert (R.Y (2) < 0.0, Msg & " route P");
                  end if;
                  for I in R.Y'Range loop
                     declare
                        O : constant Long_Float := Number (Row (4), I);
                        B : constant Long_Float :=
                          Replay.Bound
                            (Number (Row (6)),
                             Long_Float (Real'Model_Epsilon),
                             Number (Row (5), I),
                             Long_Float
                               (Real'Scaling (1.0, Real'Machine_Emin - 1)));
                     begin
                        Assert (abs (R.Y (I) - O) <= B, Msg & " route O");
                        if Row (7) /= "-" then
                           Assert
                             (Replay.Route_X
                                (R.Y (I), Number (Row (7), I), O, B),
                              Msg & " route X");
                        end if;
                     end;
                  end loop;
               end if;
            end;
         end if;
      end loop;
      Assert (Seen = Counts, Name & " row counts");
   end Replay_Model;

   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Dir : constant String := "tests/fixtures/";
   begin
      Assert (Read (Dir & "exact.tsv").Rows.Length = 72, "exact rows");
      Assert (Read (Dir & "values.tsv").Rows.Length = 633, "values.tsv rows");
      Assert (Read (Dir & "values_f32.tsv").Rows.Length = 633, "f32 rows");
      Assert
        (Column (Read (Dir & "values.tsv"), "function") = 1, "column name");
   end Row_Counts;

   procedure Reject (Lines : Field_Vectors.Vector; Message : String);
   procedure Reject (Lines : Field_Vectors.Vector; Message : String) is
      Ignored : Table;
   begin
      Ignored := Parse (Lines);
      Assert (False, "invalid table accepted");
   exception
      when E : Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E) = Message, "reader error");
   end Reject;

   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Failed : Boolean := False;
      Value  : Long_Float;
      Lines  : Field_Vectors.Vector;
   begin
      Assert (Is_Absent ("-") and then not Is_Absent (""), "absence marker");
      Assert (To_Long_Float ("1.25") = 1.25, "decimal field");
      Assert (To_Long_Float ("+Infinity") > Long_Float'Last, "infinity");
      begin
         Value := To_Long_Float ("bad");
         Assert (Value = 0.0, "invalid number accepted");
      exception
         when Fixture_Error =>
            Failed := True;
      end;
      Assert (Failed, "invalid number rejected");
      Lines.Append ("# comment");
      Lines.Append ("a" & ASCII.HT & "b");
      Lines.Append ("1" & ASCII.HT & "");
      Lines.Append ("1");
      Reject (Lines, "fixture line 4: invalid field count");
      Assert (To_Long_Float ("-inf") < -Long_Float'Last, "-inf");
      Assert (To_Long_Float ("NaN") /= To_Long_Float ("NaN"), "NaN");
      Assert (Split ("" & ASCII.HT).Length = 2, "empty fields");
      Assert (Split ("a,b,", ',') (2) = "b", "comma fields");
      Assert (Split ("a,b,", ',') (3) = "", "empty comma field");
      Lines.Clear;
      Lines.Append ("# comment only");
      Reject (Lines, "fixture has no header");
   end Reader_Fields;

   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := To_Long_Float ("NaN");
   begin
      Assert (Replay.Route_O (1.0, 1.0, 2.0, 1.0, 1.0, 0.0), "equal");
      Assert (not Replay.Route_O (Nan, 1.0, 2.0, 1.0, 1.0, 0.0), "NaN fails");
      Assert (Replay.Route_X (1.0, 1.0, 2.0, 0.0), "route X");
      Assert (Replay.Route_P (1.0, 1.0, 2.0, 0.0, 0.0), "route P up");
      Assert (not Replay.Route_O (4.0, 1.0, 2.0, 1.0, 1.0, 0.0), "outside O");
      Assert (not Replay.Route_X (4.0, 1.0, 2.0, 0.0), "outside X bound");
      Assert (not Replay.Route_P (1.0, 2.0, 1.0, 0.0, 0.0), "wrong order");
      Assert (Replay.Route_P (-1.0, 2.0, 1.0, 0.0, 0.0), "down order");
      Assert
        (Replay.Route_O (2.0, 1.0, 1.0, 1.0, 1.0, 0.0), "inclusive bound");
      Assert (Replay.Same_Bits (Nan, Nan), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
   end Replay_Rules;

   generic
      type Real is digits <>;
   procedure Check_Math (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Math (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Math is new Ricemath_Materials_Optical_Math (Real);
      procedure Close (Got, Want : Real);
      procedure Close (Got, Want : Real) is
      begin
         Assert
           (Replay.Route_O
              (Long_Float (Got),
               Long_Float (Want),
               16.0,
               Long_Float (Real'Model_Epsilon),
               Long_Float (abs Want),
               Long_Float (Real'Model_Small)),
            "math helper tolerance");
      end Close;
      Half_Pi_64 : constant Long_Float := 1.5707963267948966;
      X          : constant Real := 1.0 + 2.0**(-Real'Machine_Mantissa / 2);
   begin
      Close (Math.Sqrt (4.0), 2.0);
      Close (Math.Sqrt (2.25), 1.5);
      Close (Math.Powf (2.0, 10.0), 1024.0);
      Close (Math.Powf (4.0, 0.5), 2.0);
      Close (Math.Exp (0.0), 1.0);
      Close (Math.Ln (1.0), 0.0);
      Close (Math.Hypot (3.0, 4.0), 5.0);
      Close
        (Math.Hypot (Real'Last / 2.0, Real'Last / 2.0),
         (Real'Last / 2.0) * Math.Sqrt (2.0));
      Close (Math.Sin (0.0), 0.0);
      Close (Math.Cos (0.0), 1.0);
      Close (Math.Atan2 (0.0, 1.0), 0.0);
      Close (Math.Atan2 (1.0, 0.0), Real (Half_Pi_64));
      Close (Math.Fma (X, X, -1.0), 2.0 * (X - 1.0) + (X - 1.0) * (X - 1.0));
      Close (Math.Abs_Value (-2.5), 2.5);
      Close (Math.From_F64 (0.5), 0.5);
      Assert (Math.To_F64 (0.5) = 0.5, "conversion");
      Assert (Math.Is_Finite (Real'Last), "finite maximum");
   end Check_Math;

   procedure Single is new Check_Math (Float);
   procedure Double is new Check_Math (Long_Float);
   type Model is
     (Cauchy,
      Conrady,
      Herzberger,
      Cauchy_Derivatives,
      Conrady_Derivatives,
      Herzberger_Derivatives,
      Group_Index,
      Group_Velocity_Dispersion,
      Dispersion_Parameter,
      Abbe_Number);
   subtype Function_Id is Positive range 1 .. 10;
   function Function_Name (Id : Function_Id) return String
   is (Ada.Characters.Handling.To_Lower (Model'Image (Model'Val (Id - 1))));
   generic
      type Real is digits <>;
      Suffix : String;
   package Cases is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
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
      function Pack (R : Lib.Real_Result) return C.Triple_Result;
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result;
      procedure Fixtures;
      procedure Properties;
      procedure Rules;
      procedure Result_Errors;
      procedure Differences;
      procedure Silica_Signs;
      function Pack (R : Lib.Real_Result) return C.Triple_Result
      is (if R.Is_Ok
          then (True, Lib.No_Value, 0, 0, [R.Value, 0.0, 0.0])
          else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result is
         Terms : C.Term_Array (1 .. (A'Length - 2) / 2);
      begin
         if Id = 1 or else Id = 4 then
            for I in Terms'Range loop
               Terms (I) := [A (2 * I + 1), A (2 * I + 2)];
            end loop;
         end if;
         return
           (case Id is
              when 1      => Pack (C.Cauchy (A (1), A (2), Terms)),
              when 2      => Pack (C.Conrady (A (1), A (2), A (3), A (4))),
              when 3      => Pack (C.Herzberger (A (1), C.Six (A (2 .. 7)))),
              when 4      => C.Cauchy_Derivatives (A (1), A (2), Terms),
              when 5      =>
                C.Conrady_Derivatives (A (1), A (2), A (3), A (4)),
              when 6      =>
                C.Herzberger_Derivatives (A (1), C.Six (A (2 .. 7))),
              when 7      => Pack (D.Group_Index (A (1), A (2), A (3))),
              when 8      => Pack (D.Group_Velocity_Dispersion (A (1), A (2))),
              when 9      => Pack (D.Dispersion_Parameter (A (1), A (2))),
              when others => Pack (D.Abbe_Number (A (1), A (2), A (3))));
      end Evaluate;
      procedure Fixtures is
         Counts : array (Function_Id) of Replay.Values (1 .. 3) :=
           [[20.0, 10.0, 10.0],
            [20.0, 10.0, 10.0],
            [21.0, 11.0, 10.0],
            [31.0, 16.0, 15.0],
            [23.0, 11.0, 12.0],
            [30.0, 17.0, 13.0],
            [15.0, 10.0, 5.0],
            [11.0, 6.0, 5.0],
            [11.0, 6.0, 5.0],
            [18.0, 13.0, 5.0]];
      begin
         if Real'Digits = 6 then
            Counts (4) := [31.0, 17.0, 14.0];
            Counts (10) := [18.0, 14.0, 4.0];
         end if;
         for Id in Function_Id loop
            declare
               function Compute (Args : String) return Replay.Outcome;
               function Compute (Args : String) return Replay.Outcome is
                  A      : Vector (1 .. Natural (Split (Args, ',').Length));
                  Result : Replay.Outcome (if Id in 4 .. 6 then 3 else 1);
               begin
                  for I in A'Range loop
                     A (I) := Real (Number (Args, I));
                  end loop;
                  declare
                     R : constant C.Triple_Result := Evaluate (Id, A);
                  begin
                     if R.Is_Ok then
                        for I in Result.Y'Range loop
                           Result.Y (I) := Long_Float (R.Value (I));
                        end loop;
                        if Id in 4 .. 6 then
                           Assert
                             (Replay.Same_Bits
                                (Result.Y (1),
                                 Long_Float (Evaluate (Id - 3, A).Value (1))),
                              "derivative base bits");
                        end if;
                     else
                        Result.Error :=
                          Ada.Strings.Unbounded.To_Unbounded_String
                            (if R.Kind = Lib.Invalid_Input
                             then "InvalidInput:" & R.Failure.Name
                             else "NoValue");
                     end if;
                  end;
                  return Result;
               end Compute;
               procedure Run is new Replay_Model (Real, Compute);
            begin
               Run
                 ((if Id in 4 .. 6
                   then "tests/data/cauchy_derivatives"
                   else "tests/fixtures/values")
                  & Suffix
                  & ".tsv",
                  Function_Name (Id),
                  Counts (Id));
            end;
         end loop;
      end Fixtures;
      procedure Properties is
         Previous : C.Triple := [others => Real'Last];
      begin
         --  Given constants, when models run, then the index is exact.
         for L of Vector'[0.001, 0.5, 1.0, 7.0] loop
            Assert (C.Cauchy (L, 1.5, [[0.25, 0.0]]).Value = 1.75, "power 0");
            Assert (C.Conrady (L, 1.5, 0.0, 0.0).Value = 1.5, "constant");
            Assert
              (C.Herzberger (L, [1.5, others => 0.0]).Value = 1.5, "constant");
         end loop;
         --  Given a huge wavelength, an infinite divisor leaves n finite.
         Assert
           (C.Conrady (Real'Last, 1.5, 0.01, 0.001).Value = 1.5,
            "overflowing power with finite index");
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
      procedure Rules is
         procedure Order (Id : Positive; Args : Vector; Names : String);
         procedure Order (Id : Positive; Args : Vector; Names : String) is
            A : Vector := Args;
         begin
            for I in A'Range loop
               A (I .. A'Last) := [others => Nan];
               declare
                  R : constant C.Triple_Result := Evaluate (Id, A);
               begin
                  Assert
                    (not R.Is_Ok
                     and then R.Kind = Lib.Invalid_Input
                     and then R.Failure.Name = Split (Names, ',') (I),
                     "signature order " & Function_Name (Id));
               end;
               A := Args;
            end loop;
         end Order;
      begin
         Order (1, [1.0, 1.5, 0.0, 0.0], "lambda,a,terms,terms");
         Order (2, [1.0, 1.5, 0.0, 0.0], "lambda,a,b,c");
         Order (3, [1.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0], "lambda,c,c,c,c,c,c");
         Order (4, [1.0, 1.5, 0.0, 0.0], "lambda,a,terms,terms");
         Order (5, [1.0, 1.5, 0.0, 0.0], "lambda,a,b,c");
         Order (6, [1.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0], "lambda,c,c,c,c,c,c");
         Order (7, [1.0, 1.5, 0.0], "lambda,n,dn_dlambda");
         Order (8, [1.0, 0.0], "lambda,d2n_dlambda2");
         Order (9, [1.0, 0.0], "lambda,d2n_dlambda2");
         Order (10, [1.5, 1.6, 1.4], "n_d,n_f,n_c");
      end Rules;
      procedure Result_Errors is
         procedure No_Result (R : Lib.Real_Result; Reason : String);
         procedure No_Result (R : Lib.Real_Result; Reason : String) is
         begin
            Assert
              (not R.Is_Ok
               and then R.Kind = Lib.No_Value
               and then R.Failure.Reason = Reason,
               "result error: " & Reason);
         end No_Result;
         Not_Positive : constant String :=
           "n is not greater than 0: no refractive index";
         Not_Finite   : constant String :=
           "the result is not a finite value of the type";
      begin
         --  Given valid inputs, when no index exists, then return No_Value.
         No_Result (C.Cauchy (1.0, 0.0, []), Not_Positive);
         No_Result (C.Cauchy (1.0, -1.0, []), Not_Positive);
         No_Result (C.Conrady (1.0, -1.5, 0.0, 0.0), Not_Positive);
         No_Result (C.Herzberger (1.0, [others => 0.0]), Not_Positive);
         No_Result (C.Cauchy (0.001, 1.5, [[1.0, -400.0]]), Not_Finite);
         No_Result (D.Group_Velocity_Dispersion (Real'Last, 1.0), Not_Finite);
         No_Result (D.Dispersion_Parameter (Real'Last, 1.0), Not_Finite);
         No_Result
           (D.Abbe_Number (1.5, 1.6, 1.6),
            "n_f equals n_c: the Abbe number has no value");
         --  Given a finite negative group index, when computed, then keep it.
         Assert
           (D.Group_Index (1.0, 1.0, 2.0).Value = -1.0,
            "negative group index is valid");
      end Result_Errors;
      procedure Differences is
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
      procedure Silica_Signs is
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
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Fixtures;
         Properties;
         Rules;
         Result_Errors;
         Differences;
         Silica_Signs;
      end Run;
   end Cases;
   package Cauchy_Single is new Cases (Float, "_f32");
   package Cauchy_Double is new Cases (Long_Float, "");
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Cauchy_Single.Run'Access, "Cauchy and derived f32");
      Register_Routine (T, Cauchy_Double.Run'Access, "Cauchy and derived f64");
      Register_Routine (T, Row_Counts'Access, "Fixture counts match Go");
      Register_Routine (T, Reader_Fields'Access, "Fields and errors");
      Register_Routine (T, Replay_Rules'Access, "Rust replay rules");
      Register_Routine (T, Single'Access, "Float helper tolerance");
      Register_Routine (T, Double'Access, "Long_Float helper tolerance");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada fixture reader and math"));
end Fixture_Tests;
