--  Angles of one interface between lossless media: Brewster angle, critical angle and angle
--  of refraction. Port of src/angles.rs. Angles are in radians from the normal. Indices are
--  real, finite and greater than 0. Every function checks its inputs first, in the order of
--  its arguments, as the Rust function does.

generic
   type Real is digits <>;
package Ricemath_Thinfilm.Angles with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  A value or the error that explains why there is none.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Pair is array (1 .. 2) of Real;

   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Pair := [0.0, 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Brewster angle atan (transmitted / incident), in radians.
   --  Errors: Invalid_Input "incident" or "transmitted" (not finite or not above 0);
   --  No_Value when the result is not finite.
   function Brewster_Angle (Incident, Transmitted : Real) return Result;

   --  Critical angle asin (transmitted / incident), in radians. Needs transmitted < incident.
   --  Errors: as Brewster_Angle; No_Value when transmitted >= incident.
   function Critical_Angle (Incident, Transmitted : Real) return Result;

   --  Angle of refraction asin (incident sin (angle) / transmitted), in radians.
   --  Errors: Invalid_Input "incident", "transmitted", "angle" (not finite, or not in
   --  [0, pi/2)); No_Value when incident sin (angle) / transmitted > 1.
   function Refraction_Angle
     (Incident, Transmitted, Angle : Real) return Result;

   --  Total-internal-reflection phase shifts [s, p], in radians. Needs
   --  transmitted < incident and an angle beyond the critical angle.
   --  Errors: as Refraction_Angle; No_Value without total internal reflection.
   function Tir_Phase_Shifts
     (Incident, Transmitted, Angle : Real) return Pair_Result;

   --  The p phase minus the s phase of Tir_Phase_Shifts, in radians.
   --  Errors: the errors of Tir_Phase_Shifts.
   function Tir_Phase_Difference
     (Incident, Transmitted, Angle : Real) return Result;

   --  Field 1/e penetration depth of the evanescent wave, in the unit of wavelength.
   --  Errors: as Tir_Phase_Shifts, and Invalid_Input "wavelength" (checked after "angle").
   function Penetration_Depth
     (Incident, Transmitted, Angle, Wavelength : Real) return Result;

end Ricemath_Thinfilm.Angles;
