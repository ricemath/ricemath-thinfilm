--  Coherent stacks (src/stack.rs), ambient to substrate. Indices and powers are dimensionless.
--  Angle is in radians. Thickness, depth and wavelength share one caller length unit.
--  Checks: ambient, each layer index and thickness, substrate, wavelength, angle.
--  Invalid_Input names the first invalid argument. No_Value reports a nonfinite
--  result or absent incident flux. Layer numbers are offsets from the first element.
--  Empty arrays give the bare interface.
with Ricemath_Thinfilm.Plane_Interface;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Stack with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   subtype Real is P.Real_Type;
   subtype Complex is P.Complex;
   subtype Layer is P.Ty.Layer;
   subtype Result is P.Result;
   subtype Complex_Result is P.Complex_Result;
   type Layer_Array is array (Integer range <>) of Layer;
   type Real_Array is array (Integer range <>) of Real;

   --  Airy amplitudes r or t. Units and errors are those stated above.
   generic
      Reflection : Boolean;
   function Amplitude
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result;
   --  r = (rj + g e1^2) / (1 + rj g e1^2).
   function Stack_Reflection is new Amplitude (True);
   --  t = tj t_below e1 / (1 + rj g e1^2).
   function Stack_Transmission is new Amplitude (False);
   type Power_Kind is (Reflected, Transmitted, Absorbed);
   generic
      Kind : Power_Kind;
   function Power
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result;
   --  R = |r|^2. Units and errors are those stated above.
   function Stack_Reflectance is new Power (Reflected);
   --  T = |t|^2 f_s / f_0. Includes flux entering the substrate.
   function Stack_Transmittance is new Power (Transmitted);
   --  A = (1 - R) - T. Absorbed only in the layers.
   function Stack_Absorptance is new Power (Absorbed);
   --  A_j = (flux_top - flux_bottom) / incoming. Also Invalid_Input "layer".
   function Stack_Layer_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Result;

   --  Profile units and errors as above; also Invalid_Input "layer", "depth".
   generic
      Density : Boolean;
   function Profile
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real) return Result;
   --  Net Poynting flux / incoming at Depth, dimensionless.
   function Stack_Flux_At is new Profile (False);
   --  -d(flux / incoming)/d(depth), in inverse length.
   function Stack_Absorption_Density is new Profile (True);
   --  Each output equals Stack_Layer_Absorptance by bits. Units and errors as above.
   --  Invalid_Input "out" for unequal lengths; outputs may be partly written on No_Value.
   function Stack_Layer_Absorptances
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Output            : in out Real_Array) return Status;
end Ricemath_Thinfilm.Stack;
