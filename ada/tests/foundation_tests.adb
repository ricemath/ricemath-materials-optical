with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical_Errors;

package body Foundation_Tests is
   use AUnit.Assertions;
   package Single is new Ricemath_Materials_Optical (Float);
   package Double is new Ricemath_Materials_Optical (Long_Float);

   Suite_Object : aliased AUnit.Test_Suites.Test_Suite;
   Case_Object  : aliased Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Suite_Object.Add_Test (Case_Object'Access);
      return Suite_Object'Access;
   end Suite;

   procedure Equal_Text (Actual, Expected, Message : String);
   procedure Equal_Text (Actual, Expected, Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Equal_Text;

   procedure Versions (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Constants (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Versions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Single.Version & """" then
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals Cargo.toml");
      Equal_Text (Single.Version, Double.Version, "Both versions agree");
   end Versions;

   procedure Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Materials_Optical_Errors;
      Invalid : constant Error :=
        (Invalid_Input, 6, 33, "must be finite and greater than 0", "lambda");
      Missing : constant Error := (No_Value, 0, 4, "pole");
      Empty   : constant Error := (Invalid_Input, 0, 0, "", "");
   begin
      Assert
        (Display (Invalid)
         = "invalid input lambda: must be finite and greater than 0",
         "InvalidInput Display");
      Assert (Display (Missing) = "no value: pole", "NoValue Display");
      Assert (Display (Empty) = "invalid input : ", "Empty error fields");
   end Error_Text;

   generic
      type Real is digits <>;
   procedure Check_Constants;

   procedure Check_Constants is
      package Optical is new Ricemath_Materials_Optical (Real);
      use Optical;
      Success : constant Real_Result := (True, Invalid_Input, 0, 0, 2.0);
      Failure : constant Real_Result :=
        (False, No_Value, 0, 4, (No_Value, 0, 4, "pole"));
      procedure Equal (Actual, Expected : Real; Message : String);
      procedure Equal (Actual, Expected : Real; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Equal;
   begin
      Equal (Zero, 0.0, "ZERO");
      Equal (One, 1.0, "ONE");
      Equal (Two, 2.0, "TWO");
      Equal (Half, 0.5, "HALF");
      Equal (Pi, Real (Long_Float'(3.141592653589793)), "PI");
      Equal (Epsilon, Real'Model_Epsilon, "EPSILON");
      Equal (Max, Real'Last, "MAX");
      Equal
        (Min_Positive,
         Real'Scaling (1.0, Real'Machine_Emin - 1),
         "MIN_POSITIVE");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "Rust mantissa");
      Equal (Success.Value, 2.0, "Successful result");
      Equal_Text
        (Display (Failure.Failure), "no value: pole", "Failed result");
      Assert (Materials'Length = 13, "Only the 13 Rust materials");
   end Check_Constants;

   function Field
     (Text : String; Separator : Character; Position : Positive) return String;
   function Field
     (Text : String; Separator : Character; Position : Positive) return String
   is
      First : Positive := Text'First;
      Last  : Natural;
   begin
      for I in 1 .. Position loop
         Last :=
           Ada.Strings.Fixed.Index (Text, String'(1 => Separator), First);
         if I = Position then
            return Text (First .. (if Last = 0 then Text'Last else Last - 1));
         end if;
         First := Last + 1;
      end loop;
      return "";
   end Field;

   generic
      type Real is digits <>;
   procedure Check_Materials;
   procedure Check_Materials is
      package Optical is new Ricemath_Materials_Optical (Real);
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
      procedure Check (Item : Optical.Material; Expected : String);
      procedure Check (Item : Optical.Material; Expected : String) is
         Coeffs : constant String := Field (Expected, '|', 3);
         Limits : constant String := Field (Expected, '|', 4);
      begin
         Equal_Text (Item.Name.all, Field (Expected, '|', 1), "Material name");
         Assert
           (Item.Formula = Natural'Value (Field (Expected, '|', 2)),
            "Material formula");
         Equal_Text
           (Item.References.all, Field (Expected, '|', 5), "References");
         Assert
           (Item.Coefficients'Length
            = Ada.Strings.Fixed.Count (Coeffs, ",") + 1,
            "Coefficient count");
         for I in Item.Coefficients'Range loop
            Assert
              (Bits (Item.Coefficients (I))
               = Interfaces.Unsigned_64'Value
                   ("16#" & Field (Coeffs, ',', I) & "#"),
               "Coefficient bits");
         end loop;
         for I in Item.Range_Um'Range loop
            Assert
              (Bits (Item.Range_Um (I))
               = Interfaces.Unsigned_64'Value
                   ("16#" & Field (Limits, ',', I) & "#"),
               "Range bits");
         end loop;
      end Check;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/fixtures/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Field (Line, ASCII.HT, 1) = "material" then
               declare
                  Index : constant Natural :=
                    Natural'Value (Field (Line, ASCII.HT, 2));
               begin
                  if Index in Optical.Materials'Range then
                     Check
                       (Optical.Materials (Index).all,
                        Field (Line, ASCII.HT, 4));
                     Seen := Seen + 1;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 13, "All material fixtures replayed");
   end Check_Materials;

   procedure Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check_Single is new Check_Constants (Float);
      procedure Check_Double is new Check_Constants (Long_Float);
      procedure Materials_Single is new Check_Materials (Float);
      procedure Materials_Double is new Check_Materials (Long_Float);
   begin
      Check_Single;
      Check_Double;
      Materials_Single;
      Materials_Double;
   end Constants;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Versions'Access, "Given Cargo when Version then equal");
      Register_Routine
        (T, Error_Text'Access, "Given errors when Display then Rust text");
      Register_Routine
        (T, Constants'Access, "Given both reals then Rust constants");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada foundation");
   end Name;
end Foundation_Tests;
