with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Tests;
with Replay;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Brendel_Bormann;

package body Brendel_Bormann_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   Case_Object : aliased Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        Fixture_Tests.Suite;
   begin
      Result.Add_Test (Case_Object'Access);
      return Result;
   end Suite;

   type Long_Array is array (Positive range <>) of Long_Float;

   function Hyp (X, Y : Long_Float) return Long_Float
   is (Ada.Numerics.Long_Elementary_Functions.Sqrt (X * X + Y * Y));

   function Items (Text : String) return Field_Vectors.Vector;

   function Field (Row : Field_Vectors.Vector; Index : Positive) return String
   is (Row.Element (Index));

   function Items (Text : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ',' then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Items;

   generic
      type Real is digits <>;
      File : String;
   package Cases is
      procedure Replay_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Invalid_Layout (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Passive_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Drude_Limit (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Narrow_Gaussian (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Validation_First (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Faddeeva_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Cases;

   package body Cases is
      package Lib is new Ricemath_Materials_Optical (Real);
      package BB is new Lib.Brendel_Bormann;
      use type Lib.Error_Kind;
      type Osc_Array is array (Positive range <>) of BB.Oscillator;
      type Real_Array is array (Positive range <>) of Real;
      Nan : constant Real := Real (To_Long_Float ("NaN"));
      Inf : constant Real := Real (To_Long_Float ("Infinity"));

      function Named (R : Lib.Complex_Result; Name : String) return Boolean
      is (not R.Is_Ok
          and then R.Kind = Lib.Invalid_Input
          and then R.Failure.Name = Name);

      function Layout
        (Text : String; Count : out Natural) return BB.Oscillator_Array;
      function Layout
        (Text : String; Count : out Natural) return BB.Oscillator_Array
      is
         A     : constant Field_Vectors.Vector := Items (Text);
         Start : constant Positive :=
           (if Natural (A.Length) = 9 then 6 else 5);
         N     : constant Natural := (Natural (A.Length) - Start + 1) / 4;
         Osc   : BB.Oscillator_Array (1 .. N);
      begin
         Count := N;
         for J in 1 .. N loop
            for K in 1 .. 4 loop
               Osc (J) (K) :=
                 Real (To_Long_Float (A (Start + 4 * (J - 1) + K - 1)));
            end loop;
         end loop;
         return Osc;
      end Layout;

      procedure Replay_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab                  : constant Table := Read (File);
         C_Fn                 : constant Natural := Column (Tab, "function");
         C_Args               : constant Natural := Column (Tab, "args");
         C_Err                : constant Natural := Column (Tab, "error");
         C_O                  : constant Natural := Column (Tab, "o");
         C_Sc                 : constant Natural := Column (Tab, "scale");
         C_K                  : constant Natural := Column (Tab, "k");
         C_X                  : constant Natural := Column (Tab, "x");
         Rows, Errors, X_Rows : Natural := 0;
      begin
         for R of Tab.Rows loop
            if Field (R, C_Fn) = "brendel_bormann" then
               Rows := Rows + 1;
               declare
                  A   : constant Field_Vectors.Vector :=
                    Items (Field (R, C_Args));
                  N   : Natural;
                  Osc : constant BB.Oscillator_Array :=
                    Layout (Field (R, C_Args), N);
                  P   : constant array (1 .. 4) of Real :=
                    [for I in 1 .. 4 => Real (To_Long_Float (A (I)))];
                  Res : constant Lib.Complex_Result :=
                    BB.Evaluate (P (1), P (2), P (3), P (4), Osc);
                  Msg : constant String := "row " & Field (R, C_Args);
               begin
                  if Field (R, C_Err) /= "-" then
                     Errors := Errors + 1;
                     Assert (not Res.Is_Ok, Msg & ": expected error");
                     Assert
                       (Field (R, C_Err)
                        = (if Res.Kind = Lib.Invalid_Input
                           then "InvalidInput:" & Res.Failure.Name
                           else "NoValue"),
                        Msg & ": wrong error");
                  else
                     Assert (Res.Is_Ok, Msg & ": unexpected error");
                     declare
                        O   : constant Field_Vectors.Vector :=
                          Items (Field (R, C_O));
                        S   : constant Field_Vectors.Vector :=
                          Items (Field (R, C_Sc));
                        K   : constant Long_Float :=
                          To_Long_Float (Field (R, C_K));
                        E   : constant Long_Float :=
                          Long_Float (Real'Model_Epsilon);
                        Ti  : constant Long_Float :=
                          Long_Float (Real'Model_Small);
                        Got : constant array (1 .. 2) of Long_Float :=
                          [Long_Float (Res.Value.Re),
                           Long_Float (Res.Value.Im)];
                     begin
                        if Field (R, C_X) /= "-" then
                           X_Rows := X_Rows + 1;
                        end if;
                        for I in 1 .. 2 loop
                           Assert
                             (Replay.Route_O
                                (Got (I),
                                 To_Long_Float (O (I)),
                                 K,
                                 E,
                                 To_Long_Float (S (I)),
                                 Ti),
                              Msg & ": route O");
                           if Field (R, C_X) /= "-" then
                              declare
                                 X : constant Long_Float :=
                                   To_Long_Float (Items (Field (R, C_X)) (I));
                                 B : constant Long_Float :=
                                   Replay.Bound
                                     (K, E, To_Long_Float (S (I)), Ti);
                              begin
                                 Assert
                                   (Replay.Route_X
                                      (Got (I), X, To_Long_Float (O (I)), B),
                                    Msg & ": route X");
                              end;
                           end if;
                        end loop;
                     end;
                  end if;
               end;
            end if;
         end loop;
         Assert
           (Rows = 28 and then Errors = 16 and then X_Rows = 12, "row counts");
      end Replay_Rows;

      procedure Invalid_Layout (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Bad : constant array (1 .. 4) of BB.Oscillator :=
           [[0.5, 2.0, 0.1, 0.0],
            [0.5, -2.0, 0.1, 0.3],
            [Nan, 2.0, 0.1, 0.3],
            [0.5, 2.0, -0.1, 0.3]];
      begin
         for B of Bad loop
            Assert
              (Named (BB.Evaluate (1.0, 2.0, 0.0, 0.0, [B]), "oscillators"),
               "invalid oscillator");
         end loop;
         Assert
           (BB.Evaluate (1.0, 2.0, 0.0, 0.0, [[0.7, 2.0, 0.1, 0.3]]).Is_Ok,
            "valid oscillator");
      end Invalid_Layout;

      procedure Passive_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab    : constant Table := Read (File);
         C_Fn   : constant Natural := Column (Tab, "function");
         C_Args : constant Natural := Column (Tab, "args");
         C_Err  : constant Natural := Column (Tab, "error");
      begin
         for R of Tab.Rows loop
            if Field (R, C_Fn) = "brendel_bormann"
              and then Field (R, C_Err) = "-"
            then
               declare
                  A   : constant Field_Vectors.Vector :=
                    Items (Field (R, C_Args));
                  N   : Natural;
                  Osc : constant BB.Oscillator_Array :=
                    Layout (Field (R, C_Args), N);
                  Res : constant Lib.Complex_Result :=
                    BB.Evaluate
                      (Real (To_Long_Float (A (1))),
                       Real (To_Long_Float (A (2))),
                       Real (To_Long_Float (A (3))),
                       Real (To_Long_Float (A (4))),
                       Osc);
               begin
                  Assert (Res.Is_Ok and then Res.Value.Im >= 0.0, "passive");
               end;
            end if;
         end loop;
      end Passive_Rows;

      procedure Drude_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Eps  : constant Long_Float := Long_Float (Real'Model_Epsilon);
         None : constant BB.Oscillator_Array (1 .. 0) := [];
      begin
         for Omega_64 of Long_Array'[0.3, 1.0, 3.0, 8.0] loop
            for Gamma_64 of Long_Array'[0.0, 0.1, 2.0] loop
               declare
                  Omega   : constant Real := Real (Omega_64);
                  Gamma   : constant Real := Real (Gamma_64);
                  Res     : constant Lib.Complex_Result :=
                    BB.Evaluate (Omega, 2.5, 0.7, Gamma, None);
                  Num     : constant Long_Float :=
                    Long_Float (Real (0.7)) * 6.25;
                  Re      : constant Long_Float :=
                    Long_Float (Omega) * Long_Float (Omega);
                  Im      : constant Long_Float :=
                    Long_Float (Omega) * Long_Float (Gamma);
                  Den     : constant Long_Float := Re * Re + Im * Im;
                  Term_Re : constant Long_Float := Num * Re / Den;
                  Term_Im : constant Long_Float := -Num * Im / Den;
                  Mod_T   : constant Long_Float := Num / Hyp (Re, Im);
               begin
                  Assert (Res.Is_Ok, "drude result");
                  Assert
                    (abs (Long_Float (Res.Value.Re) - (1.0 - Term_Re))
                     <= 8.0 * Eps * (1.0 + Mod_T)
                     and then abs (Long_Float (Res.Value.Im) + Term_Im)
                              <= 8.0 * Eps * (1.0 + Mod_T),
                     "no oscillators equals Drude");
               end;
            end loop;
         end loop;
      end Drude_Limit;

      procedure Narrow_Gaussian (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
      begin
         for Omega_64 of Long_Array'[0.3, 1.0, 2.0, 3.0, 8.0] loop
            declare
               W       : constant Long_Float := Omega_64;
               Den_Re  : constant Long_Float := (2.0 - W) * (2.0 + W);
               Den_Im  : constant Long_Float := -W * 0.1;
               Den     : constant Long_Float :=
                 Den_Re * Den_Re + Den_Im * Den_Im;
               Num     : constant Long_Float := 0.7 * 2.5 * 2.5;
               Term_Re : constant Long_Float := Num * Den_Re / Den;
               Term_Im : constant Long_Float := -Num * Den_Im / Den;
               Res     : constant Lib.Complex_Result :=
                 BB.Evaluate
                   (Real (W), 2.5, 0.0, 0.0, [[0.7, 2.0, 0.1, 1.0e-6]]);
               Tol     : constant Long_Float :=
                 (if Real'Digits > 8 then 1.0e-6 else 1.0e-3)
                 * Hyp (Term_Re, Term_Im);
            begin
               Assert (Res.Is_Ok, "narrow result");
               Assert
                 (Hyp
                    (Long_Float (Res.Value.Re) - 1.0 - Term_Re,
                     Long_Float (Res.Value.Im) - Term_Im)
                  <= Tol,
                  "narrow Gaussian equals Lorentz");
            end;
         end loop;
      end Narrow_Gaussian;

      procedure Validation_First (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Big      : constant Real := Real'Last;
         Zero_Osc : constant BB.Oscillator := [0.0, 1.0, 0.0, 0.1];
      begin
         for Bad of Real_Array'[Nan, Inf, -1.0] loop
            Assert
              (Named
                 (BB.Evaluate (0.0, Bad, Bad, Bad, [[Bad, Bad, Bad, Bad]]),
                  "omega"),
               "omega first");
         end loop;
         for Bad of
           Osc_Array'
             [[0.0, 1.0, 0.1, 0.0],
              [0.0, -1.0, 0.1, 0.2],
              [Nan, 1.0, 0.1, 0.2],
              [0.0, 1.0, -0.1, 0.2]]
         loop
            Assert
              (Named (BB.Evaluate (1.0, 0.0, 0.0, 0.0, [Bad]), "oscillators"),
               "oscillator rule");
         end loop;
         declare
            Res : constant Lib.Complex_Result :=
              BB.Evaluate
                (1.0, Big, 1.0, 0.0, BB.Oscillator_Array'(1 .. 0 => Zero_Osc));
         begin
            Assert
              (not Res.Is_Ok and then Res.Kind = Lib.No_Value, "overflow");
         end;
         declare
            Res : constant Lib.Complex_Result :=
              BB.Evaluate (1.0, 1.0, 0.0, 0.0, [Zero_Osc]);
         begin
            Assert
              (Res.Is_Ok
               and then Res.Value.Re = 1.0
               and then Replay.Same_Bits (Long_Float (Res.Value.Im), 0.0),
               "zero strength is skipped");
         end;
      end Validation_First;

      procedure Faddeeva_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         W : Lib.Complex := BB.Faddeeva ((0.0, 0.0));
      begin
         Assert
           (Replay.Same_Bits (Long_Float (W.Re), 1.0)
            and then Replay.Same_Bits (Long_Float (W.Im), 0.0),
            "origin is exact");
         W := BB.Faddeeva ((32.0, 0.0));
         Assert
           (Replay.Same_Bits (Long_Float (W.Re), 0.0) and then W.Im > 0.0,
            "underflowed Gaussian part");
         for X of Long_Array'[0.1, 1.0, 3.0, 6.0] loop
            declare
               P  : constant Lib.Complex := BB.Faddeeva ((Real (X), 0.3));
               M  : constant Lib.Complex := BB.Faddeeva ((Real (-X), 0.3));
               Re : constant Lib.Complex := BB.Faddeeva ((Real (X), 0.0));
            begin
               Assert
                 (abs (Long_Float (M.Re) - Long_Float (P.Re))
                  <= 1.0e4 * Long_Float (Real'Model_Epsilon)
                  and then abs (Long_Float (M.Im) + Long_Float (P.Im))
                           <= 1.0e4 * Long_Float (Real'Model_Epsilon),
                  "reflection");
               Assert (Re.Re >= 0.0 and then Re.Re <= 1.0, "real axis");
            end;
         end loop;
      end Faddeeva_Rules;
   end Cases;

   package Single is new Cases (Float, "tests/fixtures/values_f32.tsv");
   package Double is new Cases (Long_Float, "tests/fixtures/values.tsv");

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Single.Replay_Rows'Access, "BB replay f32");
      Register_Routine (T, Double.Replay_Rows'Access, "BB replay f64");
      Register_Routine (T, Single.Invalid_Layout'Access, "BB layout f32");
      Register_Routine (T, Double.Invalid_Layout'Access, "BB layout f64");
      Register_Routine (T, Single.Passive_Rows'Access, "BB passive f32");
      Register_Routine (T, Double.Passive_Rows'Access, "BB passive f64");
      Register_Routine (T, Single.Drude_Limit'Access, "BB drude f32");
      Register_Routine (T, Double.Drude_Limit'Access, "BB drude f64");
      Register_Routine (T, Single.Narrow_Gaussian'Access, "BB narrow f32");
      Register_Routine (T, Double.Narrow_Gaussian'Access, "BB narrow f64");
      Register_Routine (T, Single.Validation_First'Access, "BB validate f32");
      Register_Routine (T, Double.Validation_First'Access, "BB validate f64");
      Register_Routine (T, Single.Faddeeva_Rules'Access, "BB faddeeva f32");
      Register_Routine (T, Double.Faddeeva_Rules'Access, "BB faddeeva f64");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada Brendel-Bormann"));
end Brendel_Bormann_Tests;
