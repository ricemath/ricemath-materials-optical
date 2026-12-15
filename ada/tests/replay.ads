--  Test code: the comparison rules of tests/common/mod.rs.

package Replay
  with SPARK_Mode => Off --  Test values include IEEE nonfinite arithmetic.
is
   function Bound (K, Epsilon, Scale, Tiny : Long_Float) return Long_Float;
   --  K * (Epsilon * Scale + Tiny).

   function Within (Err, Limit : Long_Float) return Boolean;
   --  Err <= Limit, false for NaN.

   function Route_O
     (Got, Oracle, K, Epsilon, Scale, Tiny : Long_Float) return Boolean;
   --  |Got - Oracle| <= Bound.

   function Route_X (Got, X, Oracle, Limit : Long_Float) return Boolean;
   --  |Got - X| <= Limit + |X - Oracle|.

   function Route_P
     (Sign, Previous, First, Bound_Now, Bound_Previous : Long_Float)
      return Boolean;
   --  Sign * (Previous - First) <= 2 * max (Bound_Now, Bound_Previous).

   function Same_Bits (A, B : Long_Float) return Boolean;
   --  Equal bits (two NaN with the same bits are equal).
end Replay;
