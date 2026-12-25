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

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   subtype Vec is Ang.Gradient;

   --  Std_Dev and Rho checks, before any other work.
   function Check_Spread (U : Vec; N : Positive; Rho : Real) return Status is
   begin
      for I in 1 .. N loop
         if not Finite (U (I)) or else U (I) < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      if not Finite (Rho)
        or else Rho > 1.0
        or else Rho < -1.0
        or else Rho * Real (N - 1) < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      return (Ok => True);
   end Check_Spread;

   --  Square root of the variance: the full gradient and the matrix with 1 on the
   --  diagonal and Rho elsewhere.
   function Deviation (G, U : Vec; N : Positive; Rho : Real) return Real is
      Sum : Real := 0.0;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            Sum :=
              Sum
              + G (I) * U (I) * G (J) * U (J) * (if I = J then 1.0 else Rho);
         end loop;
      end loop;
      return Fn.Sqrt (Real'Max (Sum, 0.0));
   end Deviation;

   function Any_Spread (U : Vec; N : Positive) return Boolean is
   begin
      for I in 1 .. N loop
         if U (I) > 0.0 then
            return True;
         end if;
      end loop;
      return False;
   end Any_Spread;

   --  An output with the value of the plain result; unavailable when the deviation is not
   --  finite.
   function Build
     (Value : Real; G, U : Vec; N : Positive; Rho : Real; Nt : Ang.Note)
      return Ang.Output
   is
      Sd : constant Real := Deviation (G, U, N, Rho);
   begin
      if not Finite (Sd) then
         return Ang.Make_Unavailable ("the standard deviation is not finite");
      end if;
      return Ang.Make_Output (Value, Sd, Nt);
   end Build;

   function Near (Name : String) return Ang.Note
   is ((Kind => Ang.Near_Limit, Detail => To_Text (Name)));

   function Ellipsometric_Angles
     (Rp_Re, Rp_Im, Rs_Re, Rs_Im : Measured; Rho : Real := 0.0)
      return Ang.Pair_Measured_Result
   is
      U : constant Vec :=
        [Rp_Re.Std_Dev, Rp_Im.Std_Dev, Rs_Re.Std_Dev, Rs_Im.Std_Dev];
      S : constant Status := Check_Spread (U, 4, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         A     : constant Real := Rp_Re.Value;
         B     : constant Real := Rp_Im.Value;
         C     : constant Real := Rs_Re.Value;
         D     : constant Real := Rs_Im.Value;
         Plain : constant Pair_Result := Ellipsometric_Angles ((A, B), (C, D));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Mp   : constant Real := Fn.Sqrt (A * A + B * B);
            Ms   : constant Real := Fn.Sqrt (C * C + D * D);
            Zre  : constant Real := A * C + B * D;
            Zim  : constant Real := B * C - A * D;
            Den  : constant Real := Mp * Mp + Ms * Ms;
            Dmp  : constant Vec := [A / Mp, B / Mp, 0.0, 0.0];
            Dms  : constant Vec := [0.0, 0.0, C / Ms, D / Ms];
            Dre  : constant Vec := [C, D, A, B];
            Dim  : constant Vec := [-D, C, B, -A];
            Den2 : constant Real := Zre * Zre + Zim * Zim;
            Gp   : Vec;
            Gd   : Vec;
            Np   : Ang.Note := (others => <>);
            Nd   : Ang.Note := (others => <>);
            Any  : constant Boolean := Any_Spread (U, 4);
         begin
            for I in 1 .. 4 loop
               Gp (I) := (Ms * Dmp (I) - Mp * Dms (I)) / Den;
               Gd (I) := (Zre * Dim (I) - Zim * Dre (I)) / Den2;
            end loop;
            if Any and then Mp <= 2.0 * Deviation (Dmp, U, 4, Rho) then
               Np := Near ("r_p");
            elsif Any and then Ms <= 2.0 * Deviation (Dms, U, 4, Rho) then
               Np := Near ("r_s");
            end if;
            if Zre < 0.0
              and then Any
              and then abs Zim <= 2.0 * Deviation (Dim, U, 4, Rho)
            then
               Nd := Near ("delta");
            end if;
            declare
               Op : constant Ang.Output :=
                 Build (Plain.Value (1), Gp, U, 4, Rho, Np);
               Od : constant Ang.Output :=
                 Build (Plain.Value (2), Gd, U, 4, Rho, Nd);
            begin
               return (Ok => True, Items => [Op, Od], Grads => [Gp, Gd]);
            end;
         end;
      end;
   end Ellipsometric_Angles;

   function Ellipsometric_Nsc
     (Psi, Phase : Measured; Rho : Real := 0.0) return Triple_Measured_Result
   is
      U : constant Vec := [Psi.Std_Dev, Phase.Std_Dev, 0.0, 0.0];
      S : constant Status := Check_Spread (U, 2, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Triple_Result :=
           Ellipsometric_Nsc (Psi.Value, Phase.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Sn : constant Real := Fn.Sin (2.0 * Psi.Value);
            Cs : constant Real := Fn.Cos (2.0 * Psi.Value);
            Sd : constant Real := Fn.Sin (Phase.Value);
            Cd : constant Real := Fn.Cos (Phase.Value);
            G1 : constant Vec := [-2.0 * Sn, 0.0, 0.0, 0.0];
            G2 : constant Vec := [2.0 * Cs * Cd, -Sn * Sd, 0.0, 0.0];
            G3 : constant Vec := [2.0 * Cs * Sd, Sn * Cd, 0.0, 0.0];
            Nt : constant Ang.Note :=
              (if U (1) > 0.0
                 and then (Psi.Value - 2.0 * U (1) <= 0.0
                           or else Psi.Value + 2.0 * U (1) >= Pi * 0.5)
               then Near ("psi")
               else (others => <>));
            O1 : constant Ang.Output :=
              Build (Plain.Value (1), G1, U, 2, Rho, Nt);
            O2 : constant Ang.Output :=
              Build (Plain.Value (2), G2, U, 2, Rho, Nt);
            O3 : constant Ang.Output :=
              Build (Plain.Value (3), G3, U, 2, Rho, Nt);
         begin
            return
              (Ok    => True,
               Items => [O1, O2, O3],
               Grads =>
                 [[G1 (1), G1 (2), 0.0, 0.0],
                  [G2 (1), G2 (2), 0.0, 0.0],
                  [G3 (1), G3 (2), 0.0, 0.0]]);
         end;
      end;
   end Ellipsometric_Nsc;

   function Rho_From_Angles
     (Psi, Phase : Measured; Rho : Real := 0.0) return Ang.Pair_Measured_Result
   is
      U : constant Vec := [Psi.Std_Dev, Phase.Std_Dev, 0.0, 0.0];
      S : constant Status := Check_Spread (U, 2, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Complex_Result :=
           Rho_From_Angles (Psi.Value, Phase.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            T  : constant Real := Fn.Sin (Psi.Value) / Fn.Cos (Psi.Value);
            Sc : constant Real := 1.0 + T * T;
            Sd : constant Real := Fn.Sin (Phase.Value);
            Cd : constant Real := Fn.Cos (Phase.Value);
            Gr : constant Vec := [Sc * Cd, -T * Sd, 0.0, 0.0];
            Gi : constant Vec := [Sc * Sd, T * Cd, 0.0, 0.0];
            Nt : constant Ang.Note :=
              (if U (1) > 0.0
                 and then (Psi.Value - 2.0 * U (1) <= 0.0
                           or else Psi.Value + 2.0 * U (1) >= Pi * 0.5)
               then Near ("psi")
               else (others => <>));
         begin
            return
              (Ok    => True,
               Items =>
                 [Build (Plain.Value.Re, Gr, U, 2, Rho, Nt),
                  Build (Plain.Value.Im, Gi, U, 2, Rho, Nt)],
               Grads => [Gr, Gi]);
         end;
      end;
   end Rho_From_Angles;

   function Pseudo_Dielectric_From_Angles
     (Psi, Phase, Ambient, Angle : Measured; Rho : Real := 0.0)
      return Ang.Pair_Measured_Result
   is
      U : constant Vec :=
        [Psi.Std_Dev, Phase.Std_Dev, Ambient.Std_Dev, Angle.Std_Dev];
      V : constant Vec := [Psi.Value, Phase.Value, Ambient.Value, Angle.Value];
      S : constant Status := Check_Spread (U, 4, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Complex_Result :=
           Pseudo_Dielectric_From_Angles (V (1), V (2), V (3), V (4));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            --  rho = tan psi exp (i delta); eps = A^2 s^2 + A^2 s^2 t^2 g^2.
            T    : constant Real := Fn.Sin (V (1)) / Fn.Cos (V (1));
            Sc   : constant Real := 1.0 + T * T;
            Sd   : constant Real := Fn.Sin (V (2));
            Cd   : constant Real := Fn.Cos (V (2));
            Rr   : constant Real := T * Cd;
            Ri   : constant Real := T * Sd;
            --  d rho / d psi and d rho / d delta
            Dpr  : constant Real := Sc * Cd;
            Dpi  : constant Real := Sc * Sd;
            Ddr  : constant Real := -T * Sd;
            Ddi  : constant Real := T * Cd;
            --  g = (1 - rho) / (1 + rho)
            Dn   : constant Real := (1.0 + Rr) * (1.0 + Rr) + Ri * Ri;
            Gre  : constant Real := ((1.0 - Rr) * (1.0 + Rr) - Ri * Ri) / Dn;
            Gim  : constant Real := (-2.0 * Ri) / Dn;
            --  dg/drho = -2 / (1 + rho)^2 ; (1 + rho)^2 = (a, b)
            A2   : constant Real := (1.0 + Rr) * (1.0 + Rr) - Ri * Ri;
            B2   : constant Real := 2.0 * (1.0 + Rr) * Ri;
            D2   : constant Real := A2 * A2 + B2 * B2;
            Dgr  : constant Real := -2.0 * A2 / D2;
            Dgi  : constant Real := 2.0 * B2 / D2;
            --  d(g^2)/drho = 2 g dg/drho
            Hr   : constant Real := 2.0 * (Gre * Dgr - Gim * Dgi);
            Hi   : constant Real := 2.0 * (Gre * Dgi + Gim * Dgr);
            G2r  : constant Real := Gre * Gre - Gim * Gim;
            G2i  : constant Real := 2.0 * Gre * Gim;
            A    : constant Real := V (3);
            Sn   : constant Real := Fn.Sin (V (4));
            Cn   : constant Real := Fn.Cos (V (4));
            Tn   : constant Real := Sn / Cn;
            P    : constant Real := A * A * Sn * Sn;
            Q    : constant Real := P * Tn * Tn;
            Dpa  : constant Real := 2.0 * A * Sn * Sn;
            Dqa  : constant Real := Dpa * Tn * Tn;
            Dpt  : constant Real := 2.0 * A * A * Sn * Cn;
            Dqt  : constant Real :=
              A * A * (4.0 * Sn**3 / Cn + 2.0 * Sn**5 / Cn**3);
            --  d eps = dP + dQ g^2 + Q d(g^2)/drho d rho
            function Rho_Part (Dr, Di : Real) return Real
            is (Q * (Hr * Dr - Hi * Di));
            function Rho_Part_I (Dr, Di : Real) return Real
            is (Q * (Hr * Di + Hi * Dr));
            Er   : constant Vec :=
              [Rho_Part (Dpr, Dpi),
               Rho_Part (Ddr, Ddi),
               Dpa + Dqa * G2r,
               Dpt + Dqt * G2r];
            Ei   : constant Vec :=
              [Rho_Part_I (Dpr, Dpi),
               Rho_Part_I (Ddr, Ddi),
               Dqa * G2i,
               Dqt * G2i];
            --  1 + rho near zero: modulus against the spread of its two parts.
            Zr   : constant Vec := [Dpr, Ddr, 0.0, 0.0];
            Zi   : constant Vec := [Dpi, Ddi, 0.0, 0.0];
            Pole : constant Boolean :=
              Any_Spread (U, 4)
              and then Fn.Sqrt ((1.0 + Rr) * (1.0 + Rr) + Ri * Ri)
                       <= 2.0
                          * Fn.Sqrt
                              (Deviation (Zr, U, 4, Rho)
                               **2
                               + Deviation (Zi, U, 4, Rho)**2);
            Nt   : Ang.Note := (others => <>);
         begin
            if U (1) > 0.0
              and then (V (1) - 2.0 * U (1) <= 0.0
                        or else V (1) + 2.0 * U (1) >= Pi * 0.5)
            then
               Nt := Near ("psi");
            elsif U (3) > 0.0 and then V (3) - 2.0 * U (3) <= 0.0 then
               Nt := Near ("ambient");
            elsif U (4) > 0.0
              and then (V (4) - 2.0 * U (4) <= 0.0
                        or else V (4) + 2.0 * U (4) >= Pi * 0.5)
            then
               Nt := Near ("angle");
            elsif Pole then
               Nt := Near ("psi");
            end if;
            return
              (Ok    => True,
               Items =>
                 [Build (Plain.Value.Re, Er, U, 4, Rho, Nt),
                  Build (Plain.Value.Im, Ei, U, 4, Rho, Nt)],
               Grads => [Er, Ei]);
         end;
      end;
   end Pseudo_Dielectric_From_Angles;

   function Pseudo_Dielectric
     (Rp, Rs : Measured_Complex; Ambient, Angle : Measured; Rho : Real := 0.0)
      return Pseudo_Measured_Result
   is
      U   : constant Gradient6 :=
        [Rp.Re.Std_Dev,
         Rp.Im.Std_Dev,
         Rs.Re.Std_Dev,
         Rs.Im.Std_Dev,
         Ambient.Std_Dev,
         Angle.Std_Dev];
      V   : constant Gradient6 :=
        [Rp.Re.Value,
         Rp.Im.Value,
         Rs.Re.Value,
         Rs.Im.Value,
         Ambient.Value,
         Angle.Value];
      Bad : Boolean := False;

      function Dev (G : Gradient6) return Real is
         Sum : Real := 0.0;
      begin
         for I in G'Range loop
            for J in G'Range loop
               Sum :=
                 Sum
                 + G (I)
                   * U (I)
                   * G (J)
                   * U (J)
                   * (if I = J then 1.0 else Rho);
            end loop;
         end loop;
         return Fn.Sqrt (Real'Max (Sum, 0.0));
      end Dev;

      function Mul (A, B : Complex) return Complex
      is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

      function Div (A, B : Complex) return Complex is
         D : constant Real := B.Re * B.Re + B.Im * B.Im;
      begin
         return
           (Re => (A.Re * B.Re + A.Im * B.Im) / D,
            Im => (A.Im * B.Re - A.Re * B.Im) / D);
      end Div;
   begin
      for I in U'Range loop
         Bad := Bad or else not Finite (U (I)) or else U (I) < 0.0;
      end loop;
      if Bad then
         return
           (Ok      => False,
            Failure => Invalid ("std_dev", "must be finite and not negative"));
      elsif not Finite (Rho)
        or else Rho > 1.0
        or else Rho < -1.0
        or else Rho * 5.0 < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      declare
         Rpv   : constant Complex := (V (1), V (2));
         Rsv   : constant Complex := (V (3), V (4));
         Plain : constant Complex_Result :=
           Pseudo_Dielectric (Rpv, Rsv, V (5), V (6));
         Gr    : Gradient6 := [others => 0.0];
         Gi    : Gradient6 := [others => 0.0];
         Nt    : Ang.Note := (others => <>);
         Rr    : constant Complex := Div (Rpv, Rsv);
         Den   : constant Complex := (1.0 + Rr.Re, Rr.Im);
         G     : constant Complex := Div ((1.0 - Rr.Re, -Rr.Im), Den);
         G2    : constant Complex := Mul (G, G);
         Sn    : constant Real := Fn.Sin (V (6));
         Cn    : constant Real := Fn.Cos (V (6));
         Tn    : constant Real := Sn / Cn;
         Pp    : constant Real := V (5) * V (5) * Sn * Sn;
         Qq    : constant Real := Pp * Tn * Tn;
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         for J in 1 .. 6 loop
            declare
               function Unit (K : Positive) return Real
               is (if J = K then 1.0 else 0.0);
               Drp  : constant Complex := (Unit (1), Unit (2));
               Drs  : constant Complex := (Unit (3), Unit (4));
               Mrs  : constant Complex := Mul (Rr, Drs);
               Num  : constant Complex := (Drp.Re - Mrs.Re, Drp.Im - Mrs.Im);
               Dr   : constant Complex := Div (Num, Rsv);
               Den2 : constant Complex := Mul (Den, Den);
               Dg0  : constant Complex := Div (Dr, Den2);
               Dg   : constant Complex := (-2.0 * Dg0.Re, -2.0 * Dg0.Im);
               Gdg  : constant Complex := Mul (G, Dg);
               Dg2  : constant Complex := (2.0 * Gdg.Re, 2.0 * Gdg.Im);
               Dp   : constant Real :=
                 2.0
                 * V (5)
                 * Sn
                 * Sn
                 * Unit (5)
                 + 2.0 * V (5) * V (5) * Sn * Cn * Unit (6);
               Dq   : constant Real :=
                 Dp * Tn * Tn + Pp * 2.0 * Tn * (1.0 + Tn * Tn) * Unit (6);
            begin
               Gr (J) := Dp + Dq * G2.Re + Qq * Dg2.Re;
               Gi (J) := Dq * G2.Im + Qq * Dg2.Im;
            end;
         end loop;
         declare
            --  modulus of a complex combination against the spread of its two parts
            function Near_Zero
              (Zr, Zi : Gradient6; Mr, Mi : Real) return Boolean
            is ((for some I in U'Range => U (I) > 0.0)
                and then Fn.Sqrt (Mr * Mr + Mi * Mi)
                         <= 2.0 * Fn.Sqrt (Dev (Zr)**2 + Dev (Zi)**2));
            Rs_Re : constant Gradient6 := [0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
            Rs_Im : constant Gradient6 := [0.0, 0.0, 0.0, 1.0, 0.0, 0.0];
            Sm_Re : constant Gradient6 := [1.0, 0.0, 1.0, 0.0, 0.0, 0.0];
            Sm_Im : constant Gradient6 := [0.0, 1.0, 0.0, 1.0, 0.0, 0.0];
         begin
            if U (5) > 0.0 and then V (5) - 2.0 * U (5) <= 0.0 then
               Nt := Near ("ambient");
            elsif U (6) > 0.0
              and then (V (6) - 2.0 * U (6) <= 0.0
                        or else V (6) + 2.0 * U (6) >= Pi * 0.5)
            then
               Nt := Near ("angle");
            elsif Near_Zero (Rs_Re, Rs_Im, V (3), V (4)) then
               Nt := Near ("r_s");
            elsif Near_Zero (Sm_Re, Sm_Im, V (1) + V (3), V (2) + V (4)) then
               Nt := Near ("r_p");
            end if;
         end;
         declare
            Sr : constant Real := Dev (Gr);
            Si : constant Real := Dev (Gi);
         begin
            return
              (Ok      => True,
               Re_Item =>
                 (if Finite (Sr)
                  then Ang.Make_Output (Plain.Value.Re, Sr, Nt)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Im_Item =>
                 (if Finite (Si)
                  then Ang.Make_Output (Plain.Value.Im, Si, Nt)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Re_Grad => Gr,
               Im_Grad => Gi);
         end;
      end;
   end Pseudo_Dielectric;

end Ricemath_Thinfilm.Ellipsometry;
