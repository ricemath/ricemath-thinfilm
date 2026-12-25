--  One film on a substrate: Airy amplitude, reflectance and transmittance. Port of src/film.rs.
--  Light comes from a lossless ambient (real index) at Angle (radians from the normal), passes
--  the film and enters the substrate. Thickness and wavelength share one length unit; indices
--  are dimensionless. Airy formula: r = (r01 + r12 e2) / (1 + r01 r12 e2),
--  t = t01 t12 e1 / (1 + r01 r12 e2), e1 = exp (i beta), beta = 2 pi d q1 / wavelength.
--  Checks run first, in the order of the arguments: ambient, film (index, then thickness),
--  substrate, wavelength, angle.

with Ricemath_Thinfilm.Angles;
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

   --  Uncertain forms use the types of Angles: one Measured number for each real input, in
   --  the order of the plain function (the whole Order stays a plain number). Rho is the
   --  one correlation of every pair of inputs. The value has the bits of the plain result.
   --  The note is near_limit when an input is within 2 Std_Dev of its limit, or when the
   --  gap n^2 - xi^2 is within 2 Std_Dev of 0 (then the input is film_index).
   package Ang is new Ricemath_Thinfilm.Angles (Real);
   subtype Measured is Ang.Measured;
   subtype Measured_Result is Ang.Measured_Result;
   subtype Measured_Complex is Ang.Measured_Complex;
   type Phase_Gradient is array (1 .. 6) of Real;

   --  Uncertain result of the complex phase thickness: one Output and one gradient for the
   --  real part and for the imaginary part. A part with no finite standard deviation is
   --  Unavailable; both parts Unavailable is the error No_Value.
   type Phase_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Phase_Gradient := [others => 0.0];
            Im_Grad : Phase_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Film_Gradient is array (1 .. 8) of Real;

   --  Uncertain results of the eight-input film functions. Gradient order: ambient, film
   --  index re, film index im, thickness, substrate re, substrate im, wavelength, angle.
   type Film_Complex_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Film_Gradient := [others => 0.0];
            Im_Grad : Film_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Film_Real_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Film_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;
   type Fringe_Gradient is array (1 .. 5) of Real;

   type Fringe_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Fringe_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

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
     (Ambient : Real; Film : Layer; Wavelength : Real; Angle : Real)
      return Complex_Result;

   --  Uncertain form of Film_Phase_Thickness. Errors: Invalid_Input "std_dev" and
   --  "correlation" first, then the errors of the plain function; No_Value when both parts
   --  have no finite standard deviation. The value has the bits of the plain result.
   --  Gradient order: ambient, film index re, film index im, thickness, wavelength, angle.
   --  The note is near_limit when an input is within 2 Std_Dev of its limit.
   function Film_Phase_Thickness
     (Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Phase_Measured_Result;

   --  Uncertain form of Film_Reflection. Errors: Invalid_Input "std_dev" and "correlation"
   --  first,
   --  then the errors of the plain function; No_Value when no output has a finite standard
   --  deviation. The value has the bits of the plain result. The note is near_limit when an
   --  input is within 2 Std_Dev of its limit (angle also near pi/2).
   function Film_Reflection
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Complex_Measured_Result;

   --  Uncertain form of Film_Transmission. Errors: Invalid_Input "std_dev" and "correlation"
   --  first,
   --  then the errors of the plain function; No_Value when no output has a finite standard
   --  deviation. The value has the bits of the plain result. The note is near_limit when an
   --  input is within 2 Std_Dev of its limit (angle also near pi/2).
   function Film_Transmission
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Complex_Measured_Result;

   --  Uncertain form of Film_Reflectance. Errors: Invalid_Input "std_dev" and "correlation"
   --  first,
   --  then the errors of the plain function; No_Value when no output has a finite standard
   --  deviation. The value has the bits of the plain result. The note is near_limit when an
   --  input is within 2 Std_Dev of its limit (angle also near pi/2).
   function Film_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Real_Measured_Result;

   --  Uncertain form of Film_Transmittance. Errors: Invalid_Input "std_dev" and "correlation"
   --  first,
   --  then the errors of the plain function; No_Value when no output has a finite standard
   --  deviation. The value has the bits of the plain result. The note is near_limit when an
   --  input is within 2 Std_Dev of its limit (angle also near pi/2).
   function Film_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Real_Measured_Result;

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

   --  Uncertain forms. Errors: Invalid_Input "std_dev" and "correlation" first, then the
   --  errors of the plain function. Gradient order: the Measured inputs.
   function Film_Extremum_Wavelength
     (Ambient, Film_Index, Thickness, Angle : Measured;
      Order                                 : Real;
      Rho                                   : Real := 0.0)
      return Measured_Result;

   function Film_Thickness_From_Fringes
     (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Measured;
      Rho                                                    : Real := 0.0)
      return Fringe_Measured_Result;

end Ricemath_Thinfilm.Film;
