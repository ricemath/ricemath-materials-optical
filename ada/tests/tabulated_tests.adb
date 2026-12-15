with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Fixture_Tests;
with Optical_Tests;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Catalog;
with Ricemath_Materials_Optical.Forms;
with Ricemath_Materials_Optical.Tabulated;

package body Tabulated_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
   generic
      type Real is digits <>;
   package Cases is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package Lib64 is new Ricemath_Materials_Optical (Long_Float);
      package Forms64 is new Lib64.Forms;
      package F64 is new Lib.Results (Long_Float);
      package Tab is new Lib.Tabulated;
      use type Lib.Error_Kind;
      Zero : constant Long_Float := 0.0;
      --  Test evaluator for the formulas 1, 2 and 6 of the 13 records.
      function Eval
        (Formula : Natural; C : Lib.Coefficient_Vector; Lambda : Long_Float)
         return F64.Result;
      function Eval
        (Formula : Natural; C : Lib.Coefficient_Vector; Lambda : Long_Float)
         return F64.Result
      is
         Count : constant Natural := (C'Length - 1) / 2;
         Terms : Forms64.Term_Array (1 .. Count);
         S     : Long_Float := 1.0 + C (C'First);
         Pole  : constant String := "pole";
      begin
         for I in 1 .. Count loop
            Terms (I) := [C (C'First + 2 * I - 1), C (C'First + 2 * I)];
         end loop;
         if Formula = 6 then
            declare
               R : constant Lib64.Real_Result :=
                 Forms64.Gas (Lambda, C (C'First), Terms);
            begin
               return
                 (if R.Is_Ok
                  then (True, Lib.No_Value, 0, 0, R.Value)
                  else
                    (False,
                     R.Kind,
                     R.Name_Length,
                     R.Reason_Length,
                     R.Failure));
            end;
         end if;
         for T of Terms loop
            declare
               D : constant Long_Float :=
                 (if Formula = 1 then Lambda * Lambda - T (2) else 0.0);
            begin
               if abs D <= Zero then
                  return
                    (False,
                     Lib.No_Value,
                     0,
                     Pole'Length,
                     (Lib.No_Value, 0, Pole'Length, Pole));
               end if;
               S := S + T (1) * (Lambda * Lambda) / D;
            end;
         end loop;
         return
           (True,
            Lib.No_Value,
            0,
            0,
            Ada.Numerics.Long_Elementary_Functions.Sqrt
              (Long_Float'Max (S, 0.0)));
      end Eval;
      package Cat is new Lib.Catalog (F64, Eval);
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
      function Compute_Interpolate (Args : String) return Replay.Outcome;
      function Compute_Interpolate (Args : String) return Replay.Outcome is
         A    : constant Field_Vectors.Vector := Split (Args, ',');
         Rows : Tab.Table3 (1 .. (Natural (A.Length) - 1) / 3);
      begin
         for I in Rows'Range loop
            for J in 1 .. 3 loop
               Rows (I) (J) := Real (To_Long_Float (A (1 + 3 * (I - 1) + J)));
            end loop;
         end loop;
         return Pack (Tab.Interpolate_Nk (Real (To_Long_Float (A (1))), Rows));
      end Compute_Interpolate;
      function Compute_Index (Args : String) return Replay.Outcome;
      function Compute_Index (Args : String) return Replay.Outcome is
         A : constant Field_Vectors.Vector := Split (Args, ',');
         M : constant Lib.Material_Access :=
           Cat.Material_At (Natural'Value (A (1)));
      begin
         return
           Pack (Cat.Refractive_Index (M.all, Real (To_Long_Float (A (2)))));
      end Compute_Index;
      procedure Unit_Tests;
      procedure Unit_Tests is
         use type Lib.Material_Access;
         Table : constant Tab.Table3 := [[1.0, 1.5, 0.25], [2.0, 2.5, 0.75]];
         Loss  : constant Tab.Table2 := [[1.0, 0.0], [2.0, 1.0], [3.0, 0.0]];
         Z     : constant Lib.Complex_Result :=
           Tab.Interpolate_Nk (1.5, Table);
         Node  : constant Lib.Complex_Result :=
           Tab.Interpolate_Nk (2.0, Table);
         K     : constant Lib.Real_Result := Tab.Kk_Eps1 (0.5, 1.0, Loss);
      begin
         --  Given a two row table, when lambda is a midpoint, a node or the
         --  last wavelength, then the values are exact.
         Assert
           (Z.Is_Ok and then Z.Value.Re = 2.0 and then Z.Value.Im = 0.5,
            "midpoint");
         Assert (Node.Is_Ok and then Node.Value.Re = 2.5, "last row");
         Assert (Tab.Interpolate_Nk (1.0, Table).Value.Im = 0.25, "node");
         --  Given broken input, when interpolated, then the first rule names.
         Assert
           (Tab.Interpolate_Nk (3.0, Table).Failure.Name = "lambda",
            "outside");
         Assert
           (Tab.Interpolate_Nk (1.5, Table (1 .. 1)).Failure.Name = "table",
            "one row");
         Assert
           (Tab.Interpolate_Nk (-1.0, Table).Failure.Name = "lambda",
            "lambda first");
         --  Given a loss table, when the energy is off the table, then
         --  eps1 exceeds eps_inf; at a lossy endpoint there is no value.
         Assert (K.Is_Ok and then K.Value > 1.0, "kk eps1");
         Assert
           (Tab.Kk_Eps1 (1.0, 1.0, [[1.0, 1.0], [2.0, 0.0]]).Kind
            = Lib.No_Value,
            "endpoint");
         Assert
           (Tab.Kk_Eps1 (1.5, 2.5, [[1.0, 0.0], [2.0, 0.0]]).Value = 2.5,
            "zero loss");
         Assert
           (Tab.Kk_Eps1 (0.0, 1.0, Loss).Failure.Name = "energy", "energy");
         Assert
           (Tab.Kk_Eps1 (1.5, 1.0, Loss (1 .. 1)).Failure.Name = "table",
            "kk rows");
         --  Given the records, when looked up, then index and name agree.
         Assert (Cat.Material_At (0) /= null, "first record");
         Assert (Cat.Material_At (13) = null, "past the end");
         Assert
           (Cat.Find (Cat.Material_At (5).Name.all) = Cat.Material_At (5),
            "find");
         Assert (Cat.Find ("Fused_Silica") = null, "case counts");
         Assert
           (Cat.Refractive_Index (Cat.Material_At (0).all, Real'Last)
              .Failure
              .Name
            = "lambda_um",
            "range");
      end Unit_Tests;
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         procedure Replay_Nk is new
           Fixture_Tests.Replay_Model (Real, Compute_Interpolate);
         procedure Replay_Index is new
           Fixture_Tests.Replay_Model (Real, Compute_Index);
         File : constant String :=
           "tests/fixtures/values"
           & (if Real'Digits = 6 then "_f32" else "")
           & ".tsv";
      begin
         Unit_Tests;
         --  Given the fixture rows, when replayed, then bounds and errors
         --  hold in this precision.
         Replay_Nk
           (File,
            "interpolate_nk",
            (if Real'Digits = 6
             then [21.0, 11.0, 10.0]
             else [21.0, 10.0, 11.0]));
         Replay_Index
           (File,
            "refractive_index",
            (if Real'Digits = 6
             then [105.0, 33.0, 72.0]
             else [105.0, 27.0, 78.0]));
      end Run;
   end Cases;
   package Single is new Cases (Float);
   package Double is new Cases (Long_Float);
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Single.Run'Access, "tabulated f32");
      Register_Routine (T, Double.Run'Access, "tabulated f64");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada materials and tabulated"));
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Optical_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;
end Tabulated_Tests;
