with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;      use AUnit.Assertions;
with Brendel_Bormann_Tests;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Tests;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Forms;
with Ricemath_Materials_Optical.Loader;

package body Forms_Loader_Tests is
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        Brendel_Bormann_Tests.Suite;
   begin
      S.Add_Test (Case_Object'Access);
      return S;
   end Suite;
   function Unescape (S : String) return String;
   function Unescape (S : String) return String is
      R : Unbounded_String;
      I : Positive := S'First;
   begin
      while I <= S'Last loop
         if S (I) = '\' then
            I := I + 1;
            Append
              (R,
               (case S (I) is
                  when 'n'    => ASCII.LF,
                  when 'r'    => ASCII.CR,
                  when 't'    => ASCII.HT,
                  when others => S (I)));
         else
            Append (R, S (I));
         end if;
         I := I + 1;
      end loop;
      return To_String (R);
   end Unescape;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   generic
      type Real is digits <>;
      File : String;
   package Cases is
      procedure Forms (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Loader (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package F is new Lib.Forms;
      package L is new Lib.Loader;
      use type Lib.Error_Kind;
      function Error_Text (E : Lib.Error) return String
      is (if E.Kind = Lib.Invalid_Input
          then "InvalidInput:" & E.Name
          else "NoValue");
      type Vector is array (Positive range <>) of Real;
      function Pack (R : Lib.Real_Result) return F.Triple_Result
      is (if R.Is_Ok
          then (True, Lib.No_Value, 0, 0, [R.Value, 0.0, 0.0])
          else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
      function Evaluate (Id : Positive; A : Vector) return F.Triple_Result;
      function Evaluate (Id : Positive; A : Vector) return F.Triple_Result is
         Terms : constant F.Term_Array :=
           [for I in 1 .. (A'Length - 2) / 2 =>
              [A (2 * I + 1), A (2 * I + 2)]];
      begin
         return
           (case Id is
              when 1      => Pack (F.Gas (A (1), A (2), Terms)),
              when 2      => Pack (F.Retro (A (1), F.Four (A (2 .. 5)))),
              when 3      => Pack (F.Exotic (A (1), F.Six (A (2 .. 7)))),
              when 4      => F.Gas_Derivatives (A (1), A (2), Terms),
              when 5      => F.Retro_Derivatives (A (1), F.Four (A (2 .. 5))),
              when others => F.Exotic_Derivatives (A (1), F.Six (A (2 .. 7))));
      end Evaluate;
      procedure Properties;
      procedure Properties is
         Nan  : constant Real := Real (To_Long_Float ("NaN"));
         Huge : constant Real := Real'Last * 0.75;
      begin
         --  Given constant models, when evaluated, then defining identities hold.
         for Lam of Vector'[0.25, 0.5, 2.0, 8.0] loop
            for A of Vector'[-0.5, 0.0, 0.25, 2.0] loop
               Assert (F.Gas (Lam, A, []).Value = 1.0 + A, "constant gas");
            end loop;
            Assert
              (F.Retro (Lam, [others => 0.0]).Value = 1.0, "constant retro");
            for C of Vector'[0.25, 1.0, 2.0, 9.0] loop
               Assert
                 (abs (F.Exotic (Lam, [C, 0.0, 0.0, 0.0, 0.0, 1.0]).Value
                       **2
                       - C)
                  <= 4.0 * Real'Model_Epsilon * C,
                  "constant exotic");
            end loop;
         end loop;
         Assert
           (not F.Gas_Derivatives (1.0, 0.0, [[-Huge, 0.0]]).Is_Ok,
            "derivative overflow");
         Assert
           (not F.Exotic_Derivatives (1.0, [1.0, 0.0, 0.0, Huge, 1.0, 1.0])
                  .Is_Ok,
            "derivative overflow");
         Assert
           (F.Gas (Nan, Nan, [[Nan, 1.0]]).Failure.Name = "lambda",
            "lambda first");
         Assert (F.Gas (1.0, Nan, [[Nan, 1.0]]).Failure.Name = "a", "a first");
         Assert
           (F.Gas (1.0, 0.0, [[1.0, 1.0], [Nan, 0.0]]).Failure.Name = "terms",
            "check before pole");
         Assert (not F.Gas (1.0, 0.0, [[0.0, 1.0]]).Is_Ok, "zero pole");
         Assert (not F.Retro (1.0, [0.0, 0.0, 1.0, 0.0]).Is_Ok, "zero pole");
         Assert
           (not F.Exotic (1.0, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0]).Is_Ok,
            "second pole");
      end Properties;
      procedure Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         type Model is
           (Gas,
            Retro,
            Exotic,
            Gas_Derivatives,
            Retro_Derivatives,
            Exotic_Derivatives);
      begin
         Properties;
         for Id in 1 .. 6 loop
            declare
               function Compute (Args : String) return Replay.Outcome;
               function Compute (Args : String) return Replay.Outcome is
                  Words : constant Field_Vectors.Vector := Split (Args, ',');
                  A     : Vector (1 .. Natural (Words.Length));
                  R     : Replay.Outcome (if Id > 3 then 3 else 1);
               begin
                  for I in A'Range loop
                     A (I) := Real (To_Long_Float (Words (I)));
                  end loop;
                  declare
                     V : constant F.Triple_Result := Evaluate (Id, A);
                  begin
                     if V.Is_Ok then
                        for I in R.Y'Range loop
                           R.Y (I) := Long_Float (V.Value (I));
                        end loop;
                        if Id > 3 then
                           Assert
                             (V.Value (1) = Evaluate (Id - 3, A).Value (1),
                              "base bits");
                        end if;
                     else
                        R.Error :=
                          To_Unbounded_String (Error_Text (V.Failure));
                     end if;
                  end;
                  return R;
               end Compute;
               procedure Run is new Fixture_Tests.Replay_Model (Real, Compute);
               Counts : Replay.Values (1 .. 3) :=
                 (case Id is
                    when 1      => [20.0, 9.0, 11.0],
                    when 2 | 3  => [18.0, 8.0, 10.0],
                    when others => [8.0, 3.0, 5.0]);
            begin
               if Id = 3 and Real'Digits = 6 then
                  Counts := [18.0, 7.0, 11.0];
               end if;
               Run
                 ((if Id > 3
                   then
                     "tests/data/forms_derivatives"
                     & (if Real'Digits = 6 then "_f32.tsv" else ".tsv")
                   else File),
                  Ada.Characters.Handling.To_Lower
                    (Model'Image (Model'Val (Id - 1))),
                  Counts);
            end;
         end loop;
      end Forms;
      procedure Check_Hex (Got : Real; Hex : String);
      procedure Check_Hex (Got : Real; Hex : String) is
         Expected : constant Real :=
           Real (From_Bits (Interfaces.Unsigned_64'Value ("16#" & Hex & "#")));
      begin
         Assert
           (Replay.Same_Bits (Long_Float (Got), Long_Float (Expected)),
            "loader exact bits");
      end Check_Hex;
      procedure Formula_Row
        (Args, Expected : String; Parts : Field_Vectors.Vector);
      procedure Formula_Row
        (Args, Expected : String; Parts : Field_Vectors.Vector) is
      begin
         declare
            R : constant L.Formula_Result := L.Parse_Formula (Args);
         begin
            if Expected /= "-" then
               Assert
                 (not R.Is_Ok and then Error_Text (R.Failure) = Expected,
                  "formula error");
            else
               Assert (R.Is_Ok, "formula success");
               Assert
                 (R.Value.Formula = Natural'Value (Parts (1))
                  and then R.Value.Count = Natural'Value (Parts (2)),
                  "formula metadata");
               Assert
                 (Args (R.Value.References.First .. R.Value.References.Last)
                  = Parts (5),
                  "borrowed references");
               declare
                  Limits : constant Field_Vectors.Vector :=
                    Split (Parts (3), ',');
                  Coeffs : constant Field_Vectors.Vector :=
                    Split (Parts (4), ',');
               begin
                  for I in 1 .. 2 loop
                     Check_Hex (R.Value.Range_Um (I), Limits (I));
                  end loop;
                  for I in 1 .. 17 loop
                     Check_Hex (R.Value.Coefficients (I), Coeffs (I));
                  end loop;
               end;
            end if;
         end;
      end Formula_Row;
      procedure Table_Row
        (Args, Expected : String; Parts : Field_Vectors.Vector);
      procedure Table_Row
        (Args, Expected : String; Parts : Field_Vectors.Vector) is
      begin
         declare
            Comma    : constant Natural := Ada.Strings.Fixed.Index (Args, ",");
            Out_Rows :
              L.Table_Array
                (3 .. Natural'Value (Args (Args'First .. Comma - 1)) + 2) :=
                [others => [others => 9.0]];
            R        : constant L.Count_Result :=
              L.Parse_Tabulated (Args (Comma + 1 .. Args'Last), Out_Rows);
         begin
            if Expected /= "-" then
               Assert
                 (not R.Is_Ok and then Error_Text (R.Failure) = Expected,
                  "table error");
               Assert
                 ((for all V of Out_Rows => (for all X of V => X = 9.0)),
                  "failure preserves output");
            else
               Assert
                 (R.Is_Ok and then R.Value = Natural'Value (Parts (1)),
                  "table count");
               declare
                  V : constant Field_Vectors.Vector := Split (Parts (2), ',');
               begin
                  Assert
                    (L.Parse_Tabulated
                       (Args (Comma + 1 .. Args'Last),
                        Out_Rows (3 .. R.Value + 2))
                       .Value
                     = R.Value,
                     "exact capacity");
                  Assert
                    (L.Parse_Tabulated
                       (Args (Comma + 1 .. Args'Last),
                        Out_Rows (3 .. R.Value + 1))
                       .Failure
                       .Name
                     = "out",
                     "short capacity");
                  for I in 1 .. R.Value loop
                     for J in 1 .. 3 loop
                        Check_Hex (Out_Rows (I + 2) (J), V (3 * (I - 1) + J));
                     end loop;
                  end loop;
               end;
            end if;
         end;
      end Table_Row;
      procedure Loader (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Table : constant Fixture_Reader.Table :=
           Read ("tests/fixtures/exact.tsv");
         Seen  : Natural := 0;
      begin
         for Row of Table.Rows loop
            if Row (1) in "parse_formula" | "parse_tabulated" then
               Seen := Seen + 1;
               declare
                  Args  : constant String := Unescape (Row (2));
                  Parts : constant Field_Vectors.Vector :=
                    Split (Row (4), '|');
               begin
                  if Row (1) = "parse_formula" then
                     Formula_Row (Args, Row (3), Parts);
                  else
                     Table_Row (Args, Row (3), Parts);
                  end if;
               end;
            end if;
         end loop;
         Assert (Seen = 40, "all exact loader rows");
      end Loader;
   end Cases;
   package Single is new Cases (Float, "tests/fixtures/values_f32.tsv");
   package Double is new Cases (Long_Float, "tests/fixtures/values.tsv");
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Single.Forms'Access, "Given forms when replayed then f32 passes");
      Register_Routine
        (T, Double.Forms'Access, "Given forms when replayed then f64 passes");
      Register_Routine
        (T, Single.Loader'Access, "Given loader when read then f32 matches");
      Register_Routine
        (T, Double.Loader'Access, "Given loader when read then f64 matches");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada forms and loader"));
end Forms_Loader_Tests;
