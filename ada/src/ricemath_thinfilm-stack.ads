--  Coherent stacks, port of src/stack.rs. Layers run from ambient to substrate.
--  Indices and power fractions are dimensionless. Angle is in radians.
--  Thickness, depth and wavelength share one caller length unit.
--  Checks: ambient, each layer index and thickness, substrate, wavelength, angle.
--  Invalid_Input names the first invalid argument. No_Value reports a nonfinite
--  result or absent incident flux. Layer numbers are zero-based offsets, regardless
--  of the array bounds. Empty arrays give the bare interface.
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

   --  r = (rj + g e1^2) / (1 + rj g e1^2), Airy recursion.
   --  Units and errors as above.
   function Stack_Reflection
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result;

   --  t = tj t_below e1 / (1 + rj g e1^2), e1 = exp (i 2 pi d q / wavelength).
   --  Units and errors as above.
   function Stack_Transmission
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result;

   --  R = |r|^2.
   --  Units and errors as above.
   function Stack_Reflectance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result;

   --  T = |t|^2 f_s / f_0, including flux entering the substrate.
   --  Units and errors as above.
   function Stack_Transmittance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result;

   --  A = (1 - R) - T, absorbed only in the layers.
   --  Units and errors as above.
   function Stack_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result;

   --  A_j = (flux_top - flux_bottom) / incoming. Also Invalid_Input "layer".
   --  Units and errors as above.
   function Stack_Layer_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Result;

   --  Net Poynting flux / incoming at Depth. Also Invalid_Input "layer", "depth".
   --  Units and errors as above.
   function Stack_Flux_At
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real) return Result;

   --  -d(flux / incoming)/d(depth), in inverse length. Errors as Stack_Flux_At.
   --  Units and errors as above.
   function Stack_Absorption_Density
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real) return Result;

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
