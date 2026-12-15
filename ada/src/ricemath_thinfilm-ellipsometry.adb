with Ada.Numerics, Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Ellipsometry
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   use P;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi_64 : constant Long_Float := Ada.Numerics.Pi;
   Pi    : constant Real := Real (Pi_64);
   function Finite (V : Real) return Boolean
   is (V - V = 0.0);
   function Check_Finite (Name : String; V : Real) return Status
   is (if Finite (V)
       then (Ok => True)
       else (Ok => False, Failure => Invalid (Name, "must be finite")));
   function Check_Coefficients (Rp, Rs : Complex) return Status is
   begin
      if not Is_Finite (Rp) then
         return (Ok => False, Failure => Invalid ("r_p", "must be finite"));
      elsif not Is_Finite (Rs) then
         return (Ok => False, Failure => Invalid ("r_s", "must be finite"));
      end if;
      return (Ok => True);
   end Check_Coefficients;
   function Check_Angles (Psi, Phase : Real) return Status is
      S : constant Status := Check_Finite ("psi", Psi);
   begin
      if not S.Ok then
         return S;
      elsif Psi < 0.0 or else Psi >= Pi * 0.5 then
         return
           (Ok => False, Failure => Invalid ("psi", "must be in [0, pi/2)"));
      end if;
      return Check_Finite ("delta", Phase);
   end Check_Angles;
   --  Scaled Euclidean norm preserves coefficients whose squares underflow.
   function Hypot (Z : Complex) return Real is
      Big   : constant Real := Real'Max (abs Z.Re, abs Z.Im);
      Small : constant Real := Real'Min (abs Z.Re, abs Z.Im);
   begin
      if Big = 0.0 then
         return Big;
      end if;
      return Big * Fn.Sqrt (1.0 + (Small / Big) * (Small / Big));
   end Hypot;
   --  Ada rejects (0,0); Rust atan2 retains the signs of both zeros.
   function Atan2 (Y, X : Real) return Real is
   begin
      if Y > Real'Last then
         return (if X > Real'Last then Pi * 0.25 else Pi * 0.5);
      elsif X > Real'Last then
         return 0.0;
      elsif Y = 0.0 then
         if X < 0.0 or else (X = 0.0 and then 1.0 / X < 0.0) then
            return (if 1.0 / Y < 0.0 then -Pi else Pi);
         end if;
         return Y;
      end if;
      return Fn.Arctan (Y, X);
   end Atan2;
   function Ellipsometric_Angles (Rp, Rs : Complex) return Pair_Result is
      S                  : constant Status := Check_Coefficients (Rp, Rs);
      Mp, Ms, Psi, Phase : Real;
      W                  : Complex;
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      Mp := Hypot (Rp);
      Ms := Hypot (Rs);
      if Mp = 0.0 or else Ms = 0.0 then
         return
           (Ok      => False,
            Failure => No_Value_Error ("a reflection coefficient is 0"));
      end if;
      Psi := Atan2 (Mp, Ms);
      W := Complex'(Rp.Re / Mp, Rp.Im / Mp) * Conj ((Rs.Re / Ms, Rs.Im / Ms));
      Phase := Atan2 (W.Im, W.Re);
      return (Ok => True, Value => [Psi, Phase]);
   end Ellipsometric_Angles;
   function Pseudo_Dielectric
     (Rp, Rs : Complex; Ambient, Angle : Real) return Complex_Result
   is
      S                     : Status := Check_Coefficients (Rp, Rs);
      One                   : constant Complex := (1.0, 0.0);
      Rho, G                : Complex;
      Sn, Cs, Sn_A, Tangent : Real;
   begin
      if S.Ok then
         S := Check_Positive ("ambient", Ambient);
      end if;
      if S.Ok then
         S := Check_Finite ("angle", Angle);
      end if;
      if S.Ok and then not (Angle > 0.0 and then Angle < Pi * 0.5) then
         S :=
           (Ok      => False,
            Failure =>
              Invalid ("angle", "must be greater than 0 and less than pi/2"));
      end if;
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      Rho := Rp / Rs;
      G := (One - Rho) / (One + Rho);
      Sn := Fn.Sin (Angle);
      Cs := Fn.Cos (Angle);
      Sn_A := Sn * Ambient;
      Tangent := Sn / Cs;
      return
        Complex_Value
          (Scale (One + Scale (G * G, Tangent * Tangent), Sn_A * Sn_A));
   end Pseudo_Dielectric;
   function Stack_Ellipsometric_Angles
     (Ambient           : Real;
      Layers            : St.Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Pair_Result
   is
      Rp : constant Complex_Result :=
        St.Stack_Reflection
          (Ty.P, Ambient, Layers, Substrate, Wavelength, Angle);
      Rs : Complex_Result;
   begin
      if not Rp.Ok then
         return (Ok => False, Failure => Rp.Failure);
      end if;
      Rs :=
        St.Stack_Reflection
          (Ty.S, Ambient, Layers, Substrate, Wavelength, Angle);
      if not Rs.Ok then
         return (Ok => False, Failure => Rs.Failure);
      end if;
      return Ellipsometric_Angles (Rp.Value, Rs.Value);
   end Stack_Ellipsometric_Angles;
   function Rho_From_Angles (Psi, Phase : Real) return Complex_Result is
      S       : constant Status := Check_Angles (Psi, Phase);
      Tangent : Real;
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      Tangent := Fn.Sin (Psi) / Fn.Cos (Psi);
      return
        Complex_Value ((Tangent * Fn.Cos (Phase), Tangent * Fn.Sin (Phase)));
   end Rho_From_Angles;
   function Ellipsometric_Nsc (Psi, Phase : Real) return Triple_Result is
      S           : constant Status := Check_Angles (Psi, Phase);
      Twice, Sine : Real;
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      Twice := 2.0 * Psi;
      Sine := Fn.Sin (Twice);
      return
        (Ok    => True,
         Value =>
           [Fn.Cos (Twice), Sine * Fn.Cos (Phase), Sine * Fn.Sin (Phase)]);
   end Ellipsometric_Nsc;
   function Pseudo_Dielectric_From_Angles
     (Psi, Phase, Ambient, Angle : Real) return Complex_Result
   is
      Rho : constant Complex_Result := Rho_From_Angles (Psi, Phase);
   begin
      if not Rho.Ok then
         return Rho;
      end if;
      return Pseudo_Dielectric (Rho.Value, (1.0, 0.0), Ambient, Angle);
   end Pseudo_Dielectric_From_Angles;
end Ricemath_Thinfilm.Ellipsometry;
