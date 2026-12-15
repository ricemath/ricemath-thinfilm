--  Incoherent layers. Port of src/incoherent.rs. A thick layer has no interference: the
--  intensities of the multiple reflections add. Internal transmittance a = exp (-4 pi d Im q /
--  wavelength), q the normal index. Cascade: R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2),
--  T = Tf Tb a / (1 - Rf' Rb a^2). Inputs are checked first, in the order of the arguments.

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

   --  a = exp (-4 pi d Im q / wavelength), dimensionless. Errors: Invalid_Input "layer"
   --  (index, then thickness), "tangential_index" (>= 0), "wavelength" (> 0); No_Value for a
   --  non-finite result.
   function Internal_Transmittance
     (L : Layer; Tangential_Index, Wavelength : Real) return Result;

   --  R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2), dimensionless. Errors: Invalid_Input with
   --  the name of the first argument not finite and in [0, 1]; No_Value when the
   --  denominator is <= 0 or the result is not finite.
   function Cascade_Reflectance
     (Front_Reflectance          : Real;
      Front_Transmittance        : Real;
      Front_Reflectance_Back     : Real;
      Front_Transmittance_Back   : Real;
      Back_Reflectance           : Real;
      Internal                   : Real) return Result;

   --  T = Tf Tb a / (1 - Rf' Rb a^2), dimensionless. Errors as Cascade_Reflectance.
   function Cascade_Transmittance
     (Front_Transmittance    : Real;
      Front_Reflectance_Back : Real;
      Back_Reflectance       : Real;
      Back_Transmittance     : Real;
      Internal               : Real) return Result;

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

end Ricemath_Thinfilm.Incoherent;
