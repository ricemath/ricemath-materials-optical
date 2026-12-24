with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Brendel_Bormann_Tests;
with Fixture_Reader;
with Fixture_Tests;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Oscillator;
with Ricemath_Materials_Optical.Sellmeier;

package body Model_Tests is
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
   generic
      type Real is digits <>;
      Values : String;
      Tauc   : String;
      Sell_Counts, Sell2_Counts, Deriv_Counts, DL_Counts,
      Tauc_Counts : Replay.Values;
   package Cases is
      procedure Replay_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Invalid_Input (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package S is new Lib.Sellmeier;
      package O is new Lib.Oscillator;
      use type Lib.Error_Kind;
      Nan : constant Real := Real (To_Long_Float ("NaN"));
      function Fail_Text (E : Lib.Error) return String
      is (if E.Kind = Lib.Invalid_Input
          then "InvalidInput:" & E.Name
          else "NoValue");
      function Terms (Args : String) return S.Term_Array;
      function Terms (Args : String) return S.Term_Array is
         A : constant Field_Vectors.Vector := Split (Args, ',');
      begin
         return
           [for I in 1 .. (Natural (A.Length) - 2) / 2 =>
              [Real (To_Long_Float (A (2 * I + 1))),
               Real (To_Long_Float (A (2 * I + 2)))]];
      end Terms;
      function Arg (Args : String; I : Positive) return Real
      is (Real (To_Long_Float (Split (Args, ',') (I))));
      function Out_Real (R : Lib.Real_Result) return Replay.Outcome;
      function Out_Complex (R : Lib.Complex_Result) return Replay.Outcome;
      function Derivatives (Args : String) return Replay.Outcome;
      function Drude_Lorentz (Args : String) return Replay.Outcome;
      function Out_Real (R : Lib.Real_Result) return Replay.Outcome is
         Result : Replay.Outcome (1);
      begin
         if R.Is_Ok then
            Result.Y := [Long_Float (R.Value)];
         else
            Result.Error :=
              Ada.Strings.Unbounded.To_Unbounded_String
                (Fail_Text (R.Failure));
         end if;
         return Result;
      end Out_Real;
      function Out_Complex (R : Lib.Complex_Result) return Replay.Outcome is
         Result : Replay.Outcome (2);
      begin
         if R.Is_Ok then
            Result.Y := [Long_Float (R.Value.Re), Long_Float (R.Value.Im)];
         else
            Result.Error :=
              Ada.Strings.Unbounded.To_Unbounded_String
                (Fail_Text (R.Failure));
         end if;
         return Result;
      end Out_Complex;
      function Sellmeier (Args : String) return Replay.Outcome
      is (Out_Real
            (S.Sellmeier (Arg (Args, 1), Arg (Args, 2), Terms (Args))));
      function Sellmeier2 (Args : String) return Replay.Outcome
      is (Out_Real
            (S.Sellmeier2 (Arg (Args, 1), Arg (Args, 2), Terms (Args))));
      function Derivatives (Args : String) return Replay.Outcome is
         R      : constant S.Triple_Result :=
           S.Sellmeier_Derivatives
             (Arg (Args, 1), Arg (Args, 2), Terms (Args));
         Result : Replay.Outcome (3);
      begin
         if R.Is_Ok then
            Result.Y :=
              [Long_Float (R.Value (1)),
               Long_Float (R.Value (2)),
               Long_Float (R.Value (3))];
         else
            Result.Error :=
              Ada.Strings.Unbounded.To_Unbounded_String
                (Fail_Text (R.Failure));
         end if;
         return Result;
      end Derivatives;
      function Drude_Lorentz (Args : String) return Replay.Outcome is
         A   : constant Field_Vectors.Vector := Split (Args, ',');
         N   : constant Natural := (Natural (A.Length) - 4) / 3;
         Osc : O.Oscillator_Array (1 .. N);
      begin
         for J in 1 .. N loop
            for K in 1 .. 3 loop
               Osc (J) (K) := Arg (Args, 4 + 3 * (J - 1) + K);
            end loop;
         end loop;
         return
           Out_Complex
             (O.Drude_Lorentz
                (Arg (Args, 1),
                 Arg (Args, 2),
                 Arg (Args, 3),
                 Arg (Args, 4),
                 Osc));
      end Drude_Lorentz;
      function Tauc_Lorentz (Args : String) return Replay.Outcome
      is (Out_Complex
            (O.Tauc_Lorentz
               (Arg (Args, 1),
                Arg (Args, 2),
                Arg (Args, 3),
                Arg (Args, 4),
                Arg (Args, 5),
                Arg (Args, 6))));
      procedure Replay_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         procedure Run_Sellmeier is new
           Fixture_Tests.Replay_Model (Real, Sellmeier);
         procedure Run_Sellmeier2 is new
           Fixture_Tests.Replay_Model (Real, Sellmeier2);
         procedure Run_Derivatives is new
           Fixture_Tests.Replay_Model (Real, Derivatives);
         procedure Run_Drude_Lorentz is new
           Fixture_Tests.Replay_Model (Real, Drude_Lorentz);
         procedure Run_Tauc_Lorentz is new
           Fixture_Tests.Replay_Model (Real, Tauc_Lorentz);
      begin
         Run_Sellmeier (Values, "sellmeier", Sell_Counts);
         Run_Sellmeier2 (Values, "sellmeier2", Sell2_Counts);
         Run_Derivatives (Values, "sellmeier_derivatives", Deriv_Counts);
         Run_Drude_Lorentz (Values, "drude_lorentz", DL_Counts);
         Run_Tauc_Lorentz (Tauc, "tauc_lorentz", Tauc_Counts);
      end Replay_Rows;
      function Named
        (Kind : Lib.Error_Kind; Name, Want : String) return Boolean
      is (Kind = Lib.Invalid_Input and then Name = Want);
      procedure Invalid_Input (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Good : constant S.Term_Array := [[1.0, 0.5]];
         R    : constant Lib.Real_Result := S.Sellmeier (Nan, Nan, Good);
         R2   : constant Lib.Real_Result := S.Sellmeier (1.0, Nan, Good);
         R3   : constant Lib.Real_Result :=
           S.Sellmeier (1.0, 0.0, [[1.0, -1.0]]);
         R4   : constant Lib.Real_Result :=
           S.Sellmeier2 (1.0, 0.0, [[Nan, 1.0]]);
         R5   : constant Lib.Real_Result := S.Sellmeier (0.5, 0.0, Good);
         D1   : constant S.Triple_Result :=
           S.Sellmeier_Derivatives (-1.0, 0.0, Good);
         D2   : constant S.Triple_Result :=
           S.Sellmeier_Derivatives (1.0, 0.0, [[1.0, 1.0]]);
         L1   : constant Lib.Complex_Result :=
           O.Drude_Lorentz (0.0, 1.0, 1.0, 1.0, [[1.0, 1.0, 1.0]]);
         L2   : constant Lib.Complex_Result :=
           O.Drude_Lorentz (1.0, 1.0, 1.0, 1.0, [[1.0, -1.0, 1.0]]);
         L3   : constant Lib.Complex_Result :=
           O.Drude_Lorentz (1.0, 1.0, 1.0, 0.0, [[1.0, 1.0, 0.0]]);
         T1   : constant Lib.Complex_Result :=
           O.Tauc_Lorentz (1.0, 2.0, 3.0, 4.0, 8.0, 0.5);
         T2   : constant Lib.Complex_Result :=
           O.Tauc_Lorentz (-1.0, 2.0, 3.0, 4.0, 0.5, 0.5);
      begin
         Assert
           (not R.Is_Ok and then Named (R.Kind, R.Failure.Name, "lambda"),
            "sellmeier lambda first");
         Assert
           (not R2.Is_Ok and then Named (R2.Kind, R2.Failure.Name, "a"),
            "sellmeier a");
         Assert
           (not R3.Is_Ok and then Named (R3.Kind, R3.Failure.Name, "terms"),
            "formula 1 negative c");
         Assert
           (not R4.Is_Ok and then Named (R4.Kind, R4.Failure.Name, "terms"),
            "formula 2 nonfinite b");
         Assert (not R5.Is_Ok and then R5.Kind = Lib.No_Value, "pole");
         Assert
           (not D1.Is_Ok and then Named (D1.Kind, D1.Failure.Name, "lambda"),
            "derivatives lambda");
         Assert (not D2.Is_Ok and then D2.Kind = Lib.No_Value, "d pole");
         Assert
           (not L1.Is_Ok and then Named (L1.Kind, L1.Failure.Name, "omega"),
            "drude_lorentz omega");
         Assert
           (not L2.Is_Ok
            and then Named (L2.Kind, L2.Failure.Name, "oscillators"),
            "drude_lorentz oscillators");
         Assert
           (not L3.Is_Ok and then L3.Kind = Lib.No_Value, "undamped pole");
         Assert
           (not T1.Is_Ok and then Named (T1.Kind, T1.Failure.Name, "c"),
            "tauc_lorentz c below 2 e0");
         Assert
           (not T2.Is_Ok and then Named (T2.Kind, T2.Failure.Name, "energy"),
            "tauc_lorentz energy");
      end Invalid_Input;
   end Cases;
   package Single is new
     Cases
       (Float,
        "tests/fixtures/values_f32.tsv",
        "tests/data/tauc_lorentz_f32.tsv",
        [43.0, 21.0, 22.0],
        [27.0, 14.0, 13.0],
        [43.0, 21.0, 22.0],
        [25.0, 15.0, 10.0],
        [30.0, 15.0, 15.0]);
   package Double is new
     Cases
       (Long_Float,
        "tests/fixtures/values.tsv",
        "tests/data/tauc_lorentz.tsv",
        [43.0, 17.0, 23.0],
        [27.0, 11.0, 14.0],
        [43.0, 17.0, 23.0],
        [25.0, 15.0, 10.0],
        [30.0, 14.0, 16.0]);
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Single.Replay_Rows'Access, "model replay f32");
      Register_Routine (T, Double.Replay_Rows'Access, "model replay f64");
      Register_Routine (T, Single.Invalid_Input'Access, "model invalid f32");
      Register_Routine (T, Double.Invalid_Input'Access, "model invalid f64");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada Sellmeier and oscillator models"));
end Model_Tests;
