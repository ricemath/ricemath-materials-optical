with Ada.Characters.Handling;
with Ada.Containers;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Brendel_Bormann_Tests;
with Fixture_Reader;
with Fixture_Tests;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Optical;

package body Optical_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
   type Model is
     (Nk_From_Permittivity,
      Permittivity_From_Nk,
      Absorption_Coefficient,
      Photon_Energy_Ev,
      Wavelength_Um,
      Extinction_Coefficient,
      Wavenumber_Per_Cm,
      Wavelength_From_Wavenumber_Um,
      Frequency_Thz,
      Wavelength_From_Frequency_Um);
   generic
      type Real is digits <>;
   package Cases is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package O is new Lib.Optical;
      use type Lib.Error_Kind;
      Current : Model := Nk_From_Permittivity;
      function Compute (Args : String) return Replay.Outcome;
      function Compute (Args : String) return Replay.Outcome is
         A : constant Field_Vectors.Vector := Split (Args, ',');
         X : constant Real := Real (To_Long_Float (A (1)));
         Y : constant Real :=
           (if A.Length > 1 then Real (To_Long_Float (A (2))) else 0.0);
         function Pack (R : Lib.Complex_Result) return Replay.Outcome
         is (if R.Is_Ok
             then
               (2,
                [Long_Float (R.Value.Re), Long_Float (R.Value.Im)],
                Ada.Strings.Unbounded.Null_Unbounded_String)
             else
               (2,
                [0.0, 0.0],
                Ada.Strings.Unbounded.To_Unbounded_String
                  (if R.Kind = Lib.Invalid_Input
                   then "InvalidInput:" & R.Failure.Name
                   else "NoValue")));
         function Pack (R : Lib.Real_Result) return Replay.Outcome
         is (if R.Is_Ok
             then
               (1,
                [Long_Float (R.Value)],
                Ada.Strings.Unbounded.Null_Unbounded_String)
             else
               (1,
                [0.0],
                Ada.Strings.Unbounded.To_Unbounded_String
                  (if R.Kind = Lib.Invalid_Input
                   then "InvalidInput:" & R.Failure.Name
                   else "NoValue")));
      begin
         case Current is
            when Nk_From_Permittivity          =>
               return Pack (O.Nk_From_Permittivity ((X, Y)));

            when Permittivity_From_Nk          =>
               return Pack (O.Permittivity_From_Nk (X, Y));

            when Absorption_Coefficient        =>
               return Pack (O.Absorption_Coefficient (X, Y));

            when Photon_Energy_Ev              =>
               return Pack (O.Photon_Energy_Ev (X));

            when Wavelength_Um                 =>
               return Pack (O.Wavelength_Um (X));

            when Extinction_Coefficient        =>
               return Pack (O.Extinction_Coefficient (X, Y));

            when Wavenumber_Per_Cm             =>
               return Pack (O.Wavenumber_Per_Cm (X));

            when Wavelength_From_Wavenumber_Um =>
               return Pack (O.Wavelength_From_Wavenumber_Um (X));

            when Frequency_Thz                 =>
               return Pack (O.Frequency_Thz (X));

            when Wavelength_From_Frequency_Um  =>
               return Pack (O.Wavelength_From_Frequency_Um (X));
         end case;
      end Compute;
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         procedure Replay_Rows is new
           Fixture_Tests.Replay_Model (Real, Compute);
         Counts : array (Model) of Replay.Values (1 .. 3) :=
           [[16.0, 5.0, 11.0],
            [13.0, 7.0, 6.0],
            [15.0, 7.0, 8.0],
            [11.0, 4.0, 7.0],
            [11.0, 4.0, 7.0],
            [14.0, 8.0, 6.0],
            others => [10.0, 5.0, 5.0]];
      begin
         if Real'Digits = 6 then
            Counts (Nk_From_Permittivity) := [16.0, 7.0, 9.0];
            Counts (Absorption_Coefficient) := [15.0, 8.0, 7.0];
            Counts (Photon_Energy_Ev) := [11.0, 5.0, 6.0];
            Counts (Wavelength_Um) := [11.0, 5.0, 6.0];
         end if;
         --  Given generated rows, when replayed, then O/X bounds and errors hold.
         for M in Model loop
            Current := M;
            Replay_Rows
              ((if M <= Wavelength_Um
                then "tests/fixtures/values"
                else "tests/data/optical_units")
               & (if Real'Digits = 6 then "_f32" else "")
               & ".tsv",
               Ada.Characters.Handling.To_Lower (Model'Image (M)),
               Counts (M));
         end loop;
      end Run;
   end Cases;
   package Single is new Cases (Float);
   package Double is new Cases (Long_Float);
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Single.Run'Access, "optical f32");
      Register_Routine (T, Double.Run'Access, "optical f64");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada optical"));
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Brendel_Bormann_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;
end Optical_Tests;
