--  Ellipsometry uses dimensionless indices and coefficients. All angles are radians.
with Ricemath_Thinfilm.Plane_Interface, Ricemath_Thinfilm.Stack;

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
end Ricemath_Thinfilm.Ellipsometry;
