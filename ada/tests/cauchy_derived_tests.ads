with AUnit.Test_Cases;
with AUnit.Test_Suites;

package Cauchy_Derived_Tests
  with SPARK_Mode => Off --  Tests use IEEE nonfinite values.
is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
end Cauchy_Derived_Tests;
