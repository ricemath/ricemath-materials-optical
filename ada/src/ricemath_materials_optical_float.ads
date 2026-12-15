pragma SPARK_Mode (Off);
with Ricemath_Materials_Optical;
--  Float constants and arithmetic are outside SPARK proof.

package Ricemath_Materials_Optical_Float is new
  Ricemath_Materials_Optical (Float);
