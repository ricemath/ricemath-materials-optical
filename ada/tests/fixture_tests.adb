with Ada.Exceptions;
with Ada.Containers;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Foundation_Tests;
with Ricemath_Materials_Optical_Math;

package body Fixture_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;

   Case_Object : aliased Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Foundation_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;

   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Dir : constant String := "tests/fixtures/";
   begin
      Assert
        (Read (Dir & "exact.tsv").Rows.Length = 72, "exact.tsv has 72 rows");
      Assert
        (Read (Dir & "values.tsv").Rows.Length = 633,
         "values.tsv has 633 rows");
      Assert
        (Read (Dir & "values_f32.tsv").Rows.Length = 633,
         "values_f32.tsv has 633 rows");
      Assert
        (Column (Read (Dir & "values.tsv"), "function") = 1,
         "first column is function");
   end Row_Counts;

   procedure Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Lines  : Field_Vectors.Vector;
      Failed : Boolean := False;
   begin
      Lines.Append ("# comment");
      Lines.Append ("a" & ASCII.HT & "b");
      Lines.Append ("1" & ASCII.HT & "");
      Lines.Append ("1");
      begin
         declare
            Ignored : constant Table := Parse (Lines);
         begin
            Assert (Ignored.Rows.Is_Empty, "not reached");
         end;
      exception
         when E : Fixture_Error =>
            Failed := True;
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = "fixture line 4: invalid field count",
               "message names the line");
      end;
      Assert (Failed, "bad row raises");
      Assert (To_Long_Float ("-inf") < -Long_Float'Last, "-inf");
      Assert (To_Long_Float ("NaN") /= To_Long_Float ("NaN"), "NaN");
      Assert (Split ("" & ASCII.HT).Length = 2, "empty fields");
   end Bad_Row;

   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Failed : Boolean := False;
      Lines  : Field_Vectors.Vector;
   begin
      Assert (Is_Absent ("-") and then not Is_Absent (""), "absence marker");
      Assert (To_Long_Float ("1.25") = 1.25, "decimal field");
      Assert (To_Long_Float ("+Infinity") > Long_Float'Last, "infinity");
      begin
         declare
            Value : constant Long_Float := To_Long_Float ("bad");
         begin
            Assert (Value = 0.0, "invalid number accepted");
         end;
      exception
         when Fixture_Error =>
            Failed := True;
      end;
      Assert (Failed, "invalid number rejected");
      Failed := False;
      Lines.Append ("# comment only");
      begin
         declare
            Value : constant Table := Parse (Lines);
         begin
            Assert (Value.Rows.Is_Empty, "missing header accepted");
         end;
      exception
         when E : Fixture_Error =>
            Failed := True;
            Assert
              (Ada.Exceptions.Exception_Message (E) = "fixture has no header",
               "missing header message");
      end;
      Assert (Failed, "missing header rejected");
   end Reader_Fields;

   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := Fixture_Reader.To_Long_Float ("NaN");
   begin
      Assert (Replay.Route_O (1.0, 1.0, 2.0, 1.0, 1.0, 0.0), "equal");
      Assert (not Replay.Route_O (Nan, 1.0, 2.0, 1.0, 1.0, 0.0), "NaN fails");
      Assert (Replay.Route_X (1.0, 1.0, 2.0, 0.0), "route X");
      Assert (Replay.Route_P (1.0, 1.0, 2.0, 0.0, 0.0), "route P up");
      Assert
        (not Replay.Route_O (4.0, 1.0, 2.0, 1.0, 1.0, 0.0),
         "outside oracle bound");
      Assert (not Replay.Route_X (4.0, 1.0, 2.0, 0.0), "outside X bound");
      Assert
        (not Replay.Route_P (1.0, 2.0, 1.0, 0.0, 0.0),
         "wrong monotonic order");
      Assert (Replay.Route_P (-1.0, 2.0, 1.0, 0.0, 0.0), "down order");
      Assert
        (Replay.Route_O (2.0, 1.0, 1.0, 1.0, 1.0, 0.0), "inclusive bound");
      Assert (Replay.Same_Bits (Nan, Nan), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
   end Replay_Rules;

   generic
      type Real is digits <>;
   procedure Check_Math;

   procedure Check_Math is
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

   procedure Math_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Math_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Check_Math (Float);
      procedure Double is new Check_Math (Long_Float);
   begin
      Single;
      Double;
   end Math_Helpers;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Row_Counts'Access, "Given fixture file when read then Go rows");
      Register_Routine
        (T, Bad_Row'Access, "Given bad row when parsed then line named");
      Register_Routine
        (T,
         Reader_Fields'Access,
         "Given fields when decoded then values or errors");
      Register_Routine
        (T, Replay_Rules'Access, "Given replay rules then Rust comparison");
      Register_Routine
        (T,
         Math_Helpers'Access,
         "Given math helpers when run then within tolerance");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada fixture reader and math");
   end Name;
end Fixture_Tests;
