with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Characters.Handling;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Parse (Lines : Field_Vectors.Vector) return Table is
      Result : Table;
      Have   : Boolean := False;
   begin
      for N in Lines.First_Index .. Lines.Last_Index loop
         declare
            Line : constant String := Lines (N);
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have and then Line'Length > 0 then
               Result.Columns := Split (Line);
               Have := True;
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Line);
               begin
                  if not Have or else Fields.Length /= Result.Columns.Length
                  then
                     raise Fixture_Error
                       with
                         "fixture line"
                         & Natural'Image (N)
                         & ": invalid field count";
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      if not Have then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File  : Ada.Text_IO.File_Type;
      Lines : Field_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'Last) = ASCII.CR then
               Lines.Append (Line (Line'First .. Line'Last - 1));
            else
               Lines.Append (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Lines);
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Is_Absent (Field : String) return Boolean
   is (Field = "-");

   function To_Long_Float (Field : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if Lower = "nan" then
         return From_Bits (16#7ff8_0000_0000_0000#);
      elsif Lower = "inf"
        or else Lower = "+inf"
        or else Lower = "infinity"
        or else Lower = "+infinity"
      then
         return From_Bits (16#7ff0_0000_0000_0000#);
      elsif Lower = "-inf" or else Lower = "-infinity" then
         return From_Bits (16#fff0_0000_0000_0000#);
      end if;
      return
        Long_Float'Value (Ada.Strings.Fixed.Trim (Field, Ada.Strings.Both));
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Field;
   end To_Long_Float;
end Fixture_Reader;
