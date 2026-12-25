with Ricemath_Materials_Optical_Errors;

generic
   type Real is digits <>;
   --  Floating constants must round to the selected Real type.
package Ricemath_Materials_Optical with SPARK_Mode => Off is
   Version       : constant String := "0.1.2";
   subtype Error_Kind is Ricemath_Materials_Optical_Errors.Error_Kind;
   subtype Error is Ricemath_Materials_Optical_Errors.Error;
   Invalid_Input : constant Error_Kind :=
     Ricemath_Materials_Optical_Errors.Invalid_Input;
   No_Value      : constant Error_Kind :=
     Ricemath_Materials_Optical_Errors.No_Value;
   function Display (Item : Error) return String
   renames Ricemath_Materials_Optical_Errors.Display;

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 3.141592653589793;
   Pi              : constant Real := Real (Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real :=
     Real'Scaling (1.0, Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   type Complex is record
      Re : Real;
      Im : Real;
   end record;
   type Pair is array (1 .. 2) of Real;
   type Coefficients is array (1 .. 17) of Real;
   --  Borrowed text must outlive each record that refers to it.
   type Text_Access is access constant String;
   type Formula_Entry is record
      Formula      : Natural range 0 .. 255;
      Range_Um     : Pair;
      Coefficients : Ricemath_Materials_Optical.Coefficients;
      Count        : Natural;
      References   : Text_Access;
   end record;

   type Coefficient_Vector is array (Positive range <>) of Long_Float;
   type Coefficient_Access is access constant Coefficient_Vector;
   type Range_64 is array (1 .. 2) of Long_Float;
   type Material is record
      Name         : Text_Access;
      Formula      : Natural range 0 .. 255;
      Coefficients : Coefficient_Access;
      Range_Um     : Range_64;
      References   : Text_Access;
   end record;
   type Material_Access is access constant Material;
   type Material_Array is array (Natural range <>) of Material_Access;

   generic
      type Value_Type is private;
   package Results is
      type Result
        (Is_Ok         : Boolean;
         Kind          : Error_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
      is record
         case Is_Ok is
            when True =>
               Value : Value_Type;

            when False =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Results;
   package Real_Results is new Results (Real);
   subtype Real_Result is Real_Results.Result;
   package Complex_Results is new Results (Complex);
   subtype Complex_Result is Complex_Results.Result;

   --  Measured inputs: a nominal value and a standard deviation in its unit.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   function Exact (Value : Real) return Measured
   is ((Value => Value, Std_Dev => 0.0));
   type Correlation is array (1 .. 2, 1 .. 2) of Real;
   Identity         : constant Correlation := [[1.0, 0.0], [0.0, 1.0]];
   --  Up to four inputs: only the first N rows and columns are used.
   type Correlation_4 is array (1 .. 4, 1 .. 4) of Real;
   Identity_4       : constant Correlation_4 :=
     [[1.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 0.0],
      [0.0, 0.0, 0.0, 1.0]];
   type Gradient_4 is array (1 .. 4) of Real;
   type Measured_4 is array (1 .. 4) of Measured;
   type Note_Kind is (No_Note, Near_Limit, Unavailable);
   type Note is record
      Kind   : Note_Kind := No_Note;
      Length : Natural range 0 .. 64 := 0;
      Text   : String (1 .. 64) := [others => ' '];
   end record;
   function Image (Item : Note) return String
   is (Item.Text (1 .. Item.Length));
   --  One output: Value has the plain result bits; Gradient is d output / d
   --  input in plain argument order.
   type Uncertain_Output is record
      Value    : Real;
      Std_Dev  : Real;
      Gradient : Pair;
      Note     : Ricemath_Materials_Optical.Note;
   end record;
   --  Output of a function with up to four inputs; unused gradient
   --  entries are 0.0.
   type Uncertain_Output_4 is record
      Value    : Real;
      Std_Dev  : Real;
      Gradient : Gradient_4;
      Note     : Ricemath_Materials_Optical.Note;
   end record;
   package Output_4_Results is new Results (Uncertain_Output_4);
   subtype Output_4_Result is Output_4_Results.Result;
   type Output_Pair is array (1 .. 2) of Uncertain_Output;
   package Output_Results is new Results (Uncertain_Output);
   subtype Output_Result is Output_Results.Result;
   package Pair_Results is new Results (Output_Pair);
   subtype Pair_Result is Pair_Results.Result;
   M0_Name          : aliased constant String := "fused_silica";
   M0_References    : aliased constant String :=
     "I. H. Malitson. Interspecimen comparison of the refract"
     & "ive index of fused silica, J. Opt. Soc. Am. 55, 1205-12"
     & "09 (1965)";
   M0_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      0.696_166_3,
      0.068_404_3,
      0.407_942_6,
      0.116_241_4,
      0.897_479_4,
      9.896_161];
   M0               : aliased constant Material :=
     (M0_Name'Access,
      1,
      M0_Coefficients'Access,
      [0.21, 6.7],
      M0_References'Access);
   M1_Name          : aliased constant String := "sapphire_ordinary";
   M1_References    : aliased constant String :=
     "I. H. Malitson and M. J. Dodge. Refractive index and bi"
     & "refringence of synthetic sapphire, J. Opt. Soc. Am. 62,"
     & " 1405 (1972)";
   M1_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      1.431_349_3,
      0.072_663_1,
      0.650_547_13,
      0.119_324_2,
      5.341_402_1,
      18.028_251];
   M1               : aliased constant Material :=
     (M1_Name'Access,
      1,
      M1_Coefficients'Access,
      [0.2, 5.0],
      M1_References'Access);
   M2_Name          : aliased constant String := "sapphire_extraordinary";
   M2_References    : aliased constant String :=
     "I. H. Malitson and M. J. Dodge. Refractive index and bi"
     & "refringence of synthetic sapphire, J. Opt. Soc. Am. 62,"
     & " 1405 (1972)";
   M2_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      1.503_975_9,
      0.074_028_8,
      0.550_691_41,
      0.121_652_9,
      6.592_737_9,
      20.072_248];
   M2               : aliased constant Material :=
     (M2_Name'Access,
      1,
      M2_Coefficients'Access,
      [0.2, 5.0],
      M2_References'Access);
   M3_Name          : aliased constant String := "calcium_fluoride";
   M3_References    : aliased constant String :=
     "I. H. Malitson. A redetermination of some optical prope"
     & "rties of calcium fluoride, Appl. Opt. 2, 1103-1107 (196"
     & "3)";
   M3_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      0.567_588_8,
      0.050_263_605,
      0.471_091_4,
      0.100_390_9,
      3.848_472_3,
      34.649_04];
   M3               : aliased constant Material :=
     (M3_Name'Access,
      1,
      M3_Coefficients'Access,
      [0.23, 9.7],
      M3_References'Access);
   M4_Name          : aliased constant String := "barium_fluoride";
   M4_References    : aliased constant String :=
     "I. H. Malitson. Refractive properties of barium fluorid"
     & "e, J. Opt. Soc. Am. 54, 628-632 (1964)";
   M4_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0, 0.643_356, 0.057_789, 0.506_762, 0.109_68, 3.8261, 46.3864];
   M4               : aliased constant Material :=
     (M4_Name'Access,
      1,
      M4_Coefficients'Access,
      [0.27, 10.3],
      M4_References'Access);
   M5_Name          : aliased constant String := "magnesium_fluoride_ordinary";
   M5_References    : aliased constant String :=
     "M. J. Dodge. Refractive properties of magnesium fluorid"
     & "e, Appl. Opt. 23, 1980-1985 (1984)";
   M5_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      0.487_551_08,
      0.043_384_08,
      0.398_750_31,
      0.094_614_42,
      2.312_035_3,
      23.793_604];
   M5               : aliased constant Material :=
     (M5_Name'Access,
      1,
      M5_Coefficients'Access,
      [0.2, 7.0],
      M5_References'Access);
   M6_Name          : aliased constant String :=
     "magnesium_fluoride_extraordinary";
   M6_References    : aliased constant String :=
     "M. J. Dodge. Refractive properties of magnesium fluorid"
     & "e, Appl. Opt. 23, 1980-1985 (1984)";
   M6_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      0.413_440_23,
      0.036_842_62,
      0.504_974_99,
      0.090_761_62,
      2.490_486_2,
      23.771_995];
   M6               : aliased constant Material :=
     (M6_Name'Access,
      1,
      M6_Coefficients'Access,
      [0.2, 7.0],
      M6_References'Access);
   M7_Name          : aliased constant String := "zinc_selenide";
   M7_References    : aliased constant String :=
     "J. Connolly, B. diBenedetto and R. Donadio. Specificati"
     & "ons of Raytran material, Proc. SPIE 181, 141-144 (1979)";
   M7_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      4.458_137_34,
      0.200_859_853,
      0.467_216_334,
      0.391_371_166,
      2.895_662_9,
      47.136_210_8];
   M7               : aliased constant Material :=
     (M7_Name'Access,
      1,
      M7_Coefficients'Access,
      [0.54, 18.2],
      M7_References'Access);
   M8_Name          : aliased constant String := "silicon";
   M8_References    : aliased constant String :=
     "C. D. Salzberg and J. J. Villa. Infrared refractive ind"
     & "exes of silicon, germanium and modified selenium glass,"
     & " J. Opt. Soc. Am. 47, 244-246 (1957)";
   M8_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0,
      10.668_429_3,
      0.301_516_485,
      0.003_043_474_8,
      1.134_751_15,
      1.541_334_08,
      1104.0];
   M8               : aliased constant Material :=
     (M8_Name'Access,
      1,
      M8_Coefficients'Access,
      [1.36, 11.0],
      M8_References'Access);
   M9_Name          : aliased constant String := "diamond";
   M9_References    : aliased constant String :=
     "F. Peter. Ueber Brechungsindizes und Absorptionskonstan"
     & "ten des Diamanten zwischen 644 und 226 mu, Z. Phys. 15,"
     & " 358-368 (1923)";
   M9_Coefficients  : aliased constant Coefficient_Vector :=
     [0.0, 0.3306, 0.175, 4.3356, 0.106];
   M9               : aliased constant Material :=
     (M9_Name'Access,
      1,
      M9_Coefficients'Access,
      [0.225, 0.644],
      M9_References'Access);
   M10_Name         : aliased constant String := "yttrium_aluminium_garnet";
   M10_References   : aliased constant String :=
     "D. E. Zelmon, D. L. Small and R. Page. Refractive-index"
     & " measurements of undoped yttrium aluminum garnet from 0"
     & ".4 to 5.0 um, Appl. Opt. 37, 4933-4935 (1998)";
   M10_Coefficients : aliased constant Coefficient_Vector :=
     [0.0, 2.282, 0.011_85, 3.276_44, 282.734];
   M10              : aliased constant Material :=
     (M10_Name'Access,
      2,
      M10_Coefficients'Access,
      [0.4, 5.0],
      M10_References'Access);
   M11_Name         : aliased constant String := "air_ciddor";
   M11_References   : aliased constant String :=
     "P. E. Ciddor. Refractive index of air: new equations fo"
     & "r the visible and near infrared, Appl. Opt. 35, 1566-15"
     & "73 (1996)";
   M11_Coefficients : aliased constant Coefficient_Vector :=
     [0.0, 0.057_921_05, 238.0185, 0.001_679_17, 57.362];
   M11              : aliased constant Material :=
     (M11_Name'Access,
      6,
      M11_Coefficients'Access,
      [0.23, 1.69],
      M11_References'Access);
   M12_Name         : aliased constant String := "air_peck_reeder";
   M12_References   : aliased constant String :=
     "E. R. Peck and K. Reeder. Dispersion of air, J. Opt. So"
     & "c. Am. 62, 958-962 (1972)";
   M12_Coefficients : aliased constant Coefficient_Vector :=
     [8.060_51e-5, 0.024_809_9, 132.274, 0.000_174_557, 39.329_57];
   M12              : aliased constant Material :=
     (M12_Name'Access,
      6,
      M12_Coefficients'Access,
      [0.23, 1.69],
      M12_References'Access);
   Materials        : constant Material_Array :=
     [M0'Access,
      M1'Access,
      M2'Access,
      M3'Access,
      M4'Access,
      M5'Access,
      M6'Access,
      M7'Access,
      M8'Access,
      M9'Access,
      M10'Access,
      M11'Access,
      M12'Access];
end Ricemath_Materials_Optical;
