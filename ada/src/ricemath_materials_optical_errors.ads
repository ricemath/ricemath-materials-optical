package Ricemath_Materials_Optical_Errors
  with SPARK_Mode => On
is
   type Error_Kind is (Invalid_Input, No_Value);
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String
   with
     Pre =>
       Item.Name_Length <= Natural'Last - 17
       and then Item.Reason_Length <= Natural'Last - 17 - Item.Name_Length;
end Ricemath_Materials_Optical_Errors;
