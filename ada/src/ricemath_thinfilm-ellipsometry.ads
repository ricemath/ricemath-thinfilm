--  Ellipsometry uses dimensionless indices and coefficients. All angles are radians.
with Ricemath_Thinfilm.Plane_Interface, Ricemath_Thinfilm.Stack;
with Ricemath_Thinfilm.Angles;

generic
   with package P is new Ricemath_Thinfilm.Plane_Interface (<>);
package Ricemath_Thinfilm.Ellipsometry with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   subtype Real is P.Real_Type;
   subtype Complex is P.Complex;
   package St is new Ricemath_Thinfilm.Stack (P);
   type Pair is array (1 .. 2) of Real;
   type Triple is array (1 .. 3) of Real;
   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Failure : Error;
      end case;
   end record;
   type Triple_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Triple;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  [atan2 (|rp|, |rs|), arg (rp/rs)]. Invalid_Input: nonfinite r_p, r_s;
   --  No_Value: zero coefficient or nonfinite result. Checks follow argument order.
   function Ellipsometric_Angles (Rp, Rs : Complex) return Pair_Result;
   --  ambient^2 sin^2(angle) [1 + tan^2(angle) ((1-rho)/(1+rho))^2], rho=rp/rs.
   --  Invalid_Input: r_p, r_s, ambient (>0), angle (0<angle<pi/2), in this order.
   --  No_Value: nonfinite result, including rs=0 and rho=-1.
   function Pseudo_Dielectric
     (Rp, Rs : Complex; Ambient, Angle : Real) return P.Complex_Result;
   --  Angles of stack reflection P then S. Lengths share the wavelength unit.
   --  Errors propagate from Stack_Reflection then Ellipsometric_Angles.
   function Stack_Ellipsometric_Angles
     (Ambient           : Real;
      Layers            : St.Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Pair_Result;
   --  rho = tan(psi) exp(i delta). Invalid_Input: psi outside finite [0,pi/2),
   --  then nonfinite delta. No_Value: nonfinite result.
   function Rho_From_Angles (Psi, Phase : Real) return P.Complex_Result;
   --  [cos(2 psi), sin(2 psi) cos(delta), sin(2 psi) sin(delta)].
   --  Invalid_Input checks as Rho_From_Angles. Dimensionless output.
   function Ellipsometric_Nsc (Psi, Phase : Real) return Triple_Result;
   --  Pseudo_Dielectric (tan(psi) exp(i delta), 1, ambient, angle).
   --  Errors propagate from Rho_From_Angles then Pseudo_Dielectric.
   function Pseudo_Dielectric_From_Angles
     (Psi, Phase, Ambient, Angle : Real) return P.Complex_Result;
   --  Uncertain forms use the types of Angles: one Measured number for each real input, in
   --  the order of the plain function (a complex input is its real part, then its imaginary
   --  part). Rho is the one correlation of every pair of inputs. The value has the bits of
   --  the plain result. Errors: Invalid_Input "std_dev" and "correlation" first, then the
   --  errors of the plain function. Gradient order: the Measured inputs.
   package Ang is new Ricemath_Thinfilm.Angles (Real);
   subtype Measured is Ang.Measured;
   subtype Measured_Complex is Ang.Measured_Complex;
   type Gradient6 is array (1 .. 6) of Real;
   --  Uncertain result of Pseudo_Dielectric: real and imaginary part, each with a gradient
   --  over r_p re, im, r_s re, im, ambient, angle.
   type Pseudo_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Re_Item : Ang.Output;
            Im_Item : Ang.Output;
            Re_Grad : Gradient6 := [others => 0.0];
            Im_Grad : Gradient6 := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;

   type Triple_Output is array (1 .. 3) of Ang.Output;
   type Triple_Gradient is array (1 .. 3) of Ang.Gradient;
   type Triple_Measured_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Items : Triple_Output;
            Grads : Triple_Gradient := [others => [others => 0.0]];

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Uncertain form of Pseudo_Dielectric. Inputs: r_p, r_s (complex), ambient, angle. The
   --  note is near_limit (ambient, angle) near a limit, then near_limit (r_s) when r_s is
   --  within 2 Std_Dev of 0, then near_limit (r_p) when r_p + r_s is. Errors and bits as the
   --  other uncertain forms of this package.
   function Pseudo_Dielectric
     (Rp, Rs         : Measured_Complex;
      Ambient, Angle : Measured;
      Rho            : Real := 0.0) return Pseudo_Measured_Result;

   --  Uncertain form of Ellipsometric_Angles. Inputs: r_p.re, r_p.im, r_s.re, r_s.im.
   --  The note is near_limit (r_p, r_s) when a modulus is within 2 Std_Dev of 0, and
   --  near_limit (delta) when the phase is near the cut of the negative real axis.
   function Ellipsometric_Angles
     (Rp_Re, Rp_Im, Rs_Re, Rs_Im : Measured; Rho : Real := 0.0)
      return Ang.Pair_Measured_Result;

   --  Uncertain form of Ellipsometric_Nsc. Inputs: psi, delta. The note is near_limit
   --  (psi) when psi is within 2 Std_Dev of 0 or pi/2.
   function Ellipsometric_Nsc
     (Psi, Phase : Measured; Rho : Real := 0.0) return Triple_Measured_Result;

   --  Uncertain form of Rho_From_Angles. Inputs: psi, delta. Outputs: the real and the
   --  imaginary part. The note is near_limit (psi) when psi is within 2 Std_Dev of 0 or pi/2.
   function Rho_From_Angles
     (Psi, Phase : Measured; Rho : Real := 0.0)
      return Ang.Pair_Measured_Result;

   --  Uncertain form of Pseudo_Dielectric_From_Angles. Inputs: psi, delta, ambient, angle.
   --  Outputs: the real and the imaginary part. The note is near_limit for the first input
   --  near a limit (psi, ambient, angle), or near_limit (psi) near the pole rho = -1.
   function Pseudo_Dielectric_From_Angles
     (Psi, Phase, Ambient, Angle : Measured; Rho : Real := 0.0)
      return Ang.Pair_Measured_Result;

end Ricemath_Thinfilm.Ellipsometry;
