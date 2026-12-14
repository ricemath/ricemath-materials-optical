--  Ports of the libm crate (version 0.2.16) for Float: scalbnf and expf.
--  Origin of expf: FreeBSD e_expf.c, converted to float by Ian Lance Taylor,
--  Cygnus Support. Licence notice of the original code:
--  Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
--  Developed at SunPro, a Sun Microsystems, Inc. business.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.
package Ricemath_Materials_Optical_Libm_F32
  with SPARK_Mode => Off  --  Float arithmetic and bit casts.
is
   function Scalbn (X : Float; N : Integer) return Float;
   --  X * 2**N, as scalbnf of libm.

   function Exp (X : Float) return Float;
   --  e**X, as expf of libm.
end Ricemath_Materials_Optical_Libm_F32;
