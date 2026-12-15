with Ada.Characters.Handling;
with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Loader is
   package Check is new Checks;
   package FE is new Check.Errors (Formula_Results);
   package CE is new Check.Errors (Count_Results);
   type Fault is
     (Ok,
      Missing_Data,
      Missing_Item,
      Bad_Formula,
      Missing_Key,
      Too_Many,
      Bad_Number,
      Not_Finite,
      Bad_Range,
      No_Coefficients,
      Missing_Rows,
      Wrong_Columns,
      Not_Increasing,
      No_Rows);
   function Message (E : Fault) return String
   is (case E is
         when Ok              => "",
         when Missing_Data    => "missing DATA",
         when Missing_Item    => "missing matching item",
         when Bad_Formula     => "bad formula number",
         when Missing_Key     => "missing key",
         when Too_Many        => "too many numbers",
         when Bad_Number      => "bad number",
         when Not_Finite      => "must be finite",
         when Bad_Range       => "bad wavelength range",
         when No_Coefficients => "no coefficients",
         when Missing_Rows    => "missing data",
         when Wrong_Columns   => "wrong column count",
         when Not_Increasing  => "wavelengths must increase",
         when No_Rows         => "no rows");
   function White (C : Character) return Boolean
   is (C = ' ' or else C in ASCII.HT .. ASCII.CR);
   function Trim (Text : String) return String;
   function Trim (Text : String) return String is
      A : Positive := Text'First;
      B : Natural := Text'Last;
   begin
      while A <= B and then White (Text (A)) loop
         A := A + 1;
      end loop;
      while B >= A and then White (Text (B)) loop
         B := B - 1;
      end loop;
      return Text (A .. B);
   end Trim;
   function Starts (S, Prefix : String) return Boolean
   is (S'Length >= Prefix'Length
       and then S (S'First .. S'First + Prefix'Length - 1) = Prefix);
   procedure Line (Text : String; Pos : in out Positive; S : out Text_Span);
   procedure Line (Text : String; Pos : in out Positive; S : out Text_Span) is
   begin
      S.First := Pos;
      while Pos <= Text'Last and then Text (Pos) /= ASCII.LF loop
         Pos := Pos + 1;
      end loop;
      S.Last := Pos - 1;
      if S.Last >= S.First and then Text (S.Last) = ASCII.CR then
         S.Last := S.Last - 1;
      end if;
      Pos := Pos + 1;
   end Line;
   function Item
     (Text      : String;
      Formula   : Boolean;
      Kind      : out Text_Span;
      Body_Span : out Text_Span) return Fault;
   function Item
     (Text      : String;
      Formula   : Boolean;
      Kind      : out Text_Span;
      Body_Span : out Text_Span) return Fault
   is
      P     : Positive := Text'First;
      S     : Text_Span;
      Found : Boolean := False;
   begin
      while P <= Text'Last loop
         Line (Text, P, S);
         declare
            Raw : constant String := Text (S.First .. S.Last);
            T   : constant String := Trim (Raw);
         begin
            if not Found then
               Found := Starts (Raw, "DATA:") and then T = "DATA:";
            elsif Raw'Length > 0
              and then not White (Raw (Raw'First))
              and then Raw (Raw'First) /= '-'
            then
               exit;
            elsif Starts (T, "- type: ") then
               declare
                  K : constant String := Trim (T (T'First + 8 .. T'Last));
               begin
                  if (Formula and then Starts (K, "formula "))
                    or else (not Formula
                             and then K in "tabulated n" | "tabulated nk")
                  then
                     Kind := (K'First, K'Last);
                     Body_Span.First := P;
                     Body_Span.Last := Text'Last;
                     while P <= Text'Last loop
                        Line (Text, P, S);
                        if Starts (Trim (Text (S.First .. S.Last)), "- type: ")
                          or else (S.Last >= S.First
                                   and then not White (Text (S.First))
                                   and then Text (S.First) /= '-')
                        then
                           Body_Span.Last := S.First - 1;
                           exit;
                        end if;
                     end loop;
                     return Ok;
                  end if;
               end;
            end if;
         end;
      end loop;
      return (if Found then Missing_Item else Missing_Data);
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
      return Missing_Key;
   end Key;
   type Numbers is array (Positive range <>) of Long_Float;
   function Read_Numbers
     (Text : String; V : out Numbers; N : out Natural) return Fault;
   function Read_Numbers
     (Text : String; V : out Numbers; N : out Natural) return Fault
   is
      P : Positive := Text'First;
      A : Positive;
   begin
      V := [others => 0.0];
      N := 0;
      while P <= Text'Last loop
         if White (Text (P)) then
            P := P + 1;
         else
            A := P;
            while P <= Text'Last and then not White (Text (P)) loop
               P := P + 1;
            end loop;
            if N = V'Length then
               return Too_Many;
            end if;
            N := N + 1;
            declare
               W   : constant String := Text (A .. P - 1);
               Low : constant String := Ada.Characters.Handling.To_Lower (W);
            begin
               if Low
                  in "nan"
                   | "inf"
                   | "+inf"
                   | "-inf"
                   | "infinity"
                   | "+infinity"
                   | "-infinity"
               then
                  return Not_Finite;
               end if;
               if (for some C of W =>
                     C not in '0' .. '9' | '+' | '-' | '.' | 'e' | 'E')
               then
                  return Bad_Number;
               end if;
               V (N) := Long_Float'Value (W);
            exception
               when Constraint_Error =>
                  return Bad_Number;
            end;
            if V (N) < -Long_Float'Last or else V (N) > Long_Float'Last then
               return Not_Finite;
            end if;
         end if;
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
      K, B, S     : Text_Span;
      E           : Fault := Item (Text, True, K, B);
      V           : Numbers (1 .. 17);
      Limits      : Numbers (1 .. 2);
      N           : Natural;
      Entry_Value : Formula_Entry;
   begin
      if E /= Ok then
         return FE.Invalid ("text", Message (E));
      end if;
      declare
         Number : constant String := Trim (Text (K.First + 8 .. K.Last));
      begin
         if Number'Length /= 1 or else Number (Number'First) not in '1' .. '9'
         then
            return FE.Invalid ("text", Message (Bad_Formula));
         end if;
         Entry_Value.Formula := Natural'Value (Number);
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
         E := Bad_Range;
      end if;
      if E /= Ok then
         return FE.Invalid ("text", Message (E));
      end if;
      E := Key (Text (B.First .. B.Last), "coefficients:", S);
      if E = Ok then
         E := Read_Numbers (Text (S.First .. S.Last), V, N);
      end if;
      if E = Ok and then N = 0 then
         E := No_Coefficients;
      end if;
      if E /= Ok then
         return FE.Invalid ("text", Message (E));
      end if;
      Entry_Value.Range_Um := [Real (Limits (1)), Real (Limits (2))];
      Entry_Value.Coefficients := [for X of V => Real (X)];
      Entry_Value.Count := N;
      Entry_Value.References := References (Text);
      return (True, No_Value, 0, 0, Entry_Value);
   end Parse_Formula;
   function Parse_Tabulated
     (Text : String; Output : in out Table_Array) return Count_Result
   is
      K, B, S          : Text_Span;
      E                : Fault := Item (Text, False, K, B);
      P, Start         : Positive;
      Stop : Natural;
      Indent, Count, N : Natural;
      Previous         : Long_Float := 0.0;
      V                : Numbers (1 .. 3);
   begin
      if E = Ok then
         E := Key (Text (B.First .. B.Last), "data:", S);
      end if;
      if E = Missing_Key then
         E := Missing_Rows;
      end if;
      if E /= Ok then
         return CE.Invalid ("text", Message (E));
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
               E := Wrong_Columns;
            end if;
            if E = Ok and then Count > 0 and then V (1) <= Previous then
               E := Not_Increasing;
            end if;
            if E /= Ok then
               return CE.Invalid ("text", Message (E));
            end if;
            Previous := V (1);
            if Pass = 2 then
               Output (Output'First + Count) := [for X of V => Real (X)];
            end if;
            Count := Count + 1;
         end loop;
         if Count = 0 then
            return CE.Invalid ("text", Message (No_Rows));
         end if;
         if Count > Output'Length then
            return CE.Invalid ("out", "buffer too short");
         end if;
      end loop;
      return (True, No_Value, 0, 0, Count);
   end Parse_Tabulated;
end Ricemath_Materials_Optical.Loader;
