--  Test code: the comparison rules of the replay of tests/common/. A result is right when
--  its bits equal the bits of the oracle, or when it is inside the tolerance of its row.

with Interfaces;

package Replay is

   --  Err <= Bound. False when either is a NaN, as in the Rust helper.
   function Within (Err, Bound : Long_Float) return Boolean;

   --  Route O: |Y - O| <= K * Eps * Scale. A row with a scale of 0 must give exactly O.
   function Route_O_Ok (Y, O, Eps, Scale, K : Long_Float) return Boolean;

   --  Route X: |Y - X| <= Bound + |X - O|, where Bound is K * Eps * Scale.
   function Route_X_Ok (Y, X, O, Bound : Long_Float) return Boolean;

   --  The bits of two values are equal.
   function Same_Bits (A, B : Long_Float) return Boolean;

   --  The bits of two Float values are equal.
   function Same_Bits_32 (A, B : Float) return Boolean;

   function Bits_32 (X : Float) return Interfaces.Unsigned_32;

end Replay;
