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

   --  Uncertain calls: the same function names, with one Measured number for each
   --  input, in the order of the plain function. Std_Dev is in the unit of the input.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   --  A complex input with an uncertainty, as in the C header: the real part and the
   --  imaginary part, each with its Std_Dev. The correlation between the two parts is
   --  the Rho of the call, as for the other inputs.
   type Measured_Complex is record
      Re : Measured;
      Im : Measured;
   end record;

   --  Invalid_Input "std_dev" when a Std_Dev of Z is not finite or is below 0, as for a
   --  Measured number.
   function Check_Std_Dev (Z : Measured_Complex) return Status;

   --  What a reader must know about an output. Image shows it as text.
   type Note_Kind is (Clear, Near_Limit, Unavailable);

   type Note is record
      Kind   : Note_Kind := Clear;
      Detail : Text :=
        To_Text ("");  --  the input (Near_Limit) or the reason (Unavailable)
   end record;

   --  "clear", "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note) return String;

   --  Raised when the value or the std_dev of an Unavailable output is read.
   Unavailable_Output : exception;

   --  One uncertain output. Reading Value or Std_Dev of an Unavailable output raises
   --  Unavailable_Output; Note_Of never raises.
   type Output is private;
   function Value (O : Output) return Real;
   function Std_Dev (O : Output) return Real;
   function Note_Of (O : Output) return Note;
   function Make_Output
     (Value, Std_Dev : Real; N : Note := (others => <>)) return Output;
   function Make_Unavailable (Reason : String) return Output
   with Pre => Reason'Length <= Max_Text;

   --  Partial derivatives of an output, in the order of the inputs; unused places are 0.
   type Gradient is array (1 .. 4) of Real;

   type Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Output;
            Grad : Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Output_Pair is array (1 .. 2) of Output;
   type Gradient_Pair is array (1 .. 2) of Gradient;

   type Pair_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Items : Output_Pair;
            Grads : Gradient_Pair := [others => [others => 0.0]];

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

   --  Uncertain forms. The value has the bits of the plain result. A bad Std_Dev gives
   --  Invalid_Input "std_dev" (checked first); a plain error is returned as it is. A
   --  Std_Dev of 0 is an exact input. Within 2 Std_Dev of a limit the result is whole and
   --  its Note is Near_Limit. The formulas of these functions do not change within their
   --  range, so there is no seam and no Unavailable output.
   function Brewster_Angle
     (Incident, Transmitted : Measured) return Measured_Result;
   function Critical_Angle
     (Incident, Transmitted : Measured) return Measured_Result;
   function Refraction_Angle
     (Incident, Transmitted, Angle : Measured) return Measured_Result;
   function Tir_Phase_Shifts
     (Incident, Transmitted, Angle : Measured) return Pair_Measured_Result;
   function Tir_Phase_Difference
     (Incident, Transmitted, Angle : Measured) return Measured_Result;
   function Penetration_Depth
     (Incident, Transmitted, Angle, Wavelength : Measured)
      return Measured_Result;

private

   type Output is record
      Available : Boolean := True;
      Val       : Real := 0.0;
      Dev       : Real := 0.0;
      Nt        : Note;
   end record;

end Ricemath_Thinfilm.Angles;
