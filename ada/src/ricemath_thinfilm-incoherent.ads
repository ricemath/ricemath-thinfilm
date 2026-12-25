--  Incoherent layers. Port of src/incoherent.rs. A thick layer has no interference: the
--  intensities of the multiple reflections add. Internal transmittance a = exp (-4 pi d Im q /
--  wavelength), q the normal index. Cascade: R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2),
--  T = Tf Tb a / (1 - Rf' Rb a^2). Inputs are checked first, in the order of the arguments.

with Ricemath_Thinfilm.Angles;
with Ricemath_Thinfilm.Plane_Interface;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Incoherent with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   subtype Real is P.Real_Type;
   subtype Complex is P.Complex;
   subtype Layer is P.Ty.Layer;
   subtype Result is P.Result;

   type Layer_Array is array (Positive range <>) of Layer;

   --  Uncertain forms use the types of Angles. The cascade has up to 6 inputs, so its
   --  result holds a gradient of 6 places (order of the inputs).
   package Ang is new Ricemath_Thinfilm.Angles (Real);
   subtype Measured is Ang.Measured;
   type Cascade_Gradient is array (1 .. 6) of Real;

   --  A layer with a Measured index (Re, Im) and a Measured thickness.
   type Measured_Layer is record
      Index_Re, Index_Im, Thickness : Measured;
   end record;

   type Internal_Gradient is array (1 .. 5) of Real;

   type Internal_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Internal_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Gradient of a bare slab: ambient, index re, index im, thickness, exit index,
   --  wavelength, angle.
   type Slab_Gradient is array (1 .. 7) of Real;

   type Slab_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Slab_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Cascade_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Cascade_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  a = exp (-4 pi d Im q / wavelength), dimensionless. Errors: Invalid_Input "layer"
   --  (index, then thickness), "tangential_index" (>= 0), "wavelength" (> 0); No_Value for a
   --  non-finite result.
   function Internal_Transmittance
     (L : Layer; Tangential_Index, Wavelength : Real) return Result;

   --  R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2), dimensionless. Errors: Invalid_Input with
   --  the name of the first argument not finite and in [0, 1]; No_Value when the
   --  denominator is <= 0 or the result is not finite.
   function Cascade_Reflectance
     (Front_Reflectance        : Real;
      Front_Transmittance      : Real;
      Front_Reflectance_Back   : Real;
      Front_Transmittance_Back : Real;
      Back_Reflectance         : Real;
      Internal                 : Real) return Result;

   --  T = Tf Tb a / (1 - Rf' Rb a^2), dimensionless. Errors as Cascade_Reflectance.
   function Cascade_Transmittance
     (Front_Transmittance    : Real;
      Front_Reflectance_Back : Real;
      Back_Reflectance       : Real;
      Back_Transmittance     : Real;
      Internal               : Real) return Result;

   --  Uncertain forms of the two cascade functions. The value has the bits of the plain
   --  result. Rho is the correlation of every pair of inputs (-1 .. 1, default 0); a bad
   --  Rho gives Invalid_Input "correlation", a bad Std_Dev gives Invalid_Input "std_dev"
   --  (both checked first); a plain error is returned as it is. An input with a Std_Dev
   --  within 2 Std_Dev of 0 or 1 gives the Near_Limit note. A non-finite slope gives an
   --  Unavailable output. There is no seam.
   function Cascade_Reflectance
     (Front_Reflectance        : Measured;
      Front_Transmittance      : Measured;
      Front_Reflectance_Back   : Measured;
      Front_Transmittance_Back : Measured;
      Back_Reflectance         : Measured;
      Internal                 : Measured;
      Rho                      : Real := 0.0) return Cascade_Measured_Result;

   function Cascade_Transmittance
     (Front_Transmittance    : Measured;
      Front_Reflectance_Back : Measured;
      Back_Reflectance       : Measured;
      Back_Transmittance     : Measured;
      Internal               : Measured;
      Rho                    : Real := 0.0) return Cascade_Measured_Result;

   --  Reflectance of a bare slab: the cascade of its two interfaces. Errors: Invalid_Input
   --  "ambient", "slab" (index, then thickness), "exit", "wavelength", "angle" (finite, in
   --  [0, pi/2)); No_Value as the cascade.
   function Slab_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  Transmittance of a bare slab. Errors as Slab_Reflectance.
   function Slab_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Slab       : Layer;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  Uncertain forms of Slab_Reflectance and Slab_Transmittance. The value has the bits of
   --  the plain result. Rho is the correlation of every pair of the seven inputs (-1 .. 1,
   --  default 0); a bad Rho gives Invalid_Input "correlation", a bad Std_Dev gives
   --  Invalid_Input "std_dev" (both checked first); a plain error is returned as it is. An
   --  input within 2 Std_Dev of 0, or the angle within 2 Std_Dev of pi/2, gives the
   --  Near_Limit note. A slope that is not finite gives an Unavailable output. The slopes
   --  follow the chain rule over the uncertain interface, internal transmittance and
   --  cascade forms.
   function Slab_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Slab       : Measured_Layer;
      Exit_Index : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Slab_Measured_Result;

   function Slab_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Slab       : Measured_Layer;
      Exit_Index : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Slab_Measured_Result;

   --  Reflectance of incoherent layers, from the exit back to the ambient. Errors:
   --  "ambient", "layers" (each layer: index, then thickness), "exit", "wavelength", "angle".
   function Incoherent_Stack_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  Transmittance of incoherent layers. Errors as Incoherent_Stack_Reflectance.
   function Incoherent_Stack_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  A = 1 - R - T. Errors as Incoherent_Stack_Reflectance.
   function Incoherent_Stack_Absorptance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Layers     : Layer_Array;
      Exit_Index : Real;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  Uncertain form of Internal_Transmittance. Gradient order: index re, index im,
   --  thickness, tangential index, wavelength. Errors: Invalid_Input "std_dev" and
   --  "correlation" first, then the errors of the plain function.
   function Internal_Transmittance
     (L                            : Measured_Layer;
      Tangential_Index, Wavelength : Measured;
      Rho                          : Real := 0.0)
      return Internal_Measured_Result;

end Ricemath_Thinfilm.Incoherent;
