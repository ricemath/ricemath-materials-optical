generic
package Ricemath_Materials_Optical.Loader with
    SPARK_Mode => Off --  The reader converts decimal floating values.
is
   type Text_Span is record
      First : Positive := 1;
      Last  : Natural := 0;
   end record;
   type Formula_Entry is record
      Formula      : Natural range 1 .. 9;
      Range_Um     : Pair;
      Coefficients : Ricemath_Materials_Optical.Coefficients;
      Count        : Natural;
      References   : Text_Span;
   end record;
   --  References are bounds in the original input, not allocated text.
   --  Slice Text(References.First .. References.Last) while Text is alive.
   package Formula_Results is new Results (Formula_Entry);
   subtype Formula_Result is Formula_Results.Result;
   package Count_Results is new Results (Natural);
   subtype Count_Result is Count_Results.Result;
   type Triple is array (1 .. 3) of Real;
   type Table_Array is array (Positive range <>) of Triple;
   function Parse_Formula (Text : String) return Formula_Result;
   --  First formula 1..9; range in um, finite f64 coefficients then Real.
   --  Invalid_Input names text for missing or malformed fields.
   function Parse_Tabulated
     (Text : String; Output : in out Table_Array) return Count_Result;
   --  First n/nk table: [wavelength in um,n,k], k=0 for n.
   --  Validate finite f64 numbers and increasing wavelengths before writing.
   --  Invalid_Input names text first, then out for insufficient capacity.
end Ricemath_Materials_Optical.Loader;
