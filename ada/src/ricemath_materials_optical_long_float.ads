pragma SPARK_Mode (Off);
with Ricemath_Materials_Optical;
--  Long_Float constants and arithmetic are outside SPARK proof.

package Ricemath_Materials_Optical_Long_Float is new
  Ricemath_Materials_Optical (Long_Float);
