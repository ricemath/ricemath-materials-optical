with Ricemath_Materials_Optical_Math;

private generic
package Ricemath_Materials_Optical.Checks with
    SPARK_Mode => Off --  Checks use IEEE floating arithmetic.
is
   package Math is new Ricemath_Materials_Optical_Math (Real);
   Not_Finite : constant String :=
     "the result is not a finite value of the type";
   generic
      with package Output is new Results (<>);
   package Errors is
      function Invalid (Name, Text : String) return Output.Result
      is (False,
          Invalid_Input,
          Name'Length,
          Text'Length,
          (Invalid_Input, Name'Length, Text'Length, Text, Name));
      function Fail (Text : String := Not_Finite) return Output.Result
      is (False, No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text));
   end Errors;
   package Real_Errors is new Errors (Real_Results);
   function Invalid
     (Name : String; Positive_Only : Boolean := False) return Real_Result
   is (Real_Errors.Invalid
         (Name,
          (if Positive_Only
           then "must be finite and greater than 0"
           else "must be finite")));
   function Fail (Text : String := Not_Finite) return Real_Result
   renames Real_Errors.Fail;
   function Success (V : Real) return Real_Result
   is (True, No_Value, 0, 0, V);
   function Finish (V : Real) return Real_Result
   is (if Math.Is_Finite (V) then Success (V) else Fail);
   type Rule is (P, N, F);
   function Validate (Name : String; V : Real; R : Rule) return Real_Result
   is (if Math.Is_Finite (V)
         and then (case R is
                     when P => V > 0.0,
                     when N => V >= 0.0,
                     when F => True)
       then Success (V)
       else
         Real_Errors.Invalid
           (Name,
            (case R is
               when P => "must be finite and greater than 0",
               when N => "must be finite and not negative",
               when F => "must be finite")));
   package Complex_Errors is new Errors (Complex_Results);
   function Finish (V : Complex) return Complex_Result
   is (if Math.Is_Finite (V.Re) and then Math.Is_Finite (V.Im)
       then (True, No_Value, 0, 0, V)
       else Complex_Errors.Fail);
   function Positive (V : Real) return Boolean
   is (Math.Is_Finite (V) and then V > 0.0);
end Ricemath_Materials_Optical.Checks;
