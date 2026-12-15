with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Loader is
   package Check is new Checks;
   package FE is new Check.Errors (Formula_Results);
   package CE is new Check.Errors (Count_Results);
   subtype Fault is String (1 .. 32);
   Ok        : constant Fault := [others => ' '];
   function Reason (S : String) return Fault
   is (S & String'(1 .. 32 - S'Length => ' '));
   function White (C : Character) return Boolean
   is (C = ' ' or else C in ASCII.HT .. ASCII.CR);
   White_Set : constant Ada.Strings.Maps.Character_Set :=
     Ada.Strings.Maps.To_Set
       (" " & ASCII.HT & ASCII.LF & ASCII.VT & ASCII.FF & ASCII.CR);
   function Trim (Text : String) return String
   is (Text
         (Positive'Max
            (Text'First,
             Ada.Strings.Fixed.Index (Text, White_Set, Ada.Strings.Outside))
          .. Ada.Strings.Fixed.Index
               (Text, White_Set, Ada.Strings.Outside, Ada.Strings.Backward)));
   function Starts (S, Prefix : String) return Boolean
   is (S'Length >= Prefix'Length
       and then S (S'First .. S'First + Prefix'Length - 1) = Prefix);
   procedure Line (Text : String; Pos : in out Positive; S : out Text_Span);
   procedure Line (Text : String; Pos : in out Positive; S : out Text_Span) is
      Stop : constant Natural :=
        Ada.Strings.Fixed.Index (Text, "" & ASCII.LF, Pos);
   begin
      S := (Pos, (if Stop = 0 then Text'Last else Stop - 1));
      Pos := S.Last + 2;
      if S.Last >= S.First and then Text (S.Last) = ASCII.CR then
         S.Last := S.Last - 1;
      end if;
   end Line;
   function Item
     (Text : String; Formula : Boolean; Kind, Body_Span : out Text_Span)
      return Fault;
   function Item
     (Text : String; Formula : Boolean; Kind, Body_Span : out Text_Span)
      return Fault
   is
      P               : Positive := Text'First;
      S               : Text_Span;
      Found, Selected : Boolean := False;
   begin
      while P <= Text'Last loop
         Line (Text, P, S);
         declare
            Raw      : constant String := Text (S.First .. S.Last);
            T        : constant String := Trim (Raw);
            Boundary : constant Boolean :=
              Raw'Length > 0
              and then not White (Raw (Raw'First))
              and then Raw (Raw'First) /= '-';
         begin
            if not Found then
               Found := Starts (Raw, "DATA:") and then T = "DATA:";
            elsif Boundary or else Starts (T, "- type: ") then
               if Selected then
                  Body_Span.Last := S.First - 1;
                  return Ok;
               elsif Boundary then
                  exit;
               end if;
               declare
                  K : constant String := Trim (T (T'First + 8 .. T'Last));
               begin
                  Selected :=
                    (Formula and then Starts (K, "formula "))
                    or else (not Formula
                             and then K in "tabulated n" | "tabulated nk");
                  if Selected then
                     Kind := (K'First, K'Last);
                     Body_Span := (P, Text'Last);
                  end if;
               end;
            end if;
         end;
      end loop;
      return
        (if Selected
         then Ok
         elsif Found
         then Reason ("missing matching item")
         else Reason ("missing DATA"));
   end Item;
   function Key (Text : String; Name : String; S : out Text_Span) return Fault;
   function Key (Text : String; Name : String; S : out Text_Span) return Fault
   is
      P : Positive := Text'First;
   begin
      while P <= Text'Last loop
         Line (Text, P, S);
         declare
            T : constant String := Trim (Text (S.First .. S.Last));
         begin
            if Starts (T, Name) then
               S := (T'First + Name'Length, T'Last);
               return Ok;
            end if;
         end;
      end loop;
      return Reason ("missing key");
   end Key;
   type Numbers is array (Positive range <>) of Long_Float;
   function Read_Numbers
     (Text : String; V : out Numbers; N : out Natural) return Fault;
   function Read_Numbers
     (Text : String; V : out Numbers; N : out Natural) return Fault
   is
      P : Positive := Text'First;
      A : Positive;
      B : Natural;
   begin
      V := [others => 0.0];
      N := 0;
      loop
         Ada.Strings.Fixed.Find_Token
           (Text, White_Set, P, Ada.Strings.Outside, A, B);
         exit when B = 0;
         if N = V'Length then
            return Reason ("too many numbers");
         end if;
         N := N + 1;
         declare
            W   : constant String := Text (A .. B);
            Low : constant String := Ada.Characters.Handling.To_Lower (W);
         begin
            if Low
               in "nan"
                | "+nan"
                | "-nan"
                | "inf"
                | "+inf"
                | "-inf"
                | "infinity"
                | "+infinity"
                | "-infinity"
            then
               return Reason ("must be finite");
            elsif (for some C of W =>
                     C not in '0' .. '9' | '+' | '-' | '.' | 'e' | 'E')
            then
               return Reason ("bad number");
            end if;
            V (N) := Long_Float'Value (W);
         exception
            when Constraint_Error =>
               return Reason ("bad number");
         end;
         if abs V (N) > Long_Float'Last then
            return Reason ("must be finite");
         end if;
         P := B + 1;
         exit when P > Text'Last;
      end loop;
      return Ok;
   end Read_Numbers;
   function References (Text : String) return Text_Span;
   function References (Text : String) return Text_Span is
      P : Positive := Text'First;
      S : Text_Span;
   begin
      while P <= Text'Last loop
         Line (Text, P, S);
         if Starts (Text (S.First .. S.Last), "REFERENCES:") then
            declare
               T : constant String := Trim (Text (S.First + 11 .. S.Last));
            begin
               if Starts (T, "|") or else Starts (T, ">") then
                  return (1, 0);
               end if;
               if T'Length >= 2
                 and then T (T'First) = '"'
                 and then T (T'Last) = '"'
               then
                  return (T'First + 1, T'Last - 1);
               end if;
               return (T'First, T'Last);
            end;
         end if;
      end loop;
      return (1, 0);
   end References;
   function Parse_Formula (Text : String) return Formula_Result is
      K, B, S : Text_Span;
      E       : Fault := Item (Text, True, K, B);
      V       : Numbers (1 .. 17);
      Limits  : Numbers (1 .. 2);
      N       : Natural;
      Value   : Formula_Entry;
   begin
      if E /= Ok then
         return FE.Invalid ("text", Trim (E));
      end if;
      declare
         Number : constant String := Trim (Text (K.First + 8 .. K.Last));
      begin
         if Number'Length /= 1 or else Number (Number'First) not in '1' .. '9'
         then
            return FE.Invalid ("text", "bad formula number");
         end if;
         Value.Formula := Natural'Value (Number);
      end;
      E := Key (Text (B.First .. B.Last), "wavelength_range:", S);
      if E = Ok then
         E := Read_Numbers (Text (S.First .. S.Last), Limits, N);
      end if;
      if E = Ok
        and then (N /= 2
                  or else Limits (1) <= 0.0
                  or else Limits (2) <= Limits (1))
      then
         E := Reason ("bad wavelength range");
      end if;
      if E /= Ok then
         return FE.Invalid ("text", Trim (E));
      end if;
      E := Key (Text (B.First .. B.Last), "coefficients:", S);
      if E = Ok then
         E := Read_Numbers (Text (S.First .. S.Last), V, N);
      end if;
      if E = Ok and then N = 0 then
         E := Reason ("no coefficients");
      end if;
      if E /= Ok then
         return FE.Invalid ("text", Trim (E));
      end if;
      Value.Range_Um := [Real (Limits (1)), Real (Limits (2))];
      Value.Coefficients := [for X of V => Real (X)];
      Value.Count := N;
      Value.References := References (Text);
      return (True, No_Value, 0, 0, Value);
   end Parse_Formula;
   function Parse_Tabulated
     (Text : String; Output : in out Table_Array) return Count_Result
   is
      K, B, S          : Text_Span;
      E                : Fault := Item (Text, False, K, B);
      P, Start         : Positive;
      Stop             : Natural;
      Indent, Count, N : Natural;
      Previous         : Long_Float := 0.0;
      V                : Numbers (1 .. 3);
   begin
      if E = Ok then
         E := Key (Text (B.First .. B.Last), "data:", S);
      end if;
      if E = Reason ("missing key") then
         E := Reason ("missing data");
      end if;
      if E /= Ok then
         return CE.Invalid ("text", Trim (E));
      end if;
      Stop := B.Last;
      P := B.First;
      loop
         Line (Text, P, B);
         exit when B.Last >= S.Last;
      end loop;
      Indent := Trim (Text (B.First .. B.Last))'First - B.First;
      Start := P;
      for Pass in 1 .. 2 loop
         P := Start;
         Count := 0;
         while P <= Stop loop
            Line (Text, P, B);
            declare
               T : constant String := Trim (Text (B.First .. B.Last));
            begin
               exit when T'Length = 0 or else T'First - B.First <= Indent;
               E := Read_Numbers (T, V, N);
            end;
            if E = Ok
              and then N
                       /= (if Text (K.First .. K.Last) = "tabulated nk"
                           then 3
                           else 2)
            then
               E := Reason ("wrong column count");
            end if;
            if E = Ok and then Count > 0 and then V (1) <= Previous then
               E := Reason ("wavelengths must increase");
            end if;
            if E /= Ok then
               return CE.Invalid ("text", Trim (E));
            end if;
            Previous := V (1);
            if Pass = 2 then
               Output (Output'First + Count) := [for X of V => Real (X)];
            end if;
            Count := Count + 1;
         end loop;
         if Count = 0 then
            return CE.Invalid ("text", "no rows");
         end if;
         if Count > Output'Length then
            return CE.Invalid ("out", "buffer too short");
         end if;
      end loop;
      return (True, No_Value, 0, 0, Count);
   end Parse_Tabulated;
end Ricemath_Materials_Optical.Loader;
