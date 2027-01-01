with Ada.Numerics;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader;
with Ricemath_Materials_Optical;
with Ricemath_Materials_Optical.Cauchy;
with Ricemath_Materials_Optical.Derived;
with Ricemath_Materials_Optical.Optical;
with Ricemath_Materials_Optical.Oscillator;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   package Lib is new Ricemath_Materials_Optical (Long_Float);
   package O is new Lib.Optical;
   package D is new Lib.Derived;
   package Osc is new Lib.Oscillator;
   package Cy is new Lib.Cauchy;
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

   procedure Run_Base
     (Base  : String;
      Comp  : Natural;
      X, Y  : Lib.Measured;
      C     : Lib.Correlation;
      Got   : out Lib.Uncertain_Output;
      Plain : out Long_Float;
      Found : out Boolean);
   procedure Run_Base
     (Base  : String;
      Comp  : Natural;
      X, Y  : Lib.Measured;
      C     : Lib.Correlation;
      Got   : out Lib.Uncertain_Output;
      Plain : out Long_Float;
      Found : out Boolean)
   is
      procedure Take (R : Lib.Output_Result; P : Lib.Real_Result);
      procedure Take (R : Lib.Output_Result; P : Lib.Real_Result) is
      begin
         Assert (R.Is_Ok and then P.Is_Ok, Base & " fails");
         Got := R.Value;
         Plain := P.Value;
      end Take;
   begin
      Found := True;
      Got := (0.0, 0.0, [0.0, 0.0], (others => <>));
      Plain := 0.0;
      if Base = "absorption_coefficient" then
         Take
           (O.Absorption_Coefficient (X, Y, C),
            O.Absorption_Coefficient (X.Value, Y.Value));
      elsif Base = "extinction_coefficient" then
         Take
           (O.Extinction_Coefficient (X, Y, C),
            O.Extinction_Coefficient (X.Value, Y.Value));
      elsif Base = "photon_energy_ev" then
         Take (O.Photon_Energy_Ev (X), O.Photon_Energy_Ev (X.Value));
      elsif Base = "wavelength_um" then
         Take (O.Wavelength_Um (X), O.Wavelength_Um (X.Value));
      elsif Base = "wavenumber_per_cm" then
         Take (O.Wavenumber_Per_Cm (X), O.Wavenumber_Per_Cm (X.Value));
      elsif Base = "wavelength_from_wavenumber_um" then
         Take
           (O.Wavelength_From_Wavenumber_Um (X),
            O.Wavelength_From_Wavenumber_Um (X.Value));
      elsif Base = "frequency_thz" then
         Take (O.Frequency_Thz (X), O.Frequency_Thz (X.Value));
      elsif Base = "wavelength_from_frequency_um" then
         Take
           (O.Wavelength_From_Frequency_Um (X),
            O.Wavelength_From_Frequency_Um (X.Value));
      elsif Base = "permittivity_from_nk" then
         declare
            P  : constant Lib.Pair_Result := O.Permittivity_From_Nk (X, Y, C);
            PP : constant Lib.Complex_Result :=
              O.Permittivity_From_Nk (X.Value, Y.Value);
         begin
            Assert (P.Is_Ok and then PP.Is_Ok, Base & " fails");
            Got := P.Value (Comp + 1);
            Plain := (if Comp = 0 then PP.Value.Re else PP.Value.Im);
         end;
      elsif Base = "nk_from_permittivity" then
         declare
            P  : constant Lib.Pair_Result := O.Nk_From_Permittivity (X, Y, C);
            PP : constant Lib.Complex_Result :=
              O.Nk_From_Permittivity ((X.Value, Y.Value));
         begin
            Assert (P.Is_Ok and then PP.Is_Ok, Base & " fails");
            Got := P.Value (Comp + 1);
            Plain := (if Comp = 0 then PP.Value.Re else PP.Value.Im);
         end;
      else
         Found := False;
      end if;
   end Run_Base;

   --  Three-input forms, run for the reference rows of those functions.
   procedure Run_Three
     (Base  : String;
      A, S  : Field_Vectors.Vector;
      Prop  : Boolean;
      Comp  : Natural;
      Got   : out Lib.Uncertain_Output_4;
      Plain : out Long_Float;
      Found : out Boolean);
   procedure Run_Three
     (Base  : String;
      A, S  : Field_Vectors.Vector;
      Prop  : Boolean;
      Comp  : Natural;
      Got   : out Lib.Uncertain_Output_4;
      Plain : out Long_Float;
      Found : out Boolean)
   is
      N : constant Positive := Positive (A.Length);
      X : Lib.Measured_4 := [others => Lib.Exact (0.0)];
      C : Lib.Correlation_4 := Lib.Identity_4;
   begin
      Found :=
        Base = "group_index"
        or else Base = "abbe_number"
        or else Base = "conrady"
        or else Base = "drude";
      Got := (0.0, 0.0, [others => 0.0], (others => <>));
      Plain := 0.0;
      if not Found then
         return;
      end if;
      for I in 1 .. N loop
         X (I) := Measure (To_Long_Float (A (I)), To_Long_Float (S (I)));
      end loop;
      if Prop then
         for I in 1 .. N loop
            for J in 1 .. N loop
               if I /= J then
                  C (I, J) := 0.25;
               end if;
            end loop;
         end loop;
      end if;
      if Base = "drude" then
         declare
            R : constant Osc.Pair_4_Result :=
              Osc.Drude (X (1), X (2), X (3), X (4), C);
            P : constant Lib.Complex_Result :=
              Osc.Drude (X (1).Value, X (2).Value, X (3).Value, X (4).Value);
         begin
            Assert (R.Is_Ok and then P.Is_Ok, "drude fails");
            Got := R.Value (Comp + 1);
            Plain := (if Comp = 0 then P.Value.Re else P.Value.Im);
         end;
         return;
      end if;
      declare
         G  : constant Boolean := Base = "group_index";
         R  : constant Lib.Output_4_Result :=
           (if G
            then D.Group_Index (X (1), X (2), X (3), C)
            elsif Base = "conrady"
            then D.Conrady (X (1), X (2), X (3), X (4), C)
            else D.Abbe_Number (X (1), X (2), X (3), C));
         PG : constant Lib.Real_Result :=
           (if G
            then D.Group_Index (X (1).Value, X (2).Value, X (3).Value)
            elsif Base = "conrady"
            then
              Cy.Conrady (X (1).Value, X (2).Value, X (3).Value, X (4).Value)
            else D.Abbe_Number (X (1).Value, X (2).Value, X (3).Value));
      begin
         Assert (R.Is_Ok and then PG.Is_Ok, Base & " fails");
         Got := R.Value;
         Plain := PG.Value;
      end;
   end Run_Three;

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
            G     : constant Field_Vectors.Vector := Split (Row (7), ',');
            Two   : constant Boolean := Natural (A.Length) > 1;
            C     : constant Lib.Correlation :=
              (if Prop then [[1.0, 0.25], [0.25, 1.0]] else Lib.Identity);
            Got   : Lib.Uncertain_Output;
            Plain : Long_Float;
            Found : Boolean;
         begin
            Run_Base
              (Base,
               Natural'Value (Row (5)),
               Measure (To_Long_Float (A (1)), To_Long_Float (S (1))),
               (if Two
                then Measure (To_Long_Float (A (2)), To_Long_Float (S (2)))
                else Lib.Exact (0.0)),
               C,
               Got,
               Plain,
               Found);
            if not Found and then Natural (A.Length) >= 3 then
               declare
                  G3 : Lib.Uncertain_Output_4;
               begin
                  Run_Three
                    (Base,
                     A,
                     S,
                     Prop,
                     Natural'Value (Row (5)),
                     G3,
                     Plain,
                     Found);
                  if Found then
                     Seen := Seen + 1;
                     Assert (G3.Value = Plain, Fn & " nominal bits");
                     Assert
                       (Close (G3.Value, To_Long_Float (Row (6))),
                        Fn & " value");
                     Assert
                       (Close (G3.Std_Dev, To_Long_Float (Row (8))),
                        Fn & " sigma");
                     for I in 1 .. Natural (A.Length) loop
                        Assert
                          (Close (G3.Gradient (I), To_Long_Float (G (I))),
                           Fn & " gradient");
                     end loop;
                  end if;
                  Found := False;
               end;
            end if;
            if Found then
               Seen := Seen + 1;
               Assert (Got.Value = Plain, Fn & " nominal bits");
               Assert
                 (Close (Got.Value, To_Long_Float (Row (6))), Fn & " value");
               Assert
                 (Close (Got.Std_Dev, To_Long_Float (Row (8))), Fn & " sigma");
               Assert
                 (Close (Got.Gradient (1), To_Long_Float (G (1))), Fn & " g1");
               if Two then
                  Assert
                    (Close (Got.Gradient (2), To_Long_Float (G (2))),
                     Fn & " g2");
               end if;
            end if;
         end;
      end loop;
      Assert (Seen = 54, "reference rows seen:" & Natural'Image (Seen));
   end Reference;

   --  Given independent, correlated and exact inputs, when propagated, then
   --  the variance is the full covariance sum.
   procedure Exact_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Exact_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      K                   : constant Lib.Measured := Measure (0.1, 0.01);
      L                   : constant Lib.Measured := Measure (0.8, 0.02);
      Both                : constant Lib.Output_Result :=
        O.Absorption_Coefficient (K, L);
      Ex                  : constant Lib.Output_Result :=
        O.Absorption_Coefficient (Lib.Exact (0.1), Lib.Exact (0.8));
      Part                : constant Lib.Output_Result :=
        O.Absorption_Coefficient (Lib.Exact (0.1), L);
      Cor                 : constant Lib.Output_Result :=
        O.Absorption_Coefficient (K, L, [[1.0, 1.0], [1.0, 1.0]]);
      Large_Zero          : constant Lib.Output_4_Result :=
        D.Group_Index
          (Measure (1.0, 0.0),
           Measure (1.5, 1.0),
           Measure (1.0E200, 0.0),
           Lib.Identity_4);
      Large_Corr          : constant Lib.Output_4_Result :=
        D.Group_Index
          (Measure (1.0, 1.0),
           Measure (1.5, 1.0),
           Measure (1.0E200, 0.0),
           [[1.0, -0.5, 0.0, 0.0],
            [-0.5, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]]);
      Overflowed_Variance : constant Lib.Output_Result :=
        O.Absorption_Coefficient
          (Measure (1.0, 0.0), Measure (1.0E-100, 1.0E-100));
      G1                  : constant Long_Float := Both.Value.Gradient (1);
      G2                  : constant Long_Float := Both.Value.Gradient (2);
   begin
      Assert (Ex.Value.Std_Dev = 0.0, "wholly exact gives zero");
      Assert
        (Close (Part.Value.Std_Dev, abs (G2) * 0.02),
         "exact input contributes zero");
      Assert
        (Close (Both.Value.Std_Dev**2, (G1 * 0.01)**2 + (G2 * 0.02)**2),
         "independent variance");
      Assert
        (Close (Cor.Value.Std_Dev, abs (G1 * 0.01 + G2 * 0.02)),
         "full covariance sum");
      Assert
        (Large_Zero.Is_Ok and then Large_Zero.Value.Std_Dev = 1.0,
         "zero deviation suppresses an overflowing slope product");
      Assert
        (Large_Corr.Is_Ok
         and then abs (Large_Corr.Value.Std_Dev / 1.0E200 - 1.0) < 1.0E-15,
         "scaled covariance preserves a large correlated uncertainty");
      Assert
        (Overflowed_Variance.Is_Ok
         and then Close
                    (Overflowed_Variance.Value.Std_Dev,
                     4.0 * Ada.Numerics.Pi * 1.0E100),
         "overflowed optical variance is scaled instead of becoming zero");
   end Exact_Inputs;

   --  Given bad Std_Dev or nominal inputs, when run, then the error names it.
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Two  : constant Long_Float := Long_Float'Value ("2.0");
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      Inf  : constant Long_Float := Long_Float'Last * Two;
      NaN  : constant Long_Float := Zero * Inf;
      procedure Named (R : Lib.Output_Result; Name : String);
      procedure Named (R : Lib.Output_Result; Name : String) is
      begin
         Assert
           (not R.Is_Ok and then R.Kind = Lib.Invalid_Input, "error " & Name);
         Assert (R.Failure.Name = Name, "names " & Name);
      end Named;
   begin
      Named (O.Photon_Energy_Ev (Measure (0.8, -1.0)), "std_dev");
      Named (O.Photon_Energy_Ev (Measure (0.8, Inf)), "std_dev");
      Named (O.Photon_Energy_Ev (Measure (0.8, NaN)), "std_dev");
      Named (O.Photon_Energy_Ev (Measure (-0.8, 0.1)), "lambda_um");
      Named
        (O.Absorption_Coefficient (Measure (0.1, 0.0), Measure (0.0, 0.0)),
         "lambda");
   end Invalid;

   --  Given an interval that leaves the range, when run, then it succeeds
   --  with a near_limit note naming the input.
   procedure Limit (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Lib.Output_Result :=
        O.Photon_Energy_Ev (Measure (0.8, 0.5));
      Q : constant Lib.Output_Result :=
        O.Photon_Energy_Ev (Measure (0.8, 0.01));
   begin
      Assert (R.Is_Ok, "succeeds near the limit");
      Assert
        (Ada.Strings.Fixed.Index (Lib.Image (R.Value.Note), "near_limit") > 0
         and then Ada.Strings.Fixed.Index
                    (Lib.Image (R.Value.Note), "lambda_um")
                  > 0,
         "note names near_limit and input");
      Assert (Lib.Image (Q.Value.Note) = "", "no note far from limit");
   end Limit;

   --  Given a lambda interval that reaches 0 and an eps.im interval that
   --  reaches 0, when run, then the note names the input; far away, no note.
   procedure Limit_More (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Limit_More (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      G : constant Lib.Output_4_Result :=
        D.Group_Index
          (Measure (0.8, 0.5), Measure (1.5, 0.0), Measure (-0.1, 0.0));
      Q : constant Lib.Output_4_Result :=
        D.Abbe_Number
          (Measure (1.5, 0.0001),
           Measure (1.6, 0.0001),
           Measure (1.4, 0.0001));
      N : constant Lib.Pair_Result :=
        O.Nk_From_Permittivity (Measure (-4.0, 0.0), Measure (0.5, 0.4));
      F : constant Lib.Pair_Result :=
        O.Nk_From_Permittivity (Measure (-4.0, 0.0), Measure (0.5, 0.01));
      Y : constant Lib.Output_4_Result :=
        D.Conrady
          (Measure (0.8, 0.5),
           Measure (1.5, 0.0),
           Measure (0.01, 0.0),
           Measure (0.001, 0.0));
   begin
      Assert
        (Y.Is_Ok and then Lib.Image (Y.Value.Note) = "near_limit: lambda",
         "conrady near limit");
      Assert
        (G.Is_Ok and then Lib.Image (G.Value.Note) = "near_limit: lambda",
         "group_index near limit");
      Assert (Q.Is_Ok and then Lib.Image (Q.Value.Note) = "", "abbe far");
      Assert
        (N.Is_Ok and then Lib.Image (N.Value (1).Note) = "near_limit: eps.im",
         "nk_from_permittivity near limit");
      Assert
        (F.Is_Ok and then Lib.Image (F.Value (1).Note) = "",
         "nk_from_permittivity far");
   end Limit_More;

   --  Given Drude limits and invalid inputs, when the overloads run, then
   --  nominal errors, correlation errors, exact inputs and notes agree.
   procedure Drude_Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Drude_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Run (C : Lib.Correlation_4) return Osc.Pair_4_Result
      is (Osc.Drude
            (Measure (1.0, 0.01),
             Lib.Exact (1.5),
             Lib.Exact (2.0),
             Measure (1.0, 0.01),
             C));
      Exact  : constant Osc.Pair_4_Result :=
        Osc.Drude
          (Lib.Exact (2.0), Lib.Exact (1.5), Lib.Exact (2.0), Lib.Exact (0.0));
      Corner : constant Osc.Pair_4_Result := Run (Lib.Identity_4);
      C      : Lib.Correlation_4 := Lib.Identity_4;
      procedure Named (R : Osc.Pair_4_Result; Name : String);
      procedure Named (R : Osc.Pair_4_Result; Name : String) is
      begin
         Assert
           (not R.Is_Ok
            and then R.Kind = Lib.Invalid_Input
            and then R.Failure.Name = Name,
            "Drude names " & Name);
      end Named;
   begin
      Assert
        (Exact.Is_Ok
         and then Exact.Value (1).Std_Dev = 0.0
         and then Exact.Value (2).Std_Dev = 0.0,
         "Drude exact inputs");
      Assert
        (Corner.Is_Ok
         and then Lib.Image (Corner.Value (1).Note)
                  = "near_limit: omega - gamma",
         "Drude corner warning");
      C (1, 4) := 1.0;
      C (4, 1) := 1.0;
      Assert (Run (C).Is_Ok, "singular correlation accepted");
      Assert
        (Lib.Image (Run (C).Value (1).Note) = "",
         "correlated difference has zero uncertainty");
      C (1, 4) := 0.5;
      Named (Run (C), "corr");
      C := [others => [others => -0.9]];
      for I in 1 .. 4 loop
         C (I, I) := 1.0;
      end loop;
      Named (Run (C), "corr");
      Named
        (Osc.Drude
           (Measure (1.0, -0.1),
            Lib.Exact (1.0),
            Lib.Exact (2.0),
            Lib.Exact (1.0)),
         "std_dev");
      Named
        (Osc.Drude
           (Lib.Exact (0.0),
            Lib.Exact (1.0),
            Lib.Exact (2.0),
            Lib.Exact (1.0)),
         "omega");
      declare
         R : constant Osc.Pair_4_Result :=
           Osc.Drude
             (Measure (1.0, 1.0),
              Lib.Exact (1.0),
              Lib.Exact (2.0),
              Lib.Exact (0.0));
         P : constant Lib.Complex_Result := Osc.Drude (1.0, 1.0, -2.0, -1.0);
      begin
         Assert
           (R.Is_Ok
            and then Lib.Image (R.Value (1).Note) = "near_limit: omega",
            "Drude domain warning");
         Assert
           (not P.Is_Ok and then P.Failure.Name = "omega_p",
            "Drude first bad nominal input");
      end;
   end Drude_Edges;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Drude_Edges'Access, "Ada Drude edge cases");
      Register_Routine (T, Reference'Access, "Ada reference agreement");
      Register_Routine
        (T, Exact_Inputs'Access, "Ada covariance and exact inputs");
      Register_Routine (T, Invalid'Access, "Ada invalid inputs");
      Register_Routine (T, Limit'Access, "Ada limit warning");
      Register_Routine (T, Limit_More'Access, "Ada limit warning, more forms");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Suite_Object.Add_Test (Case_Object'Access);
      return Suite_Object'Access;
   end Suite;
end Uncertain_Tests;
