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
   --  References are bounds to slice from the original Text while it lives.
   package Formula_Results is new Results (Formula_Entry);
   subtype Formula_Result is Formula_Results.Result;
   package Count_Results is new Results (Natural);
   subtype Count_Result is Count_Results.Result;
   type Triple is array (1 .. 3) of Real;
   type Table_Array is array (Positive range <>) of Triple;
   --  Read formula 1..9, positive increasing um range, and 1..17 finite
   --  f64 coefficients converted to Real, padded with zeros.
   --  Invalid_Input names text for missing fields or malformed numbers.
   function Parse_Formula (Text : String) return Formula_Result;
   --  Read [um,n,k] rows; k=0 for n, with f64 values converted to Real.
   --  Validate all finite values and increasing wavelengths before writing.
   --  Invalid_Input names text first, then out for insufficient capacity.
   function Parse_Tabulated
     (Text : String; Output : in out Table_Array) return Count_Result;
end Ricemath_Materials_Optical.Loader;
