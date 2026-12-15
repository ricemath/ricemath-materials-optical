with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Unbounded;
--  The comparison rules of tests/common/mod.rs.

package Replay
  with SPARK_Mode => Off --  Test values include IEEE nonfinite arithmetic.
is
   type Values is array (Positive range <>) of Long_Float;
   type Outcome (Length : Positive) is record
      Y     : Values (1 .. Length);
      Error : Ada.Strings.Unbounded.Unbounded_String;
   end record;
   use type Interfaces.Unsigned_64;
   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function Bound (K, Epsilon, Scale, Tiny : Long_Float) return Long_Float
   is (K * (Epsilon * Scale + Tiny));
   function Within (Err, Limit : Long_Float) return Boolean
   is (Err <= Limit);
   function Route_O
     (Got, Oracle, K, Epsilon, Scale, Tiny : Long_Float) return Boolean
   is (Within (abs (Got - Oracle), Bound (K, Epsilon, Scale, Tiny)));
   function Route_X (Got, X, Oracle, Limit : Long_Float) return Boolean
   is (Within (abs (Got - X), Limit + abs (X - Oracle)));
   function Route_P
     (Sign, Previous, First, Bound_Now, Bound_Previous : Long_Float)
      return Boolean
   is (Within
         (Sign * (Previous - First),
          2.0 * Long_Float'Max (Bound_Now, Bound_Previous)));
   function Same_Bits (A, B : Long_Float) return Boolean
   is (Bits (A) = Bits (B));
end Replay;
