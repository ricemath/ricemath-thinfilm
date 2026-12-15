--  Colour of a film: CIE tristimulus values of a spectrum with caller weights, chromaticity,
--  CIELAB, its inverse, LCh and the colour differences. Port of src/color.rs. The crate holds
--  no colour-matching table and no illuminant table: the caller gives the weights. Every
--  function checks its inputs first, in the order of its arguments, as the Rust function does.

generic
   type Real is digits <>;
package Ricemath_Thinfilm.Color
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   type Vector is array (Positive range <>) of Real;
   type Pair is array (1 .. 2) of Real;
   type Triple is array (1 .. 3) of Real;

   --  A value or the error that explains why there is none.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Pair := [0.0, 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Triple_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Triple := [0.0, 0.0, 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  X = 100 sum (s(i) x(i)) / sum (y(i)), and the same for Y and Z. Unit: none.
   --  Errors: Invalid_Input "spectrum" (empty or not finite), then "x_weights", "y_weights",
   --  "z_weights" (length differs or not finite); No_Value when sum (y(i)) is 0.
   function Tristimulus
     (Spectrum, X_Weights, Y_Weights, Z_Weights : Vector)
      return Triple_Result;

   --  x = X / (X + Y + Z), y = Y / (X + Y + Z). Errors: Invalid_Input "xyz" (not finite);
   --  No_Value when X + Y + Z is 0.
   function Chromaticity (XYZ : Triple) return Pair_Result;

   --  CIELAB [L*, a*, b*] of XYZ for the white point White. Same scale for both.
   --  Errors: Invalid_Input "xyz" (not finite or negative), then "white" (not finite or
   --  not above 0); No_Value when a result is not finite.
   function Cielab (XYZ, White : Triple) return Triple_Result;

   --  The inverse of Cielab: fy = (L* + 16) / 116, fx = fy + a* / 500, fz = fy - b* / 200.
   --  Errors: Invalid_Input "lab" (not finite), "white" (not finite or not above 0);
   --  No_Value when a result is not finite.
   function Xyz_From_Cielab (Lab, White : Triple) return Triple_Result;

   --  LCh [L*, C*, h] of Lab: C* = hypot (a*, b*), h = atan2 (b*, a*) in [0, 2 pi) radians.
   --  Errors: Invalid_Input "lab" (not finite); No_Value when a result is not finite.
   function Cielch (Lab : Triple) return Triple_Result;

   --  CIE 1976 colour difference: hypot (hypot (dL, da), db). Unit: none.
   --  Errors: Invalid_Input "lab1" then "lab2" (not finite); No_Value when not finite.
   function Delta_E76 (Lab1, Lab2 : Triple) return Result;

   --  CIEDE2000 colour difference with kL = kC = kH = 1. Unit: none.
   --  Errors: Invalid_Input "lab1" then "lab2" (not finite); No_Value when not finite.
   function Delta_E2000 (Lab1, Lab2 : Triple) return Result;

end Ricemath_Thinfilm.Color;
