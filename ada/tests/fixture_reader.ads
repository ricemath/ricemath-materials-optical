with Ada.Containers.Indefinite_Vectors;

--  Test code: reader for the .tsv files of tests/fixtures/.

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
   --  The message names the line, as "fixture line N: invalid field count".

   function Split (Line : String) return Field_Vectors.Vector;
   --  Split a line at the tab characters. An empty field stays empty.

   function Parse (Lines : Field_Vectors.Vector) return Table;
   --  Skip comment lines (first character #); the first other non-empty line
   --  holds the column names. Raise Fixture_Error for a bad row.

   function Read (Path : String) return Table;

   function Column (T : Table; Name : String) return Natural;
   --  The index of Name, or 0 if absent.

   function Is_Absent (Field : String) return Boolean;
   --  A dash denotes an absent value.

   function To_Long_Float (Field : String) return Long_Float;
   --  Parse a float field: decimal text, NaN, inf, -inf, +inf, as in Rust.
   --  Raise Fixture_Error for text that is not a number.
end Fixture_Reader;
