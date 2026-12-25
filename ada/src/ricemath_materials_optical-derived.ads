generic
package Ricemath_Materials_Optical.Derived with
    SPARK_Mode => Off --  Derived values use floating arithmetic and FMA.
is
   --  Invalid_Input names the first bad input in signature order. All inputs
   --  are finite; lambda and indices are positive. No_Value: nonfinite result.
   function Group_Index (Lambda, N, Dn_Dlambda : Real) return Real_Result;
   --  n_g = n-lambda dn/dlambda; lambda in um, dn in 1/um.
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Real) return Real_Result;
   --  beta2 = lambda^3 d2n * 1e9/(2 pi c^2), in ps^2/km.
   --  Lambda in um, d2n in 1/um^2; c=299.792458 um/ps.
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Real) return Real_Result;
   --  D = -(lambda/c) d2n * 1e6, in ps/(nm km).
   --  Lambda is in um, d2n in 1/um^2; c=299.792458 um/ps.
   function Abbe_Number (N_D, N_F, N_C : Real) return Real_Result;
   --  V = (n_d-1)/(n_f-n_c), dimensionless. No_Value also for n_f=n_c.
   --  Measured overloads in plain argument order, with an optional
   --  correlation (default identity). Value has the plain result bits. An
   --  invalid Std_Dev or Corr gives Invalid_Input naming std_dev or corr. A
   --  lambda whose 2-sigma interval reaches 0 gives a Near_Limit note.
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Measured; Corr : Correlation := Identity)
      return Output_Result;
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Measured; Corr : Correlation := Identity)
      return Output_Result;
   --  Three-input overloads: the correlation has up to 4 x 4 entries and
   --  only the first 3 x 3 are read. A lambda or index whose 2-sigma
   --  interval reaches 0 gives a Near_Limit note naming the first such input.
   function Group_Index
     (Lambda, N, Dn_Dlambda : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result;
   function Abbe_Number
     (N_D, N_F, N_C : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result;
   function Conrady
     (Lambda, A, B, C : Measured; Corr : Correlation_4 := Identity_4)
      return Output_4_Result;
   --  Conrady n=a+b/lambda+c/lambda^3.5 with four inputs; lambda in um. A
   --  lambda whose 2-sigma interval reaches 0 gives a Near_Limit note.
end Ricemath_Materials_Optical.Derived;
