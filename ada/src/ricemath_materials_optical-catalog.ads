generic
   --  The evaluator of the refractiveindex.info formulas, in f64: formula
   --  number, coefficients C1 .. Cn, lambda in um. Rust rounds once to Real.
   with package F64 is new Results (Long_Float);
   with
     function Evaluate
       (Formula : Natural; C : Coefficient_Vector; Lambda : Long_Float)
        return F64.Result;
package Ricemath_Materials_Optical.Catalog with
    SPARK_Mode => Off --  Range tests use floating comparisons.
is
   --  The 13 records are the constants Materials of the parent package.
   --  Material_At: the record at Index (0 .. 12), or null past the end.
   function Material_At (Index : Natural) return Material_Access;
   --  Find: the record with exactly this name (case and spaces count), or
   --  null.
   function Find (Name : String) return Material_Access;
   --  Invalid_Input names lambda_um (not finite or outside Range_Um, no
   --  extrapolation), then coefficients (more than 17); the errors of
   --  Evaluate are returned unchanged. n is dimensionless, lambda in um.
   function Refractive_Index
     (Item : Material; Lambda_Um : Real) return Real_Result;
end Ricemath_Materials_Optical.Catalog;
