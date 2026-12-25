--  Quarter-wave and Bragg design formulas. Port of src/quarterwave.rs. Indices are
--  dimensionless; a thickness has the length unit of the wavelength. Every function checks
--  its inputs first, in the order of its arguments.

with Interfaces;
with Ricemath_Thinfilm.Angles;
with Ricemath_Thinfilm.Plane_Interface;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Quarterwave with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   subtype Real is P.Real_Type;
   subtype Result is P.Result;

   --  Uncertain forms use the types of Angles: one Measured number for each real input, in
   --  the order of the plain function; the result has the value, the standard deviation,
   --  the note and the gradient (order: the Measured inputs, Pairs left out).
   package Ang is new Ricemath_Thinfilm.Angles (Real);
   subtype Measured is Ang.Measured;
   subtype Measured_Result is Ang.Measured_Result;
   subtype Gradient is Ang.Gradient;

   --  Gradient of the V coat thicknesses: ambient, outer, inner, substrate, wavelength.
   type V_Coat_Gradient is array (1 .. 5) of Real;

   --  Uncertain result of V_Coat_Thicknesses: each thickness is an Output (Unavailable on
   --  its own when its slope is not finite) with its gradient.
   type V_Coat_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Outer_Item, Inner_Item : Ang.Output;
            Outer_Grad, Inner_Grad : V_Coat_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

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

   --  Uncertain forms of the three functions above. The value has the bits of the plain
   --  result. Rho is the correlation of every pair of inputs (-1 .. 1, default 0); a bad
   --  Rho gives Invalid_Input "correlation", a bad Std_Dev gives Invalid_Input "std_dev"
   --  (both checked first); a plain error is returned as it is. An input within 2 Std_Dev
   --  of 0 gives the Near_Limit note. Bragg_Bandwidth has a seam at High = Low: within 2
   --  Std_Dev of it the note is Near_Limit "high" and the larger one-sided deviation holds.
   function Bragg_Reflectance
     (High, Low          : Measured;
      Pairs              : Interfaces.Unsigned_32;
      Ambient, Substrate : Measured;
      Rho                : Real := 0.0) return Measured_Result;

   function Ideal_Ar_Index
     (Ambient, Substrate : Measured; Rho : Real := 0.0) return Measured_Result;

   function Bragg_Bandwidth
     (High, Low : Measured; Rho : Real := 0.0) return Measured_Result;

   --  Uncertain forms of Quarter_Wave_Thickness (a gap n^2 - xi^2 within 2 Std_Dev of 0
   --  gives the note Near_Limit "tangential_index") and Quarter_Wave_Ar_Reflectance.
   function Quarter_Wave_Thickness
     (Index, Wavelength, Tangential_Index : Measured; Rho : Real := 0.0)
      return Measured_Result;

   function Quarter_Wave_Ar_Reflectance
     (Ambient, Film, Substrate : Measured; Rho : Real := 0.0)
      return Measured_Result;

   --  Uncertain form of V_Coat_Thicknesses. The values have the bits of the plain result;
   --  Rho is the correlation of every pair of inputs (default 0); a bad Std_Dev or Rho gives
   --  Invalid_Input "std_dev" or "correlation" (checked first); a plain error is returned as
   --  it is. An input within 2 Std_Dev of 0, or a solution boundary (substrate - ambient,
   --  inner - sqrt (ambient substrate), sqrt (ambient substrate) - outer, outer sqrt
   --  (substrate) - inner sqrt (ambient)) within 2 Std_Dev of 0, gives the Near_Limit note.
   --  Within 2 Std_Dev of the point where the four indices are equal the derivative has no
   --  direction: the call gives No_Value.
   function V_Coat_Thicknesses
     (Ambient, Outer, Inner, Substrate, Wavelength : Measured;
      Rho                                          : Real := 0.0)
      return V_Coat_Measured_Result;

end Ricemath_Thinfilm.Quarterwave;
