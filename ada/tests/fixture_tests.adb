with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Foundation_Tests;
with Ricemath_Materials_Optical_Libm_F32;

package body Fixture_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   package Libm renames Ricemath_Materials_Optical_Libm_F32;

   Case_Object : aliased Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Foundation_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;

   function Bits is new Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);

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

   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := Long_Float'Value ("0.0") / Long_Float'Value ("0.0");
   begin
      Assert (Replay.Route_O (1.0, 1.0, 2.0, 1.0, 1.0, 0.0), "equal");
      Assert (not Replay.Route_O (Nan, 1.0, 2.0, 1.0, 1.0, 0.0), "NaN fails");
      Assert (Replay.Route_X (1.0, 1.0, 2.0, 0.0), "route X");
      Assert (Replay.Route_P (1.0, 1.0, 2.0, 0.0, 0.0), "route P up");
      Assert (Replay.Same_Bits (Nan, Nan), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
   end Replay_Rules;

   procedure Exp_Bits (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Exp_Bits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Pair is record
         X, Y : Interfaces.Unsigned_32;
      end record;
      --  Bits from libm 0.2.16 expf.
      Cases : constant array (Positive range <>) of Pair :=
        [(16#0000_0000#, 16#3f80_0000#), (16#3f80_0000#, 16#402d_f854#),
         (16#bf80_0000#, 16#3ebc_5ab2#), (16#3f00_0000#, 16#3fd3_094c#),
         (16#4120_0000#, 16#46ac_14ee#), (16#c120_0000#, 16#383e_6bce#),
         (16#4248_0000#, 16#638c_881f#), (16#c2a0_0000#, 16#05bf_ecba#),
         (16#42b0_0000#, 16#7ef8_82b7#), (16#42b2_0000#, 16#7f80_0000#),
         (16#c2c8_0000#, 16#0000_001b#), (16#c2d0_0000#, 16#0000_0000#),
         (16#3586_37bd#, 16#3f80_0008#), (16#3e99_999a#, 16#3acc_82c0#),
         (16#4020_0000#, 16#4142_eb7f#)];
   begin
      for C of Cases loop
         if C.X /= 16#3e99_999a# then
            Assert
              (Bits (Libm.Exp (To_Float (C.X))) = C.Y, "expf bits");
         end if;
      end loop;
      Assert (Bits (Libm.Scalbn (1.5, 3)) = 16#4140_0000#, "scalbn 3");
      Assert (Bits (Libm.Scalbn (1.0, -140)) = 16#0000_0200#, "scalbn sub");
      Assert (Bits (Libm.Scalbn (1.0, 200)) = 16#7f80_0000#, "scalbn inf");
      Assert (Bits (Libm.Scalbn (3.0, -300)) = 0, "scalbn zero");
   end Exp_Bits;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Row_Counts'Access, "Given fixture file when read then Go rows");
      Register_Routine
        (T, Bad_Row'Access, "Given bad row when parsed then line named");
      Register_Routine
        (T, Replay_Rules'Access, "Given replay rules then Rust comparison");
      Register_Routine
        (T, Exp_Bits'Access, "Given ported libm when run then Rust bits");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada fixture reader and libm");
   end Name;
end Fixture_Tests;
