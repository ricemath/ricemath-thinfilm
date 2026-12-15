with Ada.Unchecked_Conversion;
with Fixture_Reader;

package body Replay is

   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   function To_Bits_32 is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);

   function Bits_32 (X : Float) return Interfaces.Unsigned_32 is
   begin
      return To_Bits_32 (X);
   end Bits_32;

   function Within (Err, Bound : Long_Float) return Boolean is
   begin
      return Err <= Bound;
   end Within;

   function Route_O_Ok (Y, O, Eps, Scale, K : Long_Float) return Boolean is
   begin
      return Within (abs (Y - O), K * (Eps * Scale));
   end Route_O_Ok;

   function Route_X_Ok (Y, X, O, Bound : Long_Float) return Boolean is
   begin
      return Within (abs (Y - X), Bound + abs (X - O));
   end Route_X_Ok;

   function Same_Bits (A, B : Long_Float) return Boolean is
   begin
      return Fixture_Reader.Bits (A) = Fixture_Reader.Bits (B);
   end Same_Bits;

   function Same_Bits_32 (A, B : Float) return Boolean is
   begin
      return Bits_32 (A) = Bits_32 (B);
   end Same_Bits_32;

end Replay;
