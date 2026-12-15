--  One film on a substrate: Airy amplitude, reflectance and transmittance. Port of src/film.rs.
--  Light comes from a lossless ambient (real index) at Angle (radians from the normal), passes
--  the film and enters the substrate. Thickness and wavelength share one length unit; indices
--  are dimensionless. Airy formula: r = (r01 + r12 e2) / (1 + r01 r12 e2),
--  t = t01 t12 e1 / (1 + r01 r12 e2), e1 = exp (i beta), beta = 2 pi d q1 / wavelength.
--  Checks run first, in the order of the arguments: ambient, film (index, then thickness),
--  substrate, wavelength, angle.

with Ricemath_Thinfilm.Plane_Interface;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Film with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   subtype Real is P.Real_Type;
   subtype Complex is P.Complex;
   subtype Layer is P.Ty.Layer;
   subtype Result is P.Result;
   subtype Complex_Result is P.Complex_Result;

   --  r = (r01 + r12 e2) / den, complex, dimensionless. Errors: Invalid_Input "ambient",
   --  "film" (index, then thickness), "substrate", "wavelength", "angle" (finite, in
   --  [0, pi/2)); No_Value for a non-finite result.
   function Film_Reflection
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Complex_Result;

   --  t = t01 t12 e1 / den. Errors as Film_Reflection.
   function Film_Transmission
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Complex_Result;

   --  R = |r|^2, dimensionless. Errors as Film_Reflection.
   function Film_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  T = |t|^2 f_s / f_0, dimensionless. Errors as Film_Reflection; No_Value also when the
   --  incident normal flux is <= 0.
   function Film_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Result;

   --  Complex phase thickness beta = 2 pi d q1 / wavelength. Errors: "ambient", "film",
   --  "wavelength", "angle" (this order); No_Value for a non-finite result.
   function Film_Phase_Thickness
     (Ambient    : Real;
      Film       : Layer;
      Wavelength : Real;
      Angle      : Real) return Complex_Result;

   --  Wavelength of the extremum of an order: 4 d q / order, q = sqrt (n^2 - xi^2),
   --  xi = ambient sin (angle). Errors: Invalid_Input "ambient", "film_index", "thickness",
   --  "angle", "order" (a whole number >= 1); No_Value when n^2 - xi^2 <= 0.
   function Film_Extremum_Wavelength
     (Ambient, Film_Index, Thickness, Angle, Order : Real) return Result;

   --  Thickness from two adjacent extrema: l1 l2 / (2 q |l1 - l2|). Errors: Invalid_Input
   --  "ambient", "film_index", "angle", "wavelength_1", "wavelength_2" (also when equal to
   --  wavelength_1); No_Value when n^2 - xi^2 <= 0.
   function Film_Thickness_From_Fringes
     (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Real)
      return Result;

end Ricemath_Thinfilm.Film;
