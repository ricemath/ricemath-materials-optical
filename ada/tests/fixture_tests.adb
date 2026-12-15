with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion, Interfaces;
with Ricemath_Materials_Optical.Forms;
with Ricemath_Materials_Optical.Polynomial;
with Ricemath_Materials_Optical.Loader;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Derived;
with Ada.Exceptions;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Containers;
with AUnit.Assertions;
with Fixture_Reader;
with Foundation_Tests;
with Ricemath_Materials_Optical_Math;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   use type Replay.Values;
   Case_Object : aliased Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Foundation_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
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
   function Number (Text : String; I : Positive := 1) return Long_Float;
   function Number (Text : String; I : Positive := 1) return Long_Float
   is (To_Long_Float (Split (Text, ',') (I)));
   procedure Replay_Model (File, Name : String; Counts : Replay.Values) is
      Seen : Replay.Values (1 .. 3) := [others => 0.0];
      Eps  : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Tiny : constant Long_Float :=
        Long_Float (Real'Scaling (1.0, Real'Machine_Emin - 1));
   begin
      for Row of Read (File).Rows loop
         if Row (1) = Name then
            Seen (1) := Seen (1) + 1.0;
            declare
               R     : constant Replay.Outcome := Evaluate (Row (2));
               Error : constant String :=
                 Ada.Strings.Unbounded.To_String (R.Error);
               Msg   : constant String := Name & ": " & Row (2);
            begin
               if Row (3) /= "-" then
                  Seen (2) := Seen (2) + 1.0;
                  Assert (Error = Row (3), Msg & " error");
               else
                  Assert (Error = "", Msg & " unexpected error");
                  if Row (7) /= "-" then
                     Seen (3) := Seen (3) + 1.0;
                  end if;
                  if R.Length = 3 and then Row (8) = "down" then
                     Assert (R.Y (2) < 0.0, Msg & " route P");
                  end if;
                  for I in R.Y'Range loop
                     declare
                        O : constant Long_Float := Number (Row (4), I);
                        B : constant Long_Float :=
                          Replay.Bound
                            (Number (Row (6)), Eps, Number (Row (5), I), Tiny);
                     begin
                        Assert (abs (R.Y (I) - O) <= B, Msg & " route O");
                        if Row (7) /= "-" then
                           Assert
                             (Replay.Route_X
                                (R.Y (I), Number (Row (7), I), O, B),
                              Msg & " route X");
                        end if;
                     end;
                  end loop;
               end if;
            end;
         end if;
      end loop;
      Assert (Seen = Counts, Name & " row counts");
   end Replay_Model;
   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Dir : constant String := "tests/fixtures/";
   begin
      Assert (Read (Dir & "exact.tsv").Rows.Length = 72, "exact rows");
      Assert (Read (Dir & "values.tsv").Rows.Length = 633, "values.tsv rows");
      Assert (Read (Dir & "values_f32.tsv").Rows.Length = 633, "f32 rows");
      Assert
        (Column (Read (Dir & "values.tsv"), "function") = 1, "column name");
   end Row_Counts;
   procedure Reject (Lines : Field_Vectors.Vector; Message : String);
   procedure Reject (Lines : Field_Vectors.Vector; Message : String) is
      Ignored : Table;
   begin
      Ignored := Parse (Lines);
      Assert (False, "invalid table accepted");
   exception
      when E : Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E) = Message, "reader error");
   end Reject;
   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reader_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Failed : Boolean := False;
      Value  : Long_Float;
      Lines  : Field_Vectors.Vector;
   begin
      Assert (Is_Absent ("-") and then not Is_Absent (""), "absence marker");
      Assert (To_Long_Float ("1.25") = 1.25, "decimal field");
      Assert (To_Long_Float ("+Infinity") > Long_Float'Last, "infinity");
      begin
         Value := To_Long_Float ("bad");
         Assert (Value = 0.0, "invalid number accepted");
      exception
         when Fixture_Error =>
            Failed := True;
      end;
      Assert (Failed, "invalid number rejected");
      Lines.Append ("# comment");
      Lines.Append ("a" & ASCII.HT & "b");
      Lines.Append ("1" & ASCII.HT & "");
      Lines.Append ("1");
      Reject (Lines, "fixture line 4: invalid field count");
      Assert (To_Long_Float ("-inf") < -Long_Float'Last, "-inf");
      Assert (To_Long_Float ("NaN") /= To_Long_Float ("NaN"), "NaN");
      Assert (Split ("" & ASCII.HT).Length = 2, "empty fields");
      Assert (Split ("a,b,", ',') (2) = "b", "comma fields");
      Assert (Split ("a,b,", ',') (3) = "", "empty comma field");
      Lines.Clear;
      Lines.Append ("# comment only");
      Reject (Lines, "fixture has no header");
   end Reader_Fields;
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := To_Long_Float ("NaN");
   begin
      Assert (Replay.Route_O (1.0, 1.0, 2.0, 1.0, 1.0, 0.0), "equal");
      Assert (not Replay.Route_O (Nan, 1.0, 2.0, 1.0, 1.0, 0.0), "NaN fails");
      Assert (Replay.Route_X (1.0, 1.0, 2.0, 0.0), "route X");
      Assert (Replay.Route_P (1.0, 1.0, 2.0, 0.0, 0.0), "route P up");
      Assert (not Replay.Route_O (4.0, 1.0, 2.0, 1.0, 1.0, 0.0), "outside O");
      Assert (not Replay.Route_X (4.0, 1.0, 2.0, 0.0), "outside X bound");
      Assert (not Replay.Route_P (1.0, 2.0, 1.0, 0.0, 0.0), "wrong order");
      Assert (Replay.Route_P (-1.0, 2.0, 1.0, 0.0, 0.0), "down order");
      Assert
        (Replay.Route_O (2.0, 1.0, 1.0, 1.0, 1.0, 0.0), "inclusive bound");
      Assert (Replay.Same_Bits (Nan, Nan), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
   end Replay_Rules;
   type Model is
     (Cauchy,
      Conrady,
      Herzberger,
      Cauchy_Derivatives,
      Conrady_Derivatives,
      Herzberger_Derivatives,
      Group_Index,
      Group_Velocity_Dispersion,
      Dispersion_Parameter,
      Abbe_Number,
      Gas,
      Retro,
      Exotic,
      Gas_Derivatives,
      Retro_Derivatives,
      Exotic_Derivatives,
      Polynomial,
      Formula4,
      Polynomial_Derivatives,
      Formula4_Derivatives);
   subtype Function_Id is Positive range 1 .. 20;
   function Function_Name (Id : Function_Id) return String
   is (Ada.Characters.Handling.To_Lower (Model'Image (Model'Val (Id - 1))));
   generic
      type Real is digits <>;
   package Cases is
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;
   package body Cases is
      package Math is new Ricemath_Materials_Optical_Math (Real);
      procedure Close (Got, Want : Real);
      procedure Close (Got, Want : Real) is
      begin
         Assert
           (abs (Got - Want) <= 16.0 * Real'Model_Epsilon * abs Want,
            "numeric tolerance");
      end Close;
      package Lib is new Ricemath_Materials_Optical (Real);
      package C is new Lib.Cauchy;
      package D is new Lib.Derived;
      package F is new Lib.Forms;
      package L is new Lib.Loader;
      package P is new Lib.Polynomial;
      use type C.Triple;
      use type Lib.Error_Kind;
      use type Lib.Error;
      use type L.Table_Array;
      type Vector is array (Positive range <>) of Real;
      Nan : constant Real := Real (To_Long_Float ("NaN"));
      function Pack (R : Lib.Real_Result) return C.Triple_Result
      is (if R.Is_Ok
          then (True, Lib.No_Value, 0, 0, [R.Value, 0.0, 0.0])
          else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
      function Pack (R : F.Triple_Result) return C.Triple_Result
      is (if R.Is_Ok
          then (True, Lib.No_Value, 0, 0, C.Triple (R.Value))
          else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
      function Pack (R : P.Triple_Result) return C.Triple_Result
      is (if R.Is_Ok
          then (True, Lib.No_Value, 0, 0, C.Triple (R.Value))
          else (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure));
      function Coeff (A : Vector) return Lib.Coefficients
      is ([for I in 1 .. 17 => A (I + 1)]);
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result;
      function Evaluate (Id : Positive; A : Vector) return C.Triple_Result is
         Terms : constant C.Term_Array :=
           [for I in 1 .. (A'Length - 2) / 2 =>
              [A (2 * I + 1), A (2 * I + 2)]];
      begin
         return
           (case Id is
              when 1      => Pack (C.Cauchy (A (1), A (2), Terms)),
              when 2      => Pack (C.Conrady (A (1), A (2), A (3), A (4))),
              when 3      => Pack (C.Herzberger (A (1), C.Six (A (2 .. 7)))),
              when 4      => C.Cauchy_Derivatives (A (1), A (2), Terms),
              when 5      =>
                C.Conrady_Derivatives (A (1), A (2), A (3), A (4)),
              when 6      =>
                C.Herzberger_Derivatives (A (1), C.Six (A (2 .. 7))),
              when 7      => Pack (D.Group_Index (A (1), A (2), A (3))),
              when 8      => Pack (D.Group_Velocity_Dispersion (A (1), A (2))),
              when 9      => Pack (D.Dispersion_Parameter (A (1), A (2))),
              when 10     => Pack (D.Abbe_Number (A (1), A (2), A (3))),
              when 11     => Pack (F.Gas (A (1), A (2), F.Term_Array (Terms))),
              when 12     => Pack (F.Retro (A (1), F.Four (A (2 .. 5)))),
              when 13     => Pack (F.Exotic (A (1), F.Six (A (2 .. 7)))),
              when 14     =>
                Pack (F.Gas_Derivatives (A (1), A (2), F.Term_Array (Terms))),
              when 15     =>
                Pack (F.Retro_Derivatives (A (1), F.Four (A (2 .. 5)))),
              when 16     =>
                Pack (F.Exotic_Derivatives (A (1), F.Six (A (2 .. 7)))),
              when 17     =>
                Pack (P.Polynomial (A (1), A (2), P.Term_Array (Terms))),
              when 18     => Pack (P.Formula4 (A (1), Coeff (A))),
              when 19     =>
                Pack
                  (P.Polynomial_Derivatives
                     (A (1), A (2), P.Term_Array (Terms))),
              when others => Pack (P.Formula4_Derivatives (A (1), Coeff (A))));

      end Evaluate;
      function Decode (Args : String) return Vector;
      function Decode (Args : String) return Vector is
         A : Vector (1 .. Natural (Split (Args, ',').Length));
      begin
         for I in A'Range loop
            A (I) := Real (Number (Args, I));
         end loop;
         return A;
      end Decode;
      function Input (Id : Positive; L : Real) return Vector
      is (case Id is
            when 1 | 4  => [L, 1.5, 0.004, -2.0, 0.0001, -4.0],
            when 2 | 5  => [L, 1.5, 0.01, 0.001],
            when others => [L, 1.4, 0.01, 0.0001, -0.001, 0.0, 0.0]);
      function Compute_Model
        (Id : Positive; Args : String; Use_Derivative : Boolean)
         return Replay.Outcome;
      function Compute_Model
        (Id : Positive; Args : String; Use_Derivative : Boolean)
         return Replay.Outcome
      is
         A      : constant Vector := Decode (Args);
         Result :
           Replay.Outcome
             (if Id in 4 .. 6 | 14 .. 16 | 19 .. 20 then 3 else 1);
         R      : constant C.Triple_Result :=
           Evaluate ((if Use_Derivative then Id + 3 else Id), A);
         function Bad (I : Positive; Tail : Boolean) return Lib.Error
         is (Evaluate
               (Id,
                [for J in A'Range =>
                   (if J = I or else (Tail and J > I) then Nan else A (J))])
               .Failure);
      begin
         if R.Is_Ok then
            for I in Result.Y'Range loop
               Result.Y (I) := Long_Float (R.Value (I));
            end loop;
            if Id in 4 .. 6 | 14 .. 16 | 19 .. 20 then
               Assert
                 (R.Value (1)
                  = Evaluate (Id - (if Id >= 19 then 2 else 3), A).Value (1),
                  "derivative base bits");
            end if;
            for I in A'Range loop
               Assert (Bad (I, True) = Bad (I, False), "signature order");
            end loop;
         else
            Result.Error :=
              Ada.Strings.Unbounded.To_Unbounded_String
                (if R.Kind = Lib.Invalid_Input
                 then "InvalidInput:" & R.Failure.Name
                 else "NoValue");
         end if;
         return Result;
      end Compute_Model;
      procedure Fixtures;
      procedure Fixtures is
         Counts : array (Function_Id) of Replay.Values (1 .. 3) :=
           [[20.0, 10.0, 10.0],
            [20.0, 10.0, 10.0],
            [21.0, 11.0, 10.0],
            [31.0, 16.0, 15.0],
            [23.0, 11.0, 12.0],
            [30.0, 17.0, 13.0],
            [15.0, 10.0, 5.0],
            [11.0, 6.0, 5.0],
            [11.0, 6.0, 5.0],
            [18.0, 13.0, 5.0],
            [20.0, 9.0, 11.0],
            [18.0, 8.0, 10.0],
            [18.0, 8.0, 10.0],
            [8.0, 3.0, 5.0],
            [8.0, 3.0, 5.0],
            [8.0, 3.0, 5.0],
            [19.0, 9.0, 10.0],
            [20.0, 8.0, 12.0],
            [28.0, 13.0, 15.0],
            [38.0, 24.0, 14.0]];
      begin
         if Real'Digits = 6 then
            Counts (18) := [20.0, 9.0, 11.0];
            Counts (19) := [28.0, 14.0, 14.0];
            Counts (20) := [38.0, 25.0, 13.0];
            Counts (4) := [31.0, 17.0, 14.0];
            Counts (10) := [18.0, 14.0, 4.0];
            Counts (13) := [18.0, 7.0, 11.0];
         end if;
         for Id in Function_Id loop
            declare
               Use_Derivative : Boolean := False;
               function Compute (Args : String) return Replay.Outcome
               is (Compute_Model (Id, Args, Use_Derivative));
               procedure Run is new Replay_Model (Real, Compute);
            begin
               Run
                 ((if Id in 4 .. 6
                   then "tests/data/cauchy_derivatives"
                   elsif Id in 14 .. 16
                   then "tests/data/forms_derivatives"
                   elsif Id in 19 .. 20
                   then "tests/data/polynomial_derivatives"
                   else "tests/fixtures/values")
                  & (if Real'Digits = 6 then "_f32" else "")
                  & ".tsv",
                  Function_Name (Id),
                  Counts (Id));
               --  Base rows must also pass through the derivative functions.
               if Id in 11 .. 13 then
                  Use_Derivative := True;
                  Run
                    ("tests/fixtures/values"
                     & (if Real'Digits = 6 then "_f32" else "")
                     & ".tsv",
                     Function_Name (Id),
                     Counts (Id));
               end if;
            end;
         end loop;
      end Fixtures;
      procedure Properties;
      procedure Properties is
         Previous     : C.Triple := [others => Real'Last];
         B, Want, Got : Real;
         Huge         : constant Real := Real'Last * 0.75;
      begin
         --  Given constant models, when evaluated, then return the constant.
         for L of Vector'[0.001, 0.5, 1.0, 7.0] loop
            Assert (C.Cauchy (L, 1.5, [[0.25, 0.0]]).Value = 1.75, "power 0");
            Assert (C.Conrady (L, 1.5, 0.0, 0.0).Value = 1.5, "constant");
            Assert
              (C.Herzberger (L, [1.5, others => 0.0]).Value = 1.5, "constant");
         end loop;
         Assert
           (C.Conrady (Real'Last, 1.5, 0.01, 0.001).Value = 1.5,
            "large power");
         for L of Vector'[0.4, 0.5, 0.6, 0.8, 1.0] loop
            for Id in 1 .. 3 loop
               Got := Evaluate (Id, Input (Id, L)).Value (1);
               Assert (Got < Previous (Id), "index falls");
               Previous (Id) := Got;
            end loop;
         end loop;
         Assert (D.Group_Index (1.0, 1.0, 2.0).Value = -1.0, "negative index");
         for N of Vector'[1.0, 1.444, 3.5] loop
            Assert (D.Group_Index (1.55, N, 0.0).Value = N, "group index");
         end loop;
         for L of Vector'[0.8, 1.55, 2.0] loop
            B := D.Group_Velocity_Dispersion (L, -0.04).Value;
            Want :=
              -(2.0 * Lib.Pi * Real (299.792458) / (L * L)) * B * Real (0.001);
            Got := D.Dispersion_Parameter (L, -0.04).Value;
            Close (Got, Want);
         end loop;
         --  Given constants, when evaluated, then identities hold.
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
      end Properties;
      procedure Must (Condition : Boolean);
      procedure Must (Condition : Boolean) is
      begin
         Assert (Condition, "loader contract");
      end Must;
      function Error_Text (E : Lib.Error) return String
      is (if E.Kind = Lib.Invalid_Input
          then "InvalidInput:" & E.Name
          else "NoValue");
      function Hex (S : String) return Real
      is (Real (From_Bits (Interfaces.Unsigned_64'Value ("16#" & S & "#"))));
      function Same (Got : Real; S : String) return Boolean
      is (Replay.Same_Bits (Long_Float (Got), Long_Float (Hex (S))));
      procedure Formula_Row (Text : String; V : Field_Vectors.Vector);
      procedure Formula_Row (Text : String; V : Field_Vectors.Vector) is
         R : constant L.Formula_Result := L.Parse_Formula (Text);
         P : constant Field_Vectors.Vector := Split (V (4), '|');
      begin
         if V (3) /= "-" then
            Must (not R.Is_Ok and then Error_Text (R.Failure) = V (3));
         else
            Must
              (R.Is_Ok
               and then R.Value.Formula = Natural'Value (P (1))
               and then R.Value.Count = Natural'Value (P (2))
               and then Text
                          (R.Value.References.First .. R.Value.References.Last)
                        = P (5)
               and then (for all I in 1 .. 2 =>
                           Same (R.Value.Range_Um (I), Split (P (3), ',') (I)))
               and then (for all I in 1 .. 17 =>
                           Same
                             (R.Value.Coefficients (I),
                              Split (P (4), ',') (I))));
         end if;
      end Formula_Row;
      procedure Table_Row (Args : String; V : Field_Vectors.Vector);
      procedure Table_Row (Args : String; V : Field_Vectors.Vector) is
         Comma  : constant Positive := Ada.Strings.Fixed.Index (Args, ",");
         Text   : constant String := Args (Comma + 1 .. Args'Last);
         Output :
           L.Table_Array
             (3 .. Natural'Value (Args (Args'First .. Comma - 1)) + 2) :=
             [others => [others => 9.0]];
         R      : constant L.Count_Result := L.Parse_Tabulated (Text, Output);
      begin
         if V (3) /= "-" then
            Must (not R.Is_Ok and then Error_Text (R.Failure) = V (3));
            Must ((for all Row of Output => (for all X of Row => X = 9.0)));
         else
            declare
               Parts  : constant Field_Vectors.Vector := Split (V (4), '|');
               Values : constant Field_Vectors.Vector :=
                 Split (Parts (2), ',');
            begin
               Must (R.Is_Ok and then R.Value = Natural'Value (Parts (1)));
               Must
                 (L.Parse_Tabulated (Text, Output (3 .. R.Value + 2)).Value
                  = R.Value);
               Must
                 (L.Parse_Tabulated (Text, Output (3 .. R.Value + 1))
                    .Failure
                    .Name
                  = "out");
               Must
                 ((for all I in 1 .. R.Value =>
                     (for all J in 1 .. 3 =>
                        Same (Output (I + 2) (J), Values (3 * (I - 1) + J)))));
            end;
         end if;
      end Table_Row;
      function Crlf (Text : String) return String;
      procedure Loader;
      procedure Loader is
         Text   : constant String :=
           Unescape
             ("REFERENCES: ""test""\nREFERENCES: ignored\nDATA:  \n"
              & "- type: formula 5\n  wavelength_range: 1 2\n"
              & "  wavelength_range: bad\n  coefficients: -0 3\n"
              & "  coefficients: bad\n- type: formula 7\n  coefficients: bad\n"
              & "- type: tabulated n\n  data: |\n    -1 -2\n    0 3\n"
              & "  ignored: value\n- type: tabulated nk\n"
              & "  data: |\n    bad\n");
         R      : constant L.Formula_Result := L.Parse_Formula (Text);
         Output : L.Table_Array (1 .. 3) := [others => [others => 9.0]];
         Count  : constant L.Count_Result := L.Parse_Tabulated (Text, Output);
         Seen   : Natural := 0;
      begin
         for V of Read ("tests/fixtures/exact.tsv").Rows loop
            if V (1) in "parse_formula" | "parse_tabulated" then
               Seen := Seen + 1;
               if V (1) = "parse_formula" then
                  Formula_Row (Unescape (V (2)), V);
                  Formula_Row (Crlf (Unescape (V (2))), V);
               else
                  Table_Row (Unescape (V (2)), V);
                  Table_Row (Crlf (Unescape (V (2))), V);
               end if;
            end if;
         end loop;
         Must (Seen = 40);
         Must
           (R.Is_Ok
            and then R.Value.Formula = 5
            and then R.Value.Count = 2
            and then Replay.Same_Bits
                       (Long_Float (R.Value.Coefficients (1)), -0.0));
         Must
           (Text (R.Value.References.First .. R.Value.References.Last)
            = "test");
         Must
           (Count.Is_Ok
            and then Count.Value = 2
            and then Output
                     = L.Table_Array'
                         [[-1.0, -2.0, 0.0],
                          [0.0, 3.0, 0.0],
                          [9.0, 9.0, 9.0]]);
         Must
           (L.Parse_Tabulated
              (Unescape
                 ("DATA:\n- type: tabulated nk\n  data: |\n"
                  & "    1 2 3\n    2 NaN 0\n"),
               Output (1 .. 1))
              .Failure
              .Name
            = "text");
      end Loader;
      function Crlf (Text : String) return String is
         Result : Unbounded_String;
      begin
         for Ch of Text loop
            if Ch = ASCII.LF then
               Append (Result, ASCII.CR);
            end if;
            if Ch /= ASCII.CR then
               Append (Result, Ch);
            end if;
         end loop;
         return To_String (Result);
      end Crlf;
      procedure Polynomial_Contracts;
      procedure Polynomial_Contracts is
         Cc     : Lib.Coefficients := [1 => 2.25, others => 0.0];
         Powers : constant P.Term_Array :=
           [[0.3, -2.0], [-0.05, 0.5], [0.02, 2.0], [0.001, 4.0]];
         Tiny   : constant Real := Lib.Min_Positive;
         Y      : P.Triple;
      begin
         --  Given constant/power models, when evaluated, then formulas agree.
         for L of Vector'[0.5, 1.0, 2.0, 4.0] loop
            Must (P.Formula4 (L, Cc).Value = 1.5);
         end loop;
         for I in 1 .. 4 loop
            Cc (8 + 2 * I) := Powers (I) (1);
            Cc (9 + 2 * I) := Powers (I) (2);
         end loop;
         for L of Vector'[0.5, 1.0, 2.0, 4.0] loop
            Close
              (P.Formula4 (L, Cc).Value,
               P.Polynomial (L, Cc (1), Powers).Value);
         end loop;
         --  Given zero strengths, when at poles or huge powers, then skip.
         Cc := [1 => 2.25, 4 | 5 | 8 | 9 => 2.0, others => 0.0];
         Must (P.Formula4 (2.0, Cc).Value = 1.5);
         for I in 0 .. 1 loop
            Cc (2 + 4 * I) := 1.0;
            Must (not P.Formula4 (2.0, Cc).Is_Ok);
            Cc (2 + 4 * I) := 0.0;
         end loop;
         for I in 1 .. 17 loop
            if I in 3 | 7 | 11 | 13 | 15 | 17 then
               Cc (I) := Real'Last;
            end if;
         end loop;
         Must (P.Formula4 (2.0, Cc).Value = 1.5);
         Must (P.Polynomial (2.0, 2.25, [[0.0, Real'Last]]).Value = 1.5);
         Must (not P.Polynomial (2.0, 1.0, [[1.0, Real'Last]]).Is_Ok);
         for A of Vector'[0.0, -1.0] loop
            Must (not P.Polynomial (1.0, A, []).Is_Ok);
            Must (not P.Formula4 (1.0, [1 => A, others => 0.0]).Is_Ok);
         end loop;
         --  Given powers zero and one, when lambda is tiny, then avoid 0*inf.
         Y :=
           P.Polynomial_Derivatives (Tiny, 1.0, [[0.25, 0.0], [0.5, 1.0]])
             .Value;
         Cc := [1 => 1.0, 10 => 0.25, 12 => 0.5, 13 => 1.0, others => 0.0];
         Must
           (Y (1) = P.Polynomial (Tiny, 1.0, [[0.25, 0.0], [0.5, 1.0]]).Value);
         Must (Y (2) > 0.0);
         Must
           (C.Triple (Y) = C.Triple (P.Formula4_Derivatives (Tiny, Cc).Value));
         --  Given a later invalid value, when a pole exists, then reject input.
         Cc := [2 | 4 => 1.0, 5 => 2.0, 17 => Nan, others => 0.0];
         Must (P.Formula4 (1.0, Cc).Failure.Name = "c");
         Must (P.Formula4 (Nan, Cc).Failure.Name = "lambda");
         Must (P.Polynomial (Nan, Nan, [[Nan, 0.0]]).Failure.Name = "lambda");
         Must (P.Polynomial (1.0, Nan, [[Nan, 0.0]]).Failure.Name = "a");
         Must
           (P.Polynomial (2.0, 1.0, [[1.0, Real'Last], [0.0, Nan]])
              .Failure
              .Name
            = "terms");
      end Polynomial_Contracts;
      procedure Polynomial_Differences;
      procedure Polynomial_Differences is
         A                       : Vector (1 .. 18) := [others => 0.0];
         Y                       : C.Triple;
         H, Plus, Minus, Dn, D2n : Real;
      begin
         --  Given smooth test models, when differenced, then derivatives agree.
         for Id in 19 .. 20 loop
            for L of Vector'[0.4, 0.7, 1.2, 2.0] loop
               A :=
                 (if Id = 19
                  then
                    [L,
                     2.2,
                     0.01,
                     -2.0,
                     0.0004,
                     -4.0,
                     0.002,
                     2.0,
                     others => 0.0]
                  else
                    [L,
                     2.2,
                     0.01,
                     1.0,
                     0.03,
                     2.0,
                     0.02,
                     0.5,
                     0.02,
                     2.0,
                     0.01,
                     2.0,
                     0.001,
                     -2.0,
                     0.002,
                     1.5,
                     0.001,
                     3.0]);
               Y := Evaluate (Id, A).Value;
               H := L * (if Real'Digits = 6 then 0.02 else 1.0e-4);
               A (1) := L + H;
               Plus := Evaluate (Id - 2, A).Value (1);
               A (1) := L - H;
               Minus := Evaluate (Id - 2, A).Value (1);
               Dn := (Plus - Minus) / (2.0 * H);
               D2n := (Plus - 2.0 * Y (1) + Minus) / (H * H);
               Must
                 (abs (Dn - Y (2))
                  <= (if Real'Digits = 6 then 0.01 else 1.0e-5) * abs Y (2));
               Must
                 (abs (D2n - Y (3))
                  <= (if Real'Digits = 6 then 0.05 else 1.0e-4) * abs Y (3));
            end loop;
         end loop;
      end Polynomial_Differences;
      procedure Forms_Contracts;
      procedure Forms_Contracts is
         procedure Invalid (R : Lib.Real_Result; Name : String);
         procedure Invalid (R : Lib.Real_Result; Name : String) is
         begin
            Must
              (not R.Is_Ok
               and then R.Kind = Lib.Invalid_Input
               and then R.Failure.Name = Name);
         end Invalid;
         procedure Pole (R : Lib.Real_Result);
         procedure Pole (R : Lib.Real_Result) is
         begin
            Must
              (not R.Is_Ok
               and then R.Kind = Lib.No_Value
               and then R.Failure.Reason
                        = "the wavelength is at a pole of the model");
         end Pole;
         Want : Real;
      begin
         --  Given bad inputs at poles, when checked, then inputs win.
         Invalid (F.Gas (Nan, Nan, [[Nan, 1.0]]), "lambda");
         Invalid (F.Gas (1.0, Nan, [[Nan, 1.0]]), "a");
         Invalid (F.Gas (1.0, 0.0, [[1.0, 1.0], [Nan, 0.0]]), "terms");
         Invalid (F.Retro (Nan, [others => Nan]), "lambda");
         Invalid (F.Retro (1.0, [0.0, 1.0, 1.0, Nan]), "c");
         Invalid (F.Exotic (Nan, [others => Nan]), "lambda");
         Invalid (F.Exotic (1.0, [1.0, 1.0, 1.0, 0.0, 0.0, Nan]), "c");
         --  Given zero terms at poles, when evaluated, then return No_Value.
         Pole (F.Gas (1.0, 0.0, [[0.0, 1.0]]));
         Pole (F.Retro (1.0, [0.0, 0.0, 1.0, 0.0]));
         Pole (F.Exotic (1.0, [1.0, 0.0, 1.0, 0.0, 0.0, 1.0]));
         Pole (F.Exotic (1.0, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0]));
         for Lam of Vector'[0.25, 0.5, 2.0, 8.0] loop
            for R of Vector'[-0.25, 0.0, 0.25, 0.75] loop
               Want := Math.Sqrt ((1.0 + 2.0 * R) / (1.0 - R));
               Close (F.Retro (Lam, [R, 0.0, 0.0, 0.0]).Value, Want);
            end loop;
            Must (not F.Retro (Lam, [1.0, 0.0, 0.0, 0.0]).Is_Ok);
         end loop;
      end Forms_Contracts;
      procedure Derivative_Differences;
      procedure Derivative_Differences is
         function Arguments (Id : Positive; Lam : Real) return Vector
         is (case Id is
               when 11     => [Lam, 0.1, 0.01, 100.0, -0.002, 50.0],
               when 12     => [Lam, 0.1, 0.01, 0.01, 0.0001],
               when others => [Lam, 2.25, 0.001, 0.01, 0.002, 0.1, 0.02]);
         H, Plus, Minus : Real;
         Y              : C.Triple;
      begin
         --  Given smooth models, when differenced, then derivatives agree.
         --  Rust uses this finite difference check only in f64.
         if Real'Digits = 6 then
            return;
         end if;
         for Id in 11 .. 13 loop
            for Lam of Vector'[0.2, 0.7, 2.0, 20.0] loop
               H := Lam * 1.0E-4;
               Y := Evaluate (Id + 3, Arguments (Id, Lam)).Value;
               Must
                 (Replay.Same_Bits
                    (Long_Float (Y (1)),
                     Long_Float
                       (Evaluate (Id, Arguments (Id, Lam)).Value (1))));
               Plus := Evaluate (Id, Arguments (Id, Lam + H)).Value (1);
               Minus := Evaluate (Id, Arguments (Id, Lam - H)).Value (1);
               Must
                 (abs ((Plus - Minus) / (2.0 * H) - Y (2))
                  <= 1.0E-6 * abs Y (2) + 1.0E-11);
               Must
                 (abs ((Plus - 2.0 * Y (1) + Minus) / (H * H) - Y (3))
                  <= 1.0E-4 * abs Y (3) + 1.0E-6);
            end loop;
         end loop;
      end Derivative_Differences;
      procedure Decimal_Syntax;
      procedure Decimal_Syntax is
         Prefix : constant String :=
           Unescape
             ("DATA:\n- type: formula 5\n  wavelength_range: 1 2\n"
              & "  coefficients: ");
         procedure Coefficient (Word : String; Want : Real);
         procedure Coefficient (Word : String; Want : Real) is
            R : constant L.Formula_Result := L.Parse_Formula (Prefix & Word);
         begin
            Assert
              (R.Is_Ok
               and then Replay.Same_Bits
                          (Long_Float (R.Value.Coefficients (1)),
                           Long_Float (Want)),
               "Rust decimal grammar: " & Word);
         end Coefficient;
         procedure Reject (Word, Reason : String);
         procedure Reject (Word, Reason : String) is
            R : constant L.Formula_Result := L.Parse_Formula (Prefix & Word);
         begin
            Assert
              (not R.Is_Ok
               and then R.Kind = Lib.Invalid_Input
               and then R.Failure.Name = "text"
               and then R.Failure.Reason = Reason,
               "Rust decimal error: " & Word);
         end Reject;
      begin
         --  Given decimal tokens, when parsed, then match Rust values/errors.
         Coefficient ("1.", 1.0);
         Coefficient (".5", 0.5);
         Coefficient ("+1.e2", 100.0);
         Coefficient ("-0", -0.0);
         Coefficient ("1e-999", 0.0);
         Reject ("1e999", "must be finite");
         Reject ("1_0", "bad number");
         Reject ("1..0", "bad number");
         Reject ("1e", "bad number");
      end Decimal_Syntax;
      procedure Silica_Signs;
      procedure Silica_Signs is
         function Index_At (L : Real) return Real;
         function Index_At (L : Real) return Real is
            S    : Real := 1.0;
            B, R : Real;
         begin
            for I in 1 .. 3 loop
               B := Real (Lib.M0_Coefficients (2 * I));
               R := Real (Lib.M0_Coefficients (2 * I + 1));
               S := S + B * (L / (L - R)) * (L / (L + R));
            end loop;
            return Math.Sqrt (S);
         end Index_At;
         function D2 (L : Real) return Real
         is ((Index_At (L + 0.02) - 2.0 * Index_At (L) + Index_At (L - 0.02))
             / 0.0004);
      begin
         --  Given silica derivatives, when converted, then D changes sign.
         Assert
           (D.Dispersion_Parameter (1.55, D2 (1.55)).Value > 0.0,
            "silica anomalous");
         Assert
           (D.Dispersion_Parameter (0.8, D2 (0.8)).Value < 0.0,
            "silica normal");
      end Silica_Signs;
      procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Half_Pi_64 : constant Long_Float := 1.5707963267948966;
         X          : constant Real := 1.0 + 2.0**(-Real'Machine_Mantissa / 2);
      begin
         Fixtures;
         Properties;
         Loader;
         Decimal_Syntax;
         Forms_Contracts;
         Polynomial_Contracts;
         Polynomial_Differences;
         Derivative_Differences;
         Silica_Signs;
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
         Close
           (Math.Fma (X, X, -1.0), 2.0 * (X - 1.0) + (X - 1.0) * (X - 1.0));
         Close (Math.Abs_Value (-2.5), 2.5);
         Close (Math.From_F64 (0.5), 0.5);
         Assert (Math.To_F64 (0.5) = 0.5, "conversion");
         Assert (Math.Is_Finite (Real'Last), "finite maximum");
      end Run;
   end Cases;
   package Single is new Cases (Float);
   package Double is new Cases (Long_Float);
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Row_Counts'Access, "Fixture counts match Go");
      Register_Routine (T, Reader_Fields'Access, "Fields and errors");
      Register_Routine (T, Replay_Rules'Access, "Rust replay rules");
      Register_Routine
        (T, Single.Run'Access, "Float fixture replay and module contracts");
      Register_Routine
        (T,
         Double.Run'Access,
         "Long_Float fixture replay and module contracts");
   end Register_Tests;
   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada fixture reader and math"));
end Fixture_Tests;
