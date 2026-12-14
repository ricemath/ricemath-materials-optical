with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Materials_Optical_Libm_F32
  with SPARK_Mode => Off
is
   use Interfaces;

   function To_Bits is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function To_Float is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   Exp_Max : constant := 127;
   Exp_Min : constant := -126;
   Bias    : constant := 127;

   function Power_Of_Two (E : Integer) return Float
   is (To_Float (Unsigned_32 (E + Bias) * 2**23));

   function Scalbn (X : Float; N : Integer) return Float is
      V : Float := X;
      M : Integer := N;
   begin
      if M > Exp_Max then
         V := V * Power_Of_Two (Exp_Max);
         M := M - Exp_Max;
         if M > Exp_Max then
            V := V * Power_Of_Two (Exp_Max);
            M := M - Exp_Max;
            if M > Exp_Max then
               M := Exp_Max;
            end if;
         end if;
      elsif M < Exp_Min then
         declare
            Mul : constant Float :=
              Power_Of_Two (Exp_Min) * Power_Of_Two (24);
            Add : constant Integer := -Exp_Min - 24;
         begin
            V := V * Mul;
            M := M + Add;
            if M < Exp_Min then
               V := V * Mul;
               M := M + Add;
               if M < Exp_Min then
                  M := Exp_Min;
               end if;
            end if;
         end;
      end if;
      return V * Power_Of_Two (M);
   end Scalbn;

   function Exp (X : Float) return Float is
      Half_Table : constant array (0 .. 1) of Float := (0.5, -0.5);
      Ln2_Hi     : constant Float := To_Float (16#3f31_7200#);
      Ln2_Lo     : constant Float := To_Float (16#35bf_be8e#);
      Inv_Ln2    : constant Float := To_Float (16#3fb8_aa3b#);
      P1         : constant Float := To_Float (16#3e2a_aa8f#);
      P2         : constant Float := To_Float (16#bb35_5215#);
      X1p127     : constant Float := To_Float (16#7f00_0000#);
      Hx         : Unsigned_32 := To_Bits (X);
      Sign       : constant Natural := Natural (Shift_Right (Hx, 31));
      V          : Float := X;
      K          : Integer;
      Hi, Lo     : Float;
   begin
      Hx := Hx and 16#7fff_ffff#;
      if Hx >= 16#42ae_ac50# then
         if Hx > 16#7f80_0000# then
            return X;
         end if;
         if Hx >= 16#42b1_7218# and then Sign = 0 then
            return X * X1p127;
         end if;
         if Sign /= 0 and then Hx >= 16#42cf_f1b5# then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3eb1_7218# then
         if Hx > 16#3f85_1592# then
            K := Integer (Float'Truncation (Inv_Ln2 * V + Half_Table (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         declare
            Kf : constant Float := Float (K);
         begin
            Hi := V - Kf * Ln2_Hi;
            Lo := Kf * Ln2_Lo;
         end;
         V := Hi - Lo;
      elsif Hx > 16#3900_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      declare
         Xx : constant Float := V * V;
         C  : constant Float := V - Xx * (P1 + Xx * P2);
         Y  : constant Float := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      begin
         if K = 0 then
            return Y;
         end if;
         return Scalbn (Y, K);
      end;
   end Exp;
end Ricemath_Materials_Optical_Libm_F32;
