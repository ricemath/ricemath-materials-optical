with Ricemath_Materials_Optical_Math;

private generic
package Ricemath_Materials_Optical.Checks with
    SPARK_Mode => Off --  Checks use IEEE floating arithmetic.
is
   package Math is new Ricemath_Materials_Optical_Math (Real);
   Not_Finite : constant String :=
     "the result is not a finite value of the type";
   function Invalid
     (Name : String; Positive_Only : Boolean := False) return Real_Result
   is (False,
       Invalid_Input,
       Name'Length,
       (if Positive_Only then 33 else 14),
       (Invalid_Input,
        Name'Length,
        (if Positive_Only then 33 else 14),
        (if Positive_Only
         then "must be finite and greater than 0"
         else "must be finite"),
        Name));
   function Fail (Text : String := Not_Finite) return Real_Result
   is (False, No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text));
   function Success (V : Real) return Real_Result
   is (True, No_Value, 0, 0, V);
   function Finish (V : Real) return Real_Result
   is (if Math.Is_Finite (V) then Success (V) else Fail);
   function Positive (V : Real) return Boolean
   is (Math.Is_Finite (V) and then V > 0.0);
end Ricemath_Materials_Optical.Checks;
