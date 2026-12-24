with Ada.Strings.Fixed;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Optical;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   package Lib is new Ricemath_Materials_Optical (Long_Float);
   package O is new Lib.Optical;
   use type Lib.Error_Kind;
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada uncertain optical"));
   Suite_Object : aliased AUnit.Test_Suites.Test_Suite;
   Case_Object  : aliased Test;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * Long_Float'Max (abs B, 1.0e-13));

   function Measure (V, S : Long_Float) return Lib.Measured
   is ((Value => V, Std_Dev => S));

   procedure Check
     (Fn    : String;
      Got   : Lib.Uncertain_Output;
      Plain : Long_Float;
      Row   : Field_Vectors.Vector;
      Cols  : Field_Vectors.Vector;
      Two   : Boolean);
   procedure Check
     (Fn    : String;
      Got   : Lib.Uncertain_Output;
      Plain : Long_Float;
      Row   : Field_Vectors.Vector;
      Cols  : Field_Vectors.Vector;
      Two   : Boolean)
   is
      G : constant Field_Vectors.Vector := Split (Row (Positive (7)), ',');
   begin
      Assert (Got.Value = Plain, Fn & " nominal bits");
      Assert (Close (Got.Value, To_Long_Float (Row (6))), Fn & " value");
      Assert (Close (Got.Std_Dev, To_Long_Float (Row (8))), Fn & " std_dev");
      Assert (Close (Got.Gradient (1), To_Long_Float (G (1))), Fn & " g1");
      if Two then
         Assert (Close (Got.Gradient (2), To_Long_Float (G (2))), Fn & " g2");
      end if;
      pragma Unreferenced (Cols);
   end Check;

   --  Given the reference table, when each overload runs, then value, sigma
   --  and gradient agree and the value has the plain bits.
   procedure Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Table := Read ("tests/data/uncertain_reference.tsv");
      Seen : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Fn    : constant String := Row (1);
            Prop  : constant Boolean :=
              Ada.Strings.Fixed.Index (Fn, "_propagate") > 0;
            Base  : constant String :=
              Fn (Fn'First .. Fn'Last - (if Prop then 10 else 2));
            A     : constant Field_Vectors.Vector := Split (Row (3), ',');
            S     : constant Field_Vectors.Vector := Split (Row (4), ',');
            Two   : constant Boolean := Natural (A.Length) > 1;
            X     : constant Long_Float := To_Long_Float (A (1));
            Y     : constant Long_Float :=
              (if Two then To_Long_Float (A (2)) else 0.0);
            MX    : constant Lib.Measured :=
              Measure (X, To_Long_Float (S (1)));
            MY    : constant Lib.Measured :=
              (if Two
               then Measure (Y, To_Long_Float (S (2)))
               else Lib.Exact (0.0));
            C     : constant Lib.Correlation :=
              (if Prop then [[1.0, 0.25], [0.25, 1.0]] else Lib.Identity);
            Comp  : constant Natural := Natural'Value (Row (5));
            R     : Lib.Output_Result (True, Lib.No_Value, 0, 0);
            Plain : Real_Holder;
         begin
            null;
         end;
      end loop;
      Assert (Seen = 22, "reference rows seen:" & Natural'Image (Seen));
   end Reference;
end Uncertain_Tests;
