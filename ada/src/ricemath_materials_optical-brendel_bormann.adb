with Ricemath_Materials_Optical_Math;

package body Ricemath_Materials_Optical.Brendel_Bormann
  with SPARK_Mode => Off --  Floating arithmetic and math functions.
is
   package Math is new Ricemath_Materials_Optical_Math (Real);

   Two_Fifths : constant Long_Float := 0.2;
   Shift_64   : constant Long_Float := 1.5;
   Radius_64  : constant Long_Float := 12.0;

   type Rule is (Positive_Rule, Non_Negative_Rule, Finite_Rule);

   function Invalid (Name : String; R : Rule) return Complex_Result;
   function No_Finite_Value return Complex_Result;
   function "/" (P, Q : Complex) return Complex;
   function Laplace_Fraction (Z : Complex) return Complex;
   function Term (Omega, Omega_P : Real; Row : Oscillator) return Complex;

   function Holds (V : Real; R : Rule) return Boolean
   is (Math.Is_Finite (V)
       and then (case R is
                   when Positive_Rule     => V > Zero,
                   when Non_Negative_Rule => V >= Zero,
                   when Finite_Rule       => True));

   function Reason (R : Rule) return String
   is (case R is
         when Positive_Rule     => "must be finite and greater than 0",
         when Non_Negative_Rule => "must be finite and not negative",
         when Finite_Rule       => "must be finite");

   function Invalid (Name : String; R : Rule) return Complex_Result is
      Text : constant String := Reason (R);
   begin
      return
        (Is_Ok         => False,
         Kind          => Invalid_Input,
         Name_Length   => Name'Length,
         Reason_Length => Text'Length,
         Failure       =>
           (Kind          => Invalid_Input,
            Name_Length   => Name'Length,
            Reason_Length => Text'Length,
            Reason        => Text,
            Name          => Name));
   end Invalid;

   function No_Finite_Value return Complex_Result is
      Text : constant String := "the result is not a finite value of the type";
   begin
      return
        (Is_Ok         => False,
         Kind          => No_Value,
         Name_Length   => 0,
         Reason_Length => Text'Length,
         Failure       =>
           (Kind          => No_Value,
            Name_Length   => 0,
            Reason_Length => Text'Length,
            Reason        => Text));
   end No_Finite_Value;

   function Make (Re, Im : Real) return Complex
   is (Re => Re, Im => Im);

   function "+" (A, B : Complex) return Complex
   is (Make (A.Re + B.Re, A.Im + B.Im));

   function "-" (A, B : Complex) return Complex
   is (Make (A.Re - B.Re, A.Im - B.Im));

   function "*" (A, B : Complex) return Complex
   is (Make (A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));

   --  Smith's algorithm: divide by the larger part of Q first.
   function "/" (P, Q : Complex) return Complex is
      R, D : Real;
   begin
      if abs Q.Re >= abs Q.Im then
         R := Q.Im / Q.Re;
         D := Q.Re + Q.Im * R;
         return Make ((P.Re + P.Im * R) / D, (P.Im - P.Re * R) / D);
      end if;
      R := Q.Re / Q.Im;
      D := Q.Re * R + Q.Im;
      return Make ((P.Re * R + P.Im) / D, (P.Im * R - P.Re) / D);
   end "/";

   function Conj (A : Complex) return Complex
   is (Make (A.Re, -A.Im));

   function Scale (A : Complex; S : Real) return Complex
   is (Make (A.Re * S, A.Im * S));

   function Modulus (A : Complex) return Real
   is (Math.Hypot (A.Re, A.Im));

   function Laplace_Fraction (Z : Complex) return Complex is
      Tail : Complex := Make (Zero, Zero);
   begin
      for N in reverse 1 .. 24 loop
         Tail :=
           Make (Math.From_F64 (Long_Float (N)) * Half, Zero) / (Z - Tail);
      end loop;
      return Make (Zero, One / Math.Sqrt (Pi)) / (Z - Tail);
   end Laplace_Fraction;

   function Faddeeva (Z : Complex) return Complex is
      Shift : constant Real := Math.From_F64 (Shift_64);
      Step  : constant Real := Math.From_F64 (Two_Fifths);
      Base  : constant Complex := Make (Z.Re, Z.Im + Shift);
      Sum   : Complex := Make (Math.Exp (Shift * Shift), Zero) / Base;
   begin
      if abs Z.Re <= Zero and then abs Z.Im <= Zero then
         return Make (One, Zero);
      end if;
      if Modulus (Z) > Math.From_F64 (Radius_64) then
         return Laplace_Fraction (Z);
      end if;
      for N in 1 .. 50 loop
         declare
            T      : constant Real := Math.From_F64 (Long_Float (N)) * Step;
            Weight : constant Real := Math.Exp (Shift * Shift - T * T);
            Phase  : constant Real := Two * T * Shift;
            Num    : constant Complex :=
              Make (Weight * Math.Cos (Phase), Weight * Math.Sin (Phase));
         begin
            Sum :=
              Sum
              + Num / (Base - Make (T, Zero))
              + Conj (Num) / (Base + Make (T, Zero));
         end;
      end loop;
      return Scale (Make (-Sum.Im, Sum.Re), Step / Pi);
   end Faddeeva;

   function Term (Omega, Omega_P : Real; Row : Oscillator) return Complex is
      F      : constant Real := Row (1);
      Real_2 : constant Real := Omega * Omega;
      Imag   : constant Real := Omega * Row (3);
      --  The real part of omega^2 + i omega g is positive: this root form
      --  avoids subtracting nearly equal values when damping is small.
      Ar     : constant Real :=
        Math.Sqrt (Math.Hypot (Real_2, Imag) * Half + Real_2 * Half);
      A      : constant Complex := Make (Ar, Imag / (Two * Ar));
      Width  : constant Real := Math.Sqrt (Two) * Row (4);
      Minus  : constant Complex :=
        Make ((A.Re - Row (2)) / Width, A.Im / Width);
      Plus   : constant Complex :=
        Make ((A.Re + Row (2)) / Width, A.Im / Width);
      Prefix : constant Complex :=
        Make (Zero, Math.Sqrt (Pi) * F * Omega_P * Omega_P / (Two * Width))
        / A;
   begin
      return Prefix * (Faddeeva (Minus) + Faddeeva (Plus));
   end Term;

   function Evaluate
     (Omega       : Real;
      Omega_P     : Real;
      F0          : Real;
      Gamma0      : Real;
      Oscillators : Oscillator_Array) return Complex_Result
   is
      Eps : Complex := Make (One, Zero);
   begin
      if not Holds (Omega, Positive_Rule) then
         return Invalid ("omega", Positive_Rule);
      elsif not Holds (Omega_P, Non_Negative_Rule) then
         return Invalid ("omega_p", Non_Negative_Rule);
      elsif not Holds (F0, Non_Negative_Rule) then
         return Invalid ("f0", Non_Negative_Rule);
      elsif not Holds (Gamma0, Non_Negative_Rule) then
         return Invalid ("gamma0", Non_Negative_Rule);
      end if;
      for Row of Oscillators loop
         for Column in Row'Range loop
            declare
               Kind : constant Rule :=
                 (case Column is
                    when 1      => Finite_Rule,
                    when 2 | 3  => Non_Negative_Rule,
                    when others => Positive_Rule);
            begin
               if not Holds (Row (Column), Kind) then
                  return Invalid ("oscillators", Kind);
               end if;
            end;
         end loop;
      end loop;
      if F0 > Zero and then Omega_P > Zero then
         Eps :=
           Eps
           - Make (F0 * Omega_P * Omega_P, Zero)
             / Make (Omega * Omega, Omega * Gamma0);
      end if;
      for Row of Oscillators loop
         if not (abs Row (1) <= Zero or else abs Omega_P <= Zero) then
            Eps := Eps + Term (Omega, Omega_P, Row);
         end if;
      end loop;
      if not Math.Is_Finite (Eps.Re) or else not Math.Is_Finite (Eps.Im) then
         return No_Finite_Value;
      end if;
      return
        (Is_Ok         => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Value         => Eps);
   end Evaluate;
end Ricemath_Materials_Optical.Brendel_Bormann;
