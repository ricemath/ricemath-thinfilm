--  One plane interface: normal index, Fresnel coefficients, reflectance and transmittance.
--  Port of src/interface.rs (the word interface is reserved in Ada). Time factor
--  exp (-i omega t); a medium has the index N = n + i k with n > 0 and k >= 0. The tangential
--  index xi = n0 sin (theta0) is dimensionless. The p convention gives r_p = -r_s at normal
--  incidence. Every function checks its inputs first, in the order of its arguments.

with Ricemath_Thinfilm.Angles;

generic
   type Real is digits <>;
package Ricemath_Thinfilm.Plane_Interface with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   subtype Real_Type is Real;

   --  Uncertain forms use the types of Angles: a Measured number for a real input and a
   --  Measured_Complex for a complex one. Rho is the one correlation of every pair of the
   --  real inputs (incident re, im, transmitted re, im, then the tangential index).
   package Ang is new Ricemath_Thinfilm.Angles (Real);
   subtype Measured is Ang.Measured;
   subtype Measured_Complex is Ang.Measured_Complex;
   type Interface_Gradient is array (1 .. 5) of Real;
   --  Gradient of a rough form: the five inputs above, then wavelength and roughness.
   type Rough_Gradient is array (1 .. 7) of Real;

   type Interface_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Interface_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Uncertain result of a complex output: one Output and one gradient for the real part
   --  and for the imaginary part. A part with no finite standard deviation is Unavailable;
   --  both parts Unavailable is the error No_Value.
   type Complex_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Interface_Gradient := [others => 0.0];
            Im_Grad : Interface_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Uncertain result of a complex output of a rough form (seven inputs).
   type Rough_Complex_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Rough_Gradient := [others => 0.0];
            Im_Grad : Rough_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Index_Gradient is array (1 .. 3) of Real;

   --  Uncertain result of Normal_Index: real and imaginary parts, each with a gradient over
   --  index re, index im, tangential index.
   type Index_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Index_Gradient := [others => 0.0];
            Im_Grad : Index_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Uncertain result of a real output of a rough form (seven inputs).
   type Rough_Real_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Ang.Output;
            Grad : Rough_Gradient := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   package Ty is new Ricemath_Thinfilm.Types (Real);

   subtype Complex is Ty.Complex;
   subtype Polarization is Ty.Polarization;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Complex_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Complex;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Complex operations of the Rust type Complex (Smith division, same operation order).
   function "+" (A, B : Complex) return Complex;
   function "-" (A, B : Complex) return Complex;
   function "-" (A : Complex) return Complex;
   function "*" (A, B : Complex) return Complex;
   function "/" (A, B : Complex) return Complex;
   function Scale (A : Complex; S : Real) return Complex;
   function Conj (A : Complex) return Complex;
   function Norm_Sqr (A : Complex) return Real;
   function Csqrt (A : Complex) return Complex;
   function Cis (A : Complex) return Complex;
   function Is_Finite (A : Complex) return Boolean;

   --  Input checks of the crate (src/error.rs), one Status each, in Rust order.
   function Check_Positive (Name : String; V : Real) return Status;
   function Check_Non_Negative (Name : String; V : Real) return Status;
   function Check_Index (Name : String; V : Complex) return Status;
   function Real_Value (V : Real) return Result;
   function Complex_Value (Z : Complex) return Complex_Result;

   --  Crate-internal helpers (no input check).
   --  Q_Of: q = sqrt ((N - xi) (N + xi)) with Im q > 0, or Re q >= 0 when Im q = 0.
   function Q_Of (N : Complex; Xi : Real) return Complex;

   type Coefficient_Pair is record
      R, T : Complex;
   end record;

   --  Fresnel (r, t) from medium Ni into Nt at xi; a zero denominator gives non-finite parts.
   function Coefficients
     (Pol : Polarization; Ni, Nt : Complex; Xi : Real) return Coefficient_Pair;

   --  Flux factor of the normal energy flux: Re q (s) or Re (N conj (q) / conj (N)) (p).
   function Flux (Pol : Polarization; N, Q : Complex) return Real;

   --  T = |t|^2 f_t / f_i. No_Value when f_i <= 0 or the result is not finite.
   function Power_Transmittance
     (Pol : Polarization; T, Ni, Nt : Complex; Xi : Real) return Result;

   --  Normal index q = sqrt (N^2 - xi^2), forward wave. Index = n + i k (n > 0, k >= 0),
   --  Xi >= 0, both dimensionless. Errors: Invalid_Input "index", "tangential_index";
   --  No_Value when q is not finite.
   function Normal_Index (Index : Complex; Xi : Real) return Complex_Result;

   --  Uncertain form of Normal_Index. Errors: Invalid_Input "std_dev" and "correlation"
   --  first, then the errors of the plain function; No_Value when the derivative has no
   --  direction (n within 2 Std_Dev of the tangential index with k within 2 Std_Dev of 0)
   --  or both parts have no finite standard deviation. The value has the bits of the plain
   --  result. Gradient order: index re, index im, tangential index.
   function Normal_Index
     (Index : Measured_Complex; Xi : Measured; Rho : Real := 0.0)
      return Index_Measured_Result;

   --  Amplitude reflection coefficient r. Dimensionless. Errors: Invalid_Input "incident",
   --  "transmitted", "tangential_index" (in that order); No_Value for a non-finite result.
   function Fresnel_Reflection
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Complex_Result;

   --  Amplitude transmission coefficient t. Errors as Fresnel_Reflection.
   function Fresnel_Transmission
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Complex_Result;

   --  Uncertain forms of Fresnel_Reflection and Fresnel_Transmission. Errors, the value
   --  bits, the gradient order and the No_Value rule are those of the uncertain
   --  Interface_Reflectance below; the real part and the imaginary part of r (or t) are
   --  two outputs, each with a gradient.
   function Fresnel_Reflection
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Complex_Measured_Result;

   function Fresnel_Transmission
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Complex_Measured_Result;

   --  Reflectance R = |r|^2, dimensionless. Errors as Fresnel_Reflection.
   function Interface_Reflectance
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Result;

   --  Transmittance T = |t|^2 f_t / f_i, dimensionless. Errors as Fresnel_Reflection;
   --  No_Value also when the incident normal flux is <= 0.
   --  Uncertain form of Interface_Reflectance. Errors: Invalid_Input "std_dev" and
   --  "correlation" first, then the errors of the plain function; No_Value when the
   --  derivative has no direction (n within 2 Std_Dev of the tangential index with k
   --  within 2 Std_Dev of 0). The value has the bits of the plain result. Gradient order:
   --  incident re, im, transmitted re, im, tangential index.
   function Interface_Reflectance
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Interface_Measured_Result;

   function Interface_Transmittance
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Result;

   --  Uncertain form of Interface_Transmittance. Errors, the value bits, the gradient
   --  order and the No_Value rule are those of the uncertain Interface_Reflectance.
   function Interface_Transmittance
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Interface_Measured_Result;

   --  Rough interface: r exp (-2 k1 k2 sigma^2), with kj = 2 pi qj / wavelength.
   --  Wavelength and roughness share a length unit. Errors: the checks of
   --  Fresnel_Reflection, then Invalid_Input "wavelength" (> 0), "roughness" (>= 0).
   function Rough_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result;

   --  Debye-Waller form: r exp (-2 k1^2 sigma^2). Errors as Rough_Reflection.
   function Debye_Waller_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result;

   --  Uncertain form of Debye_Waller_Reflection. Errors: Invalid_Input "std_dev" and
   --  "correlation" first, then the errors of the plain function; No_Value when the
   --  derivative has no direction (as the uncertain Fresnel_Reflection) or both parts have
   --  no finite standard deviation. The value has the bits of the plain result. Gradient
   --  order: incident re, im, transmitted re, im, tangential index, wavelength, roughness.
   function Debye_Waller_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result;

   --  Uncertain forms of Rough_Reflection, Rough_Transmission and
   --  Rough_Interface_Reflectance. Errors, the value bits, the gradient order and the
   --  No_Value rule are those of the uncertain Debye_Waller_Reflection.
   function Rough_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result;

   function Rough_Transmission
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result;

   function Rough_Interface_Reflectance
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Real_Measured_Result;

   --  Rough transmission: t exp ((k1 - k2)^2 sigma^2 / 2). Errors as Rough_Reflection.
   function Rough_Transmission
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result;

   --  Rough reflectance |rough_reflection|^2. Errors as Rough_Reflection.
   function Rough_Interface_Reflectance
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Result;

end Ricemath_Thinfilm.Plane_Interface;
