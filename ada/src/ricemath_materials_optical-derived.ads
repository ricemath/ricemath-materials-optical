generic
package Ricemath_Materials_Optical.Derived with
    SPARK_Mode => Off --  Derived values use floating arithmetic and FMA.
is
   --  All functions check in signature order. Invalid_Input names the
   --  first bad input. No_Value means a nonfinite result.
   function Group_Index (Lambda, N, Dn_Dlambda : Real) return Real_Result;
   --  n_g = n-lambda dn/dlambda; lambda in um, dn in 1/um.
   --  Invalid_Input: lambda and n positive, dn_dlambda finite; No_Value above.
   function Group_Velocity_Dispersion
     (Lambda, D2n_Dlambda2 : Real) return Real_Result;
   --  beta2 = lambda^3 d2n * 1e9/(2 pi c^2), in ps^2/km.
   --  c=299.792458 um/ps; the factor converts um to km.
   --  Invalid_Input: lambda positive, d2n_dlambda2 finite (1/um^2).
   --  No_Value as stated above.
   function Dispersion_Parameter
     (Lambda, D2n_Dlambda2 : Real) return Real_Result;
   --  D = -(lambda/c) d2n * 1e6, in ps/(nm km).
   --  Lambda is in um, d2n in 1/um^2; c=299.792458 um/ps.
   --  Invalid_Input: lambda positive, d2n_dlambda2 finite; No_Value above.
   function Abbe_Number (N_D, N_F, N_C : Real) return Real_Result;
   --  V = (n_d-1)/(n_f-n_c), dimensionless.
   --  Invalid_Input: indices finite and positive. No_Value also for n_f=n_c.
end Ricemath_Materials_Optical.Derived;
