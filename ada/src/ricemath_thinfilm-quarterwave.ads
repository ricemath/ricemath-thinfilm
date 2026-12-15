--  Quarter-wave and Bragg design formulas. Port of src/quarterwave.rs. Indices are
--  dimensionless; a thickness has the length unit of the wavelength. Every function checks
--  its inputs first, in the order of its arguments.

with Interfaces;
with Ricemath_Thinfilm.Plane_Interface;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Quarterwave with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   subtype Real is P.Real_Type;
   subtype Result is P.Result;

   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Outer, Inner : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  d = wavelength / (4 c), c = sqrt ((n - xi) (n + xi)). Errors: Invalid_Input "index",
   --  "wavelength" (> 0), "tangential_index" (>= 0); No_Value when xi >= n or the result is
   --  not finite.
   function Quarter_Wave_Thickness
     (Index, Wavelength, Tangential_Index : Real) return Result;

   --  R = tanh^2 (pairs ln (high / low) + ln (substrate / ambient) / 2); with no pair the
   --  bare interface ((a - s) / (a + s))^2. Errors: Invalid_Input "high", "low", "ambient",
   --  "substrate" (> 0); No_Value for a non-finite result.
   function Bragg_Reflectance
     (High, Low          : Real;
      Pairs              : Interfaces.Unsigned_32;
      Ambient, Substrate : Real) return Result;

   --  n = sqrt (ambient) sqrt (substrate), the index of a single-layer anti-reflection film.
   --  Errors: Invalid_Input "ambient", "substrate"; No_Value for a non-finite result.
   function Ideal_Ar_Index (Ambient, Substrate : Real) return Result;

   --  R = ((m - film) / h) ((m + film) / h) squared, m = sqrt (ambient) sqrt (substrate),
   --  h = hypot (m, film). Errors: Invalid_Input "ambient", "film", "substrate".
   function Quarter_Wave_Ar_Reflectance
     (Ambient, Film, Substrate : Real) return Result;

   --  Thicknesses p / (2 pi n) wavelength of the two layers of a V coat, in length units of
   --  the wavelength. Errors: Invalid_Input "ambient", "outer", "inner", "substrate",
   --  "wavelength"; No_Value when no phases in (0, pi/2] give zero reflectance.
   function V_Coat_Thicknesses
     (Ambient, Outer, Inner, Substrate, Wavelength : Real) return Pair_Result;

   --  Bandwidth (4 / pi) atan2 (|high - low|, 2 sqrt (high) sqrt (low)), in radians units
   --  of dimensionless fraction. Errors: Invalid_Input "high", "low".
   function Bragg_Bandwidth (High, Low : Real) return Result;

end Ricemath_Thinfilm.Quarterwave;
