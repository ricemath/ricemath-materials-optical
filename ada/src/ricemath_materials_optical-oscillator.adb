with Ricemath_Materials_Optical.Checks;

package body Ricemath_Materials_Optical.Oscillator
  with
    SPARK_Mode => Off --  Models use floating arithmetic and logarithms.
is
   package Check is new Checks;
   package Math renames Check.Math;
   function Bad (R : Real_Result) return Complex_Result
   is (False, R.Kind, R.Name_Length, R.Reason_Length, R.Failure);
   function "+" (A, B : Complex) return Complex
   is (A.Re + B.Re, A.Im + B.Im);
   function "-" (A, B : Complex) return Complex
   is (A.Re - B.Re, A.Im - B.Im);
   --  Smith's algorithm: divide by the larger part of Q first.
   function Divide (P, Q : Complex) return Complex;
   function Divide (P, Q : Complex) return Complex is
      R, D : Real;
   begin
      if abs Q.Re >= abs Q.Im then
         R := Q.Im / Q.Re;
         D := Q.Re + Q.Im * R;
         return ((P.Re + P.Im * R) / D, (P.Im - P.Re * R) / D);
      end if;
      R := Q.Re / Q.Im;
      D := Q.Re * R + Q.Im;
      return ((P.Re * R + P.Im) / D, (P.Im * R - P.Re) / D);
   end Divide;
   function Drude_Lorentz
     (Omega       : Real;
      Omega_P     : Real;
      F0          : Real;
      Gamma0      : Real;
      Oscillators : Oscillator_Array) return Complex_Result
   is
      R1     : constant Real_Result :=
        Check.Validate ("omega", Omega, Check.P);
      R2     : constant Real_Result :=
        Check.Validate ("omega_p", Omega_P, Check.N);
      R3     : constant Real_Result := Check.Validate ("f0", F0, Check.N);
      R4     : constant Real_Result :=
        Check.Validate ("gamma0", Gamma0, Check.N);
      Eps    : Complex;
      P2     : constant Real := Omega_P * Omega_P;
      Q      : Complex;
   begin
      if not R1.Is_Ok then
         return Bad (R1);
      elsif not R2.Is_Ok then
         return Bad (R2);
      elsif not R3.Is_Ok then
         return Bad (R3);
      elsif not R4.Is_Ok then
         return Bad (R4);
      end if;
      if not (for all O of Oscillators =>
                Math.Is_Finite (O (1))
                and then Math.Is_Finite (O (2))
                and then O (2) >= 0.0
                and then Math.Is_Finite (O (3))
                and then O (3) >= 0.0)
      then
         return Bad (Check.Invalid ("oscillators"));
      end if;
      Eps :=
        (One, 0.0)
        - Divide
            (((F0 * (Omega_P / Omega)) * Omega_P, 0.0), (Omega, Gamma0));
      for O of Oscillators loop
         Q := ((O (2) - Omega) * (O (2) + Omega), -(Omega * O (3)));
         if abs Q.Re <= 0.0 and then abs Q.Im <= 0.0 then
            return
              Check.Complex_Errors.Fail
                ("the frequency is at an undamped resonance");
         end if;
         Eps := Eps + Divide ((O (1) * P2, 0.0), Q);
      end loop;
      return Check.Finish (Eps);
   exception
      when Constraint_Error =>
         return Check.Complex_Errors.Fail;
   end Drude_Lorentz;
   function Tauc_Integral (E, G, C, Den : Real) return Real;
   function Tauc_Integral (E, G, C, Den : Real) return Real is
      Four      : constant Real := Two * Two;
      Alpha     : constant Real := Math.Sqrt ((Two - C) * (Two + C));
      H         : constant Real := C * C - Two;
      Qp        : constant Real := G * G + Alpha * G + One;
      Qm        : constant Real :=
        (G - One) * (G - One) + C * C / (Two + Alpha) * G;
      Angle     : constant Real :=
        Two
        / C
        * (Math.Atan2 (C, Two * G + Alpha) + Math.Atan2 (C, Two * G - Alpha));
      Log_Ratio : constant Real := Math.Ln (Qp) - Math.Ln (Qm);
      I0        : constant Real := (Angle - Log_Ratio / Alpha) / Four;
      I2        : constant Real := (Angle + Log_Ratio / Alpha) / Four;
      I1        : constant Real :=
        Math.Atan2 (Alpha * C, Two * G * G + H) / (Alpha * C);
      U         : constant Real := -Two * G / Den;
      V         : constant Real := (E * E + G * G) / Den;
      Minus     : constant Real := E - G;
      Plus      : constant Real := E + G;
      Edge      : constant Real :=
        (if abs Minus <= 0.0
         then 0.0
         else Minus * Minus * Math.Ln (abs Minus));
      Logs      : constant Real :=
        (Plus * Plus * Math.Ln (Plus) - Edge) / (Two * E * Den)
        - G / (Two * Den) * (Math.Ln (Qp) + Math.Ln (Qm));
   begin
      return
        Logs
        - V * I2
        - U * (E * E + H * Half) * I1
        + (One - V * (E * E + H)) * I0;
   end Tauc_Integral;
   function Tauc_Lorentz
     (Energy, Eps_Inf, A, E0, C, Eg : Real) return Complex_Result
   is
      R1 : constant Real_Result := Check.Validate ("energy", Energy, Check.P);
      R2 : constant Real_Result :=
        Check.Validate ("eps_inf", Eps_Inf, Check.F);
      R3 : constant Real_Result := Check.Validate ("a", A, Check.N);
      R4 : constant Real_Result := Check.Validate ("e0", E0, Check.P);
      R5 : constant Real_Result := Check.Validate ("c", C, Check.P);
      R6 : constant Real_Result := Check.Validate ("eg", Eg, Check.N);
   begin
      if not R1.Is_Ok then
         return Bad (R1);
      elsif not R2.Is_Ok then
         return Bad (R2);
      elsif not R3.Is_Ok then
         return Bad (R3);
      elsif not R4.Is_Ok then
         return Bad (R4);
      elsif not R5.Is_Ok then
         return Bad (R5);
      elsif not R6.Is_Ok then
         return Bad (R6);
      end if;
      if C * Half >= E0 then
         return
           Bad
             (Check.Real_Errors.Invalid ("c", "must be less than twice e0"));
      elsif abs A <= 0.0 then
         return (True, No_Value, 0, 0, (Eps_Inf, 0.0));
      end if;
      declare
         E, G, Width, Strength, Delta_E, Den, Re, Im : Real;
      begin
         E := Energy / E0;
         G := Eg / E0;
         Width := C / E0;
         Strength := (A / E0) * Width;
         Delta_E := ((E0 - Energy) / E0) * ((E0 + Energy) / E0);
         Den := Delta_E * Delta_E + Width * Width * E * E;
         Re :=
           Eps_Inf
           + Two / Pi * Strength * Tauc_Integral (E, G, Width, Den);
         Im :=
           (if Energy > Eg
            then
              Strength
              * ((Energy - Eg) / E0)
              * ((Energy - Eg) / E0)
              / (Den * E)
            else 0.0);
         return Check.Finish ((Re, Im));
      end;
   exception
      when Constraint_Error =>
         return Check.Complex_Errors.Fail;
   end Tauc_Lorentz;
end Ricemath_Materials_Optical.Oscillator;
