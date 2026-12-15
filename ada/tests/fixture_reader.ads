with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader
  with SPARK_Mode => Off --  Test values include IEEE nonfinite arithmetic.
is
   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");
   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Split
     (Line : String; Separator : Character := ASCII.HT)
      return Field_Vectors.Vector;
   function Parse (Lines : Field_Vectors.Vector) return Table;
   function Read (Path : String) return Table;
   function Column (T : Table; Name : String) return Natural;
   function Is_Absent (Field : String) return Boolean
   is (Field = "-");
   function To_Long_Float (Field : String) return Long_Float;
end Fixture_Reader;
