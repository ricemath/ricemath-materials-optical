with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Replay;

package Fixture_Tests
  with SPARK_Mode => Off --  Test values include IEEE nonfinite arithmetic.
is
   generic
      type Real is digits <>;
      with function Evaluate (Args : String) return Replay.Outcome;
   procedure Replay_Model (File, Name : String; Counts : Replay.Values);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
end Fixture_Tests;
