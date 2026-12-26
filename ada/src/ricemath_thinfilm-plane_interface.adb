with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Plane_Interface
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   use type Ty.Polarization;

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi_64    : constant Long_Float := Ada.Numerics.Pi;
   Pi       : constant Real := Real (Pi_64);
   Not_Fin  : constant String := "must be finite";
   Not_Real : constant String :=
     "the result is not a finite value of the type";

   function Finite (V : Real) return Boolean
   is (V - V = 0.0);

   function Is_Finite (A : Complex) return Boolean
   is (Finite (A.Re) and then Finite (A.Im));

   function "+" (A, B : Complex) return Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "-" (A, B : Complex) return Complex
   is (Re => A.Re - B.Re, Im => A.Im - B.Im);

   function "-" (A : Complex) return Complex
   is (Re => -A.Re, Im => -A.Im);

   function "*" (A, B : Complex) return Complex
   is (Re => (A.Re * B.Re) - (A.Im * B.Im),
       Im => (A.Re * B.Im) + (A.Im * B.Re));

   --  Smith division, as the Rust Complex::div.
   function "/" (A, B : Complex) return Complex is
   begin
      if abs B.Re >= abs B.Im then
         declare
            R   : constant Real := B.Im / B.Re;
            Den : constant Real := B.Re + (B.Im * R);
         begin
            return
              (Re => (A.Re + (A.Im * R)) / Den,
               Im => (A.Im - (A.Re * R)) / Den);
         end;
      end if;
      declare
         R   : constant Real := B.Re / B.Im;
         Den : constant Real := (B.Re * R) + B.Im;
      begin
         return
           (Re => ((A.Re * R) + A.Im) / Den, Im => ((A.Im * R) - A.Re) / Den);
      end;
   end "/";

   function Scale (A : Complex; S : Real) return Complex
   is (Re => A.Re * S, Im => A.Im * S);

   function Conj (A : Complex) return Complex
   is (Re => A.Re, Im => -A.Im);

   function Norm_Sqr (A : Complex) return Real
   is ((A.Re * A.Re) + (A.Im * A.Im));

   --  sqrt (x^2 + y^2) without early overflow.
   function Hypot (X, Y : Real) return Real is
      Big   : constant Real := Real'Max (abs X, abs Y);
      Small : constant Real := Real'Min (abs X, abs Y);
   begin
      if Big = 0.0 or else not Finite (Big) then
         return Big;
      end if;
      declare
         R : constant Real := Small / Big;
      begin
         return Big * Fn.Sqrt (1.0 + (R * R));
      end;
   end Hypot;

   --  Principal square root; the sign of Im follows the sign of the input Im.
   function Csqrt (A : Complex) return Complex is
      X : constant Real := A.Re;
      Y : constant Real := A.Im;
   begin
      if X = 0.0 and then Y = 0.0 then
         return (Re => 0.0, Im => Y);
      end if;
      declare
         M : constant Real := Hypot (X, Y);
      begin
         if X >= 0.0 then
            declare
               T : constant Real := Fn.Sqrt ((M + X) * 0.5);
            begin
               return (Re => T, Im => Y / (T * 2.0));
            end;
         end if;
         declare
            T  : constant Real := Fn.Sqrt ((M - X) * 0.5);
            Im : constant Real :=
              (if Y < 0.0 or else (Y = 0.0 and then 1.0 / Y < 0.0)
               then -T
               else T);
         begin
            return (Re => (abs Y) / (T * 2.0), Im => Im);
         end;
      end;
   end Csqrt;

   --  exp (i z) = exp (-Im) (cos Re + i sin Re).
   function Cis (A : Complex) return Complex is
      E : constant Real := Fn.Exp (-A.Im);
   begin
      return (Re => E * Fn.Cos (A.Re), Im => E * Fn.Sin (A.Re));
   end Cis;

   function Check_Finite (Name : String; V : Real) return Status
   is (if Finite (V)
       then (Ok => True)
       else (Ok => False, Failure => Invalid (Name, Not_Fin)));

   function Check_Positive (Name : String; V : Real) return Status is
      S : constant Status := Check_Finite (Name, V);
   begin
      if not S.Ok or else V > 0.0 then
         return S;
      end if;
      return
        (Ok => False, Failure => Invalid (Name, "must be greater than 0"));
   end Check_Positive;

   function Check_Non_Negative (Name : String; V : Real) return Status is
      S : constant Status := Check_Finite (Name, V);
   begin
      if not S.Ok or else V >= 0.0 then
         return S;
      end if;
      return (Ok => False, Failure => Invalid (Name, "must be at least 0"));
   end Check_Non_Negative;

   function Check_Index (Name : String; V : Complex) return Status is
      S : constant Status := Check_Positive (Name, V.Re);
   begin
      return (if S.Ok then Check_Non_Negative (Name, V.Im) else S);
   end Check_Index;

   function Real_Value (V : Real) return Result
   is (if Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => No_Value_Error (Not_Real)));

   function Complex_Value (Z : Complex) return Complex_Result
   is (if Is_Finite (Z)
       then (Ok => True, Value => Z)
       else (Ok => False, Failure => No_Value_Error (Not_Real)));

   function Q_Of (N : Complex; Xi : Real) return Complex is
      A : constant Complex := (Re => N.Re - Xi, Im => N.Im);
      B : constant Complex := (Re => N.Re + Xi, Im => N.Im);
      Q : constant Complex := Csqrt (A * B);
   begin
      if Q.Im < 0.0 or else (Q.Im /= 0.0 and then Q.Re < 0.0) then
         return -Q;
      end if;
      return Q;
   end Q_Of;

   function Coefficients
     (Pol : Polarization; Ni, Nt : Complex; Xi : Real) return Coefficient_Pair
   is
      Qi : constant Complex := Q_Of (Ni, Xi);
      Qt : constant Complex := Q_Of (Nt, Xi);
   begin
      if Pol = Ty.S then
         declare
            Den : constant Complex := Qi + Qt;
         begin
            return (R => (Qi - Qt) / Den, T => Scale (Qi, 2.0) / Den);
         end;
      end if;
      declare
         U   : constant Complex := (Nt * Nt) * Qi;
         V   : constant Complex := (Ni * Ni) * Qt;
         Den : constant Complex := U + V;
      begin
         return (R => (U - V) / Den, T => Scale ((Ni * Nt) * Qi, 2.0) / Den);
      end;
   end Coefficients;

   function Flux (Pol : Polarization; N, Q : Complex) return Real is
      Z : constant Complex := (N * Conj (Q)) / Conj (N);
   begin
      return (if Pol = Ty.S then Q.Re else Z.Re);
   end Flux;

   function Power_Transmittance
     (Pol : Polarization; T, Ni, Nt : Complex; Xi : Real) return Result
   is
      Fi : constant Real := Flux (Pol, Ni, Q_Of (Ni, Xi));
   begin
      if Fi > 0.0 then
         return
           Real_Value (Norm_Sqr (T) * (Flux (Pol, Nt, Q_Of (Nt, Xi)) / Fi));
      end if;
      return
        (Ok      => False,
         Failure => No_Value_Error ("no energy flux in the incident medium"));
   end Power_Transmittance;

   function Check_Interface
     (Incident, Transmitted : Complex; Xi : Real) return Status
   is
      S : Status := Check_Index ("incident", Incident);
   begin
      if S.Ok then
         S := Check_Index ("transmitted", Transmitted);
      end if;
      if S.Ok then
         S := Check_Non_Negative ("tangential_index", Xi);
      end if;
      return S;
   end Check_Interface;

   function Fail (S : Status) return Complex_Result
   is (Ok => False, Failure => S.Failure);

   function Fail (S : Status) return Result
   is (Ok => False, Failure => S.Failure);

   function Normal_Index (Index : Complex; Xi : Real) return Complex_Result is
      S : Status := Check_Index ("index", Index);
   begin
      if S.Ok then
         S := Check_Non_Negative ("tangential_index", Xi);
      end if;
      return (if S.Ok then Complex_Value (Q_Of (Index, Xi)) else Fail (S));
   end Normal_Index;

   function Fresnel_Reflection
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Complex_Result
   is
      S : constant Status := Check_Interface (Incident, Transmitted, Xi);
   begin
      if not S.Ok then
         return Fail (S);
      end if;
      return Complex_Value (Coefficients (Pol, Incident, Transmitted, Xi).R);
   end Fresnel_Reflection;

   function Fresnel_Transmission
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Complex_Result
   is
      S : constant Status := Check_Interface (Incident, Transmitted, Xi);
   begin
      if not S.Ok then
         return Fail (S);
      end if;
      return Complex_Value (Coefficients (Pol, Incident, Transmitted, Xi).T);
   end Fresnel_Transmission;

   function Interface_Reflectance
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Result
   is
      S : constant Status := Check_Interface (Incident, Transmitted, Xi);
   begin
      if not S.Ok then
         return Fail (S);
      end if;
      return
        Real_Value
          (Norm_Sqr (Coefficients (Pol, Incident, Transmitted, Xi).R));
   end Interface_Reflectance;

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   subtype Vec5 is Interface_Gradient;

   function Spread_Status (U : Vec5; Rho : Real) return Status is
   begin
      for I in Vec5'Range loop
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
        or else Rho * 4.0 < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      return (Ok => True);
   end Spread_Status;

   --  Square root of the variance of the sum of G (I) x (I): the full gradient and the
   --  matrix with 1 on the diagonal and Rho elsewhere.
   function Deviation (G, U : Vec5; Rho : Real) return Real is
      Sum : Real := 0.0;
   begin
      for I in Vec5'Range loop
         for J in Vec5'Range loop
            Sum :=
              Sum
              + G (I) * U (I) * G (J) * U (J) * (if I = J then 1.0 else Rho);
         end loop;
      end loop;
      return Fn.Sqrt (Real'Max (Sum, 0.0));
   end Deviation;

   function Input_Name (I : Positive) return String
   is (case I is
         when 1      => "incident.re",
         when 2      => "incident.im",
         when 3      => "transmitted.re",
         when 4      => "transmitted.im",
         when others => "tangential_index");

   --  d q = (n dn - xi dxi) / q; 0 when the numerator is 0.
   function Root_Slope (N, Q, Dn : Complex; Xi, Dx : Real) return Complex is
      Top : constant Complex := N * Dn - (Re => Xi * Dx, Im => 0.0);
   begin
      if abs Top.Re + abs Top.Im <= 0.0 then
         return (Re => 0.0, Im => 0.0);
      elsif Norm_Sqr (Q) <= 0.0 then
         return (Re => Real'Last, Im => Real'Last);
      end if;
      return Top / Q;
   end Root_Slope;

   --  Slope of the reflectance 2 Re (conj (r) dr) in input J, from the mathematical
   --  formulas of the coefficients.
   function Reflectance_Slope
     (Pol : Polarization; Ni, Nt : Complex; Xi : Real; J : Positive)
      return Real
   is
      function Unit (K : Positive) return Real
      is (if J = K then 1.0 else 0.0);
      Dni          : constant Complex := (Re => Unit (1), Im => Unit (2));
      Dnt          : constant Complex := (Re => Unit (3), Im => Unit (4));
      Qi           : constant Complex := Q_Of (Ni, Xi);
      Qt           : constant Complex := Q_Of (Nt, Xi);
      Dqi          : constant Complex :=
        Root_Slope (Ni, Qi, Dni, Xi, Unit (5));
      Dqt          : constant Complex :=
        Root_Slope (Nt, Qt, Dnt, Xi, Unit (5));
      U, Du, Z, Dz : Complex;
   begin
      if Pol = Ty.S then
         U := Qi;
         Du := Dqi;
         Z := Qt;
         Dz := Dqt;
      else
         U := (Nt * Nt) * Qi;
         Du := Scale (Nt * Dnt * Qi, 2.0) + (Nt * Nt) * Dqi;
         Z := (Ni * Ni) * Qt;
         Dz := Scale (Ni * Dni * Qt, 2.0) + (Ni * Ni) * Dqt;
      end if;
      declare
         Den : constant Complex := U + Z;
         Dd  : constant Complex := Du + Dz;
         R   : constant Complex := (U - Z) / Den;
         Dr  : constant Complex := ((Du - Dz) - R * Dd) / Den;
      begin
         declare
            Prod : constant Complex := Conj (R) * Dr;
         begin
            return 2.0 * Prod.Re;
         end;
      end;
   end Reflectance_Slope;

   --  Slope of the flux factor of the medium N with root Q, as src/uncertain/interface.rs.
   function Flux_Slope (Pol : Polarization; N, Q, Dn, Dq : Complex) return Real
   is
   begin
      if Pol = Ty.S then
         return Dq.Re;
      end if;
      declare
         Num  : constant Complex := N * Conj (Q);
         Dnum : constant Complex := Dn * Conj (Q) + N * Conj (Dq);
         Top  : constant Complex := Dnum * Conj (N) - Num * Conj (Dn);
         Q2   : constant Complex := Conj (N) * Conj (N);
         Res  : constant Complex := Top / Q2;
      begin
         return Res.Re;
      end;
   end Flux_Slope;

   --  Slope of r (or of t) in input J, from the mathematical formulas of the coefficients.
   function Amplitude_Slope
     (Pol          : Polarization;
      Ni, Nt       : Complex;
      Xi           : Real;
      J            : Positive;
      Transmission : Boolean) return Complex
   is
      function Unit (K : Positive) return Real
      is (if J = K then 1.0 else 0.0);
      Dni                    : constant Complex :=
        (Re => Unit (1), Im => Unit (2));
      Dnt                    : constant Complex :=
        (Re => Unit (3), Im => Unit (4));
      Qi                     : constant Complex := Q_Of (Ni, Xi);
      Qt                     : constant Complex := Q_Of (Nt, Xi);
      Dqi                    : constant Complex :=
        Root_Slope (Ni, Qi, Dni, Xi, Unit (5));
      Dqt                    : constant Complex :=
        Root_Slope (Nt, Qt, Dnt, Xi, Unit (5));
      U, Du, Z, Dz, Num, Dnm : Complex;
   begin
      if Pol = Ty.S then
         U := Qi;
         Du := Dqi;
         Z := Qt;
         Dz := Dqt;
         Num := Scale (Qi, 2.0);
         Dnm := Scale (Dqi, 2.0);
      else
         U := (Nt * Nt) * Qi;
         Du := Scale (Nt * Dnt * Qi, 2.0) + (Nt * Nt) * Dqi;
         Z := (Ni * Ni) * Qt;
         Dz := Scale (Ni * Dni * Qt, 2.0) + (Ni * Ni) * Dqt;
         Num := Scale (Ni * Nt * Qi, 2.0);
         Dnm := Scale ((Dni * Nt + Ni * Dnt) * Qi + Ni * Nt * Dqi, 2.0);
      end if;
      declare
         Den : constant Complex := U + Z;
         Dd  : constant Complex := Du + Dz;
         R   : constant Complex := (U - Z) / Den;
         T   : constant Complex := Num / Den;
      begin
         if Transmission then
            return (Dnm - T * Dd) / Den;
         end if;
         return ((Du - Dz) - R * Dd) / Den;
      end;
   end Amplitude_Slope;

   --  Slope of the transmittance |t|^2 f_t / f_i in input J.
   function Transmittance_Slope
     (Pol : Polarization; Ni, Nt : Complex; Xi : Real; J : Positive)
      return Real
   is
      function Unit (K : Positive) return Real
      is (if J = K then 1.0 else 0.0);
      Dni : constant Complex := (Re => Unit (1), Im => Unit (2));
      Dnt : constant Complex := (Re => Unit (3), Im => Unit (4));
      Qi  : constant Complex := Q_Of (Ni, Xi);
      Qt  : constant Complex := Q_Of (Nt, Xi);
      Dqi : constant Complex := Root_Slope (Ni, Qi, Dni, Xi, Unit (5));
      Dqt : constant Complex := Root_Slope (Nt, Qt, Dnt, Xi, Unit (5));
      T   : constant Complex := Coefficients (Pol, Ni, Nt, Xi).T;
      Dt  : constant Complex := Amplitude_Slope (Pol, Ni, Nt, Xi, J, True);
      Fi  : constant Real := Flux (Pol, Ni, Qi);
      Ft  : constant Real := Flux (Pol, Nt, Qt);
      Dfi : constant Real := Flux_Slope (Pol, Ni, Qi, Dni, Dqi);
      Dft : constant Real := Flux_Slope (Pol, Nt, Qt, Dnt, Dqt);
      Pr  : constant Complex := Conj (T) * Dt;
   begin
      return
        2.0
        * Pr.Re
        * (Ft / Fi)
        + Norm_Sqr (T) * (Dft / Fi - (Ft / Fi) * (Dfi / Fi));
   end Transmittance_Slope;

   --  Shared body of the uncertain Fresnel_Reflection and Fresnel_Transmission.
   function Amplitude_Form
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real;
      Transmission          : Boolean) return Complex_Measured_Result
   is
      U : constant Vec5 :=
        [Incident.Re.Std_Dev,
         Incident.Im.Std_Dev,
         Transmitted.Re.Std_Dev,
         Transmitted.Im.Std_Dev,
         Xi.Std_Dev];
      V : constant Vec5 :=
        [Incident.Re.Value,
         Incident.Im.Value,
         Transmitted.Re.Value,
         Transmitted.Im.Value,
         Xi.Value];
      S : constant Status := Spread_Status (U, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Ni    : constant Complex := (Re => V (1), Im => V (2));
         Nt    : constant Complex := (Re => V (3), Im => V (4));
         Plain : constant Complex_Result :=
           (if Transmission
            then Fresnel_Transmission (Pol, Ni, Nt, V (5))
            else Fresnel_Reflection (Pol, Ni, Nt, V (5)));
         Gr    : Vec5 := [others => 0.0];
         Gi    : Vec5 := [others => 0.0];
         Note  : Ang.Note := (others => <>);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         for I in Vec5'Range loop
            declare
               D : constant Complex :=
                 Amplitude_Slope (Pol, Ni, Nt, V (5), I, Transmission);
            begin
               Gr (I) := D.Re;
               Gi (I) := D.Im;
            end;
         end loop;
         for Side in 0 .. 1 loop
            declare
               Np  : constant Positive := 1 + 2 * Side;
               Kp  : constant Positive := 2 + 2 * Side;
               Gap : Vec5 := [others => 0.0];
               Sd  : Real;
               Ksd : constant Real := U (Kp);
            begin
               Gap (Np) := 1.0;
               Gap (5) := -1.0;
               Sd := Deviation (Gap, U, Rho);
               if (V (5) > 0.0 or else U (5) > 0.0)
                 and then (Sd > 0.0 or else Ksd > 0.0)
                 and then abs (V (Np) - V (5)) <= 2.0 * Sd
                 and then V (Kp) <= 2.0 * Ksd
               then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         ((if Side = 0
                           then "incident/index and tangential_index have a "
                           else "transmitted and tangential_index have a ")
                          & "direction-dependent derivative"));
               end if;
            end;
         end loop;
         for I in Vec5'Range loop
            if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
               Note :=
                 (Kind => Ang.Near_Limit, Detail => To_Text (Input_Name (I)));
               exit;
            end if;
         end loop;
         declare
            Sr   : constant Real := Deviation (Gr, U, Rho);
            Si   : constant Real := Deviation (Gi, U, Rho);
            Ok_R : constant Boolean := Finite (Sr);
            Ok_I : constant Boolean := Finite (Si);
         begin
            if not Ok_R and then not Ok_I then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error
                      ("index/tangential_index has no finite single derivative"));
            end if;
            return
              (Ok      => True,
               Re_Item =>
                 (if Ok_R
                  then Ang.Make_Output (Plain.Value.Re, Sr, Note)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Im_Item =>
                 (if Ok_I
                  then Ang.Make_Output (Plain.Value.Im, Si, Note)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Re_Grad => Gr,
               Im_Grad => Gi);
         end;
      end;
   end Amplitude_Form;

   function Fresnel_Reflection
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Complex_Measured_Result
   is (Amplitude_Form (Pol, Incident, Transmitted, Xi, Rho, False));

   function Fresnel_Transmission
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Complex_Measured_Result
   is (Amplitude_Form (Pol, Incident, Transmitted, Xi, Rho, True));

   function Power_Form
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real;
      Transmittance         : Boolean) return Interface_Measured_Result
   is
      U : constant Vec5 :=
        [Incident.Re.Std_Dev,
         Incident.Im.Std_Dev,
         Transmitted.Re.Std_Dev,
         Transmitted.Im.Std_Dev,
         Xi.Std_Dev];
      V : constant Vec5 :=
        [Incident.Re.Value,
         Incident.Im.Value,
         Transmitted.Re.Value,
         Transmitted.Im.Value,
         Xi.Value];
      S : constant Status := Spread_Status (U, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           (if Transmittance
            then
              Interface_Transmittance
                (Pol,
                 (Re => V (1), Im => V (2)),
                 (Re => V (3), Im => V (4)),
                 V (5))
            else
              Interface_Reflectance
                (Pol,
                 (Re => V (1), Im => V (2)),
                 (Re => V (3), Im => V (4)),
                 V (5)));
         G     : Vec5 := [others => 0.0];
         Note  : Ang.Note := (others => <>);
         Any   : Boolean := False;
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         for I in Vec5'Range loop
            if Transmittance then
               G (I) :=
                 Transmittance_Slope
                   (Pol,
                    (Re => V (1), Im => V (2)),
                    (Re => V (3), Im => V (4)),
                    V (5),
                    I);
            else
               G (I) :=
                 Reflectance_Slope
                   (Pol,
                    (Re => V (1), Im => V (2)),
                    (Re => V (3), Im => V (4)),
                    V (5),
                    I);
            end if;
            Any := Any or else U (I) > 0.0;
         end loop;
         --  The gap n - xi of each side: no single derivative inside it.
         for Side in 0 .. 1 loop
            declare
               Np  : constant Positive := 1 + 2 * Side;
               Kp  : constant Positive := 2 + 2 * Side;
               Gap : Vec5 := [others => 0.0];
               Sd  : Real;
               Ksd : constant Real := U (Kp);
            begin
               Gap (Np) := 1.0;
               Gap (5) := -1.0;
               Sd := Deviation (Gap, U, Rho);
               if (V (5) > 0.0 or else U (5) > 0.0)
                 and then (Sd > 0.0 or else Ksd > 0.0)
                 and then abs (V (Np) - V (5)) <= 2.0 * Sd
                 and then V (Kp) <= 2.0 * Ksd
               then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         ((if Side = 0
                           then "incident/index and tangential_index have a "
                           else "transmitted and tangential_index have a ")
                          & "direction-dependent derivative"));
               end if;
            end;
         end loop;
         for I in Vec5'Range loop
            if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
               Note :=
                 (Kind => Ang.Near_Limit, Detail => To_Text (Input_Name (I)));
               exit;
            end if;
         end loop;
         declare
            Sd : constant Real := Deviation (G, U, Rho);
         begin
            if not Finite (Sd) then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
            end if;
            return
              (Ok   => True,
               Item => Ang.Make_Output (Plain.Value, Sd, Note),
               Grad => G);
         end;
      end;
   end Power_Form;

   function Interface_Reflectance
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Interface_Measured_Result
   is (Power_Form (Pol, Incident, Transmitted, Xi, Rho, False));

   function Interface_Transmittance
     (Pol                   : Polarization;
      Incident, Transmitted : Measured_Complex;
      Xi                    : Measured;
      Rho                   : Real := 0.0) return Interface_Measured_Result
   is (Power_Form (Pol, Incident, Transmitted, Xi, Rho, True));

   function Normal_Index
     (Index : Measured_Complex; Xi : Measured; Rho : Real := 0.0)
      return Index_Measured_Result
   is
      U   : constant Index_Gradient :=
        [Index.Re.Std_Dev, Index.Im.Std_Dev, Xi.Std_Dev];
      V   : constant Index_Gradient :=
        [Index.Re.Value, Index.Im.Value, Xi.Value];
      procedure Check_Inputs (Failure : out Error; Bad : out Boolean) is
         Neg : Boolean := False;
      begin
         for I in U'Range loop
            Neg := Neg or else not Finite (U (I)) or else U (I) < 0.0;
         end loop;
         Bad := True;
         if Neg then
            Failure :=
              Invalid ("std_dev", "must be finite and not negative");
         elsif not Finite (Rho)
           or else Rho > 1.0
           or else Rho < -1.0
           or else Rho * 2.0 < -1.0
         then
            Failure := Invalid ("correlation", "not a correlation matrix");
         else
            Failure := No_Value_Error ("none");
            Bad := False;
         end if;
      end Check_Inputs;

      Failure : Error;
      Bad     : Boolean;
   begin
      Check_Inputs (Failure, Bad);
      if Bad then
         return (Ok => False, Failure => Failure);
      end if;
      declare
         N     : constant Complex := (Re => V (1), Im => V (2));
         Plain : constant Complex_Result := Normal_Index (N, V (3));
         Q     : constant Complex := Q_Of (N, V (3));
         Gr    : Index_Gradient := [others => 0.0];
         Gi    : Index_Gradient := [others => 0.0];
         Note  : Ang.Note := (others => <>);

         function Dev (G : Index_Gradient) return Real is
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

         procedure Find_Note is
         begin
            for I in U'Range loop
               if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
                  Note :=
                    (Kind   => Ang.Near_Limit,
                     Detail =>
                       To_Text
                         ((case I is
                             when 1      => "index.re",
                             when 2      => "index.im",
                             when others => "tangential_index")));
                  exit;
               end if;
            end loop;
         end Find_Note;

         function Direction_Dependent return Boolean is
            Gap : constant Index_Gradient := [1.0, 0.0, -1.0];
            Sd  : constant Real := Dev (Gap);
         begin
            return
              (V (3) > 0.0 or else U (3) > 0.0)
              and then (Sd > 0.0 or else U (2) > 0.0)
              and then abs (V (1) - V (3)) <= 2.0 * Sd
              and then V (2) <= 2.0 * U (2);
         end Direction_Dependent;
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         for I in Gr'Range loop
            declare
               D : constant Complex :=
                 Root_Slope
                   (N,
                    Q,
                    (Re => (if I = 1 then 1.0 else 0.0),
                     Im => (if I = 2 then 1.0 else 0.0)),
                    V (3),
                    (if I = 3 then 1.0 else 0.0));
            begin
               Gr (I) := D.Re;
               Gi (I) := D.Im;
            end;
         end loop;
         if Direction_Dependent then
            return
               (Ok      => False,
                Failure =>
                  No_Value_Error
                    ("incident/index and tangential_index have a "
                     & "direction-dependent derivative"));
         end if;
         Find_Note;
         declare
            Sr   : constant Real := Dev (Gr);
            Si   : constant Real := Dev (Gi);
            Ok_R : constant Boolean := Finite (Sr);
            Ok_I : constant Boolean := Finite (Si);
         begin
            if not Ok_R and then not Ok_I then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error
                      ("index/tangential_index has no finite single derivative"));
            end if;
            return
              (Ok      => True,
               Re_Item =>
                 (if Ok_R
                  then Ang.Make_Output (Plain.Value.Re, Sr, Note)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Im_Item =>
                 (if Ok_I
                  then Ang.Make_Output (Plain.Value.Im, Si, Note)
                  else
                    Ang.Make_Unavailable
                      ("the standard deviation is not finite")),
               Re_Grad => Gr,
               Im_Grad => Gi);
         end;
      end;
   end Normal_Index;

   function Interface_Transmittance
     (Pol : Polarization; Incident, Transmitted : Complex; Xi : Real)
      return Result
   is
      S : constant Status := Check_Interface (Incident, Transmitted, Xi);
   begin
      if not S.Ok then
         return Fail (S);
      end if;
      return
        Power_Transmittance
          (Pol,
           Coefficients (Pol, Incident, Transmitted, Xi).T,
           Incident,
           Transmitted,
           Xi);
   end Interface_Transmittance;

   type Rough_Kind is (Reflection, Debye_Waller, Transmission);

   function Rough_Amplitude
     (Pol                       : Polarization;
      Ni, Nt                    : Complex;
      Xi, Wavelength, Roughness : Real;
      Kind                      : Rough_Kind) return Complex_Result
   is
      S : Status := Check_Interface (Ni, Nt, Xi);
   begin
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if S.Ok then
         S := Check_Non_Negative ("roughness", Roughness);
      end if;
      if not S.Ok then
         return Fail (S);
      end if;
      declare
         C    : constant Coefficient_Pair := Coefficients (Pol, Ni, Nt, Xi);
         Base : constant Complex := (if Kind = Transmission then C.T else C.R);
      begin
         if Roughness = 0.0 then
            return Complex_Value (Base);
         end if;
         declare
            Factor : constant Real := (2.0 * Pi) / Wavelength;
            K1     : constant Complex := Scale (Q_Of (Ni, Xi), Factor);
            K2     : constant Complex := Scale (Q_Of (Nt, Xi), Factor);
            Sigma2 : constant Real := Roughness * Roughness;
            Expo   : constant Complex :=
              (case Kind is
                 when Reflection   => Scale (K1 * K2, -2.0 * Sigma2),
                 when Debye_Waller => Scale (K1 * K1, -2.0 * Sigma2),
                 when Transmission =>
                   Scale ((K1 - K2) * (K1 - K2), Sigma2 * 0.5));
         begin
            return
              Complex_Value (Base * Cis ((Re => Expo.Im, Im => -Expo.Re)));
         end;
      end;
   end Rough_Amplitude;

   function Rough_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result
   is (Rough_Amplitude
         (Pol, Incident, Transmitted, Xi, Wavelength, Roughness, Reflection));

   function Debye_Waller_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result
   is (Rough_Amplitude
         (Pol,
          Incident,
          Transmitted,
          Xi,
          Wavelength,
          Roughness,
          Debye_Waller));

   function Rough_Transmission
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Complex_Result
   is (Rough_Amplitude
         (Pol,
          Incident,
          Transmitted,
          Xi,
          Wavelength,
          Roughness,
          Transmission));

   function Rough_Interface_Reflectance
     (Pol                       : Polarization;
      Incident, Transmitted     : Complex;
      Xi, Wavelength, Roughness : Real) return Result
   is
      Z : constant Complex_Result :=
        Rough_Reflection
          (Pol, Incident, Transmitted, Xi, Wavelength, Roughness);
   begin
      return
        (if Z.Ok
         then Real_Value (Norm_Sqr (Z.Value))
         else (Ok => False, Failure => Z.Failure));
   end Rough_Interface_Reflectance;

   ---------------------------------------------------------------------------
   --  Uncertain Debye_Waller_Reflection (seven inputs)
   ---------------------------------------------------------------------------

   function Spread_Status (U : Rough_Gradient; Rho : Real) return Status is
   begin
      for I in U'Range loop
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
        or else Rho * 6.0 < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      return (Ok => True);
   end Spread_Status;

   function Deviation (G, U : Rough_Gradient; Rho : Real) return Real is
      Sum : Real := 0.0;
   begin
      for I in G'Range loop
         for J in G'Range loop
            Sum :=
              Sum
              + G (I) * U (I) * G (J) * U (J) * (if I = J then 1.0 else Rho);
         end loop;
      end loop;
      return Fn.Sqrt (Real'Max (Sum, 0.0));
   end Deviation;

   --  Slope of the rough amplitude (r or t) times exp (c (2 pi sigma / wavelength)^2 P)
   --  in input J, as src/uncertain/interface.rs: c P = -2 q1 q2 (Reflection), -2 q1^2
   --  (Debye_Waller) or (q1 - q2)^2 / 2 (Transmission).
   function Rough_Slope
     (Pol           : Polarization;
      Ni, Nt        : Complex;
      Xi, Wl, Rough : Real;
      J             : Positive;
      Kind          : Rough_Kind) return Complex
   is
      function Unit (K : Positive) return Real
      is (if J = K then 1.0 else 0.0);
      Qi    : constant Complex := Q_Of (Ni, Xi);
      Qt    : constant Complex := Q_Of (Nt, Xi);
      Dqi   : constant Complex :=
        Root_Slope (Ni, Qi, (Re => Unit (1), Im => Unit (2)), Xi, Unit (5));
      Dqt   : constant Complex :=
        Root_Slope (Nt, Qt, (Re => Unit (3), Im => Unit (4)), Xi, Unit (5));
      Base  : constant Complex := Coefficients (Pol, Ni, Nt, Xi).R;
      T     : constant Complex := Coefficients (Pol, Ni, Nt, Xi).T;
      Dbase : constant Complex :=
        Amplitude_Slope (Pol, Ni, Nt, Xi, J, Kind = Transmission);
      Sc    : constant Real := 2.0 * Pi * Rough / Wl;
      Dsc   : constant Real :=
        2.0 * Pi * (Unit (7) / Wl - (Rough / Wl) * Unit (6) / Wl);
      Diff  : constant Complex := Qi - Qt;
      Prod  : constant Complex :=
        (case Kind is
           when Reflection   => Qi * Qt,
           when Debye_Waller => Qi * Qi,
           when Transmission => Diff * Diff);
      Dprod : constant Complex :=
        (case Kind is
           when Reflection   => Dqi * Qt + Qi * Dqt,
           when Debye_Waller => Scale (Qi * Dqi, 2.0),
           when Transmission => Scale (Diff * (Dqi - Dqt), 2.0));
      C     : constant Real := (if Kind = Transmission then 0.5 else -2.0);
      Expo  : constant Complex := Scale (Prod, C * Sc * Sc);
      Dexpo : constant Complex :=
        Scale (Dprod, C * Sc * Sc) + Scale (Prod, 2.0 * C * Sc * Dsc);
      E     : constant Complex := Cis ((Re => Expo.Im, Im => -Expo.Re));
      Val   : constant Complex := (if Kind = Transmission then T else Base);
   begin
      return (Dbase + Val * Dexpo) * E;
   end Rough_Slope;

   type Rough_Core (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Plain  : Complex;
            Gr, Gi : Rough_Gradient;
            Note   : Ang.Note;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Shared checks, value, slopes, direction rule and note of the rough forms.
   function Rough_Run
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real;
      Kind                      : Rough_Kind) return Rough_Core
   is
      U : constant Rough_Gradient :=
        [Incident.Re.Std_Dev,
         Incident.Im.Std_Dev,
         Transmitted.Re.Std_Dev,
         Transmitted.Im.Std_Dev,
         Xi.Std_Dev,
         Wavelength.Std_Dev,
         Roughness.Std_Dev];
      V : constant Rough_Gradient :=
        [Incident.Re.Value,
         Incident.Im.Value,
         Transmitted.Re.Value,
         Transmitted.Im.Value,
         Xi.Value,
         Wavelength.Value,
         Roughness.Value];
      S : constant Status := Spread_Status (U, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Ni    : constant Complex := (Re => V (1), Im => V (2));
         Nt    : constant Complex := (Re => V (3), Im => V (4));
         Plain : constant Complex_Result :=
           Rough_Amplitude (Pol, Ni, Nt, V (5), V (6), V (7), Kind);
         Gr    : Rough_Gradient := [others => 0.0];
         Gi    : Rough_Gradient := [others => 0.0];
         Note  : Ang.Note := (others => <>);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         for I in Gr'Range loop
            declare
               D : constant Complex :=
                 Rough_Slope (Pol, Ni, Nt, V (5), V (6), V (7), I, Kind);
            begin
               Gr (I) := D.Re;
               Gi (I) := D.Im;
            end;
         end loop;
         for Side in 0 .. 1 loop
            declare
               Np  : constant Positive := 1 + 2 * Side;
               Kp  : constant Positive := 2 + 2 * Side;
               Gap : Rough_Gradient := [others => 0.0];
               Sd  : Real;
               Ksd : constant Real := U (Kp);
            begin
               Gap (Np) := 1.0;
               Gap (5) := -1.0;
               Sd := Deviation (Gap, U, Rho);
               if (V (5) > 0.0 or else U (5) > 0.0)
                 and then (Sd > 0.0 or else Ksd > 0.0)
                 and then abs (V (Np) - V (5)) <= 2.0 * Sd
                 and then V (Kp) <= 2.0 * Ksd
               then
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         ((if Side = 0
                           then "incident/index and tangential_index have a "
                           else "transmitted and tangential_index have a ")
                          & "direction-dependent derivative"));
               end if;
            end;
         end loop;
         for I in U'Range loop
            if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
               Note :=
                 (Kind   => Ang.Near_Limit,
                  Detail =>
                    To_Text
                      ((case I is
                          when 6      => "wavelength",
                          when 7      => "roughness",
                          when others => Input_Name (I))));
               exit;
            end if;
         end loop;
         return
           (Ok    => True,
            Plain => Plain.Value,
            Gr    => Gr,
            Gi    => Gi,
            Note  => Note);
      end;
   end Rough_Run;

   function Rough_Complex_Form
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real;
      Kind                      : Rough_Kind)
      return Rough_Complex_Measured_Result
   is
      U : constant Rough_Gradient :=
        [Incident.Re.Std_Dev,
         Incident.Im.Std_Dev,
         Transmitted.Re.Std_Dev,
         Transmitted.Im.Std_Dev,
         Xi.Std_Dev,
         Wavelength.Std_Dev,
         Roughness.Std_Dev];
      C : constant Rough_Core :=
        Rough_Run
          (Pol, Incident, Transmitted, Xi, Wavelength, Roughness, Rho, Kind);
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      declare
         Sr   : constant Real := Deviation (C.Gr, U, Rho);
         Si   : constant Real := Deviation (C.Gi, U, Rho);
         Ok_R : constant Boolean := Finite (Sr);
         Ok_I : constant Boolean := Finite (Si);
      begin
         if not Ok_R and then not Ok_I then
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error
                   ("index/tangential_index has no finite single derivative"));
         end if;
         return
           (Ok      => True,
            Re_Item =>
              (if Ok_R
               then Ang.Make_Output (C.Plain.Re, Sr, C.Note)
               else
                 Ang.Make_Unavailable
                   ("the standard deviation is not finite")),
            Im_Item =>
              (if Ok_I
               then Ang.Make_Output (C.Plain.Im, Si, C.Note)
               else
                 Ang.Make_Unavailable
                   ("the standard deviation is not finite")),
            Re_Grad => C.Gr,
            Im_Grad => C.Gi);
      end;
   end Rough_Complex_Form;

   function Debye_Waller_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result
   is (Rough_Complex_Form
         (Pol,
          Incident,
          Transmitted,
          Xi,
          Wavelength,
          Roughness,
          Rho,
          Debye_Waller));

   function Rough_Reflection
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result
   is (Rough_Complex_Form
         (Pol,
          Incident,
          Transmitted,
          Xi,
          Wavelength,
          Roughness,
          Rho,
          Reflection));

   function Rough_Transmission
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Complex_Measured_Result
   is (Rough_Complex_Form
         (Pol,
          Incident,
          Transmitted,
          Xi,
          Wavelength,
          Roughness,
          Rho,
          Transmission));

   function Rough_Interface_Reflectance
     (Pol                       : Polarization;
      Incident, Transmitted     : Measured_Complex;
      Xi, Wavelength, Roughness : Measured;
      Rho                       : Real := 0.0)
      return Rough_Real_Measured_Result
   is
      U : constant Rough_Gradient :=
        [Incident.Re.Std_Dev,
         Incident.Im.Std_Dev,
         Transmitted.Re.Std_Dev,
         Transmitted.Im.Std_Dev,
         Xi.Std_Dev,
         Wavelength.Std_Dev,
         Roughness.Std_Dev];
      C : constant Rough_Core :=
        Rough_Run
          (Pol,
           Incident,
           Transmitted,
           Xi,
           Wavelength,
           Roughness,
           Rho,
           Reflection);
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      declare
         Plain : constant Result :=
           Rough_Interface_Reflectance
             (Pol,
              (Re => Incident.Re.Value, Im => Incident.Im.Value),
              (Re => Transmitted.Re.Value, Im => Transmitted.Im.Value),
              Xi.Value,
              Wavelength.Value,
              Roughness.Value);
         G     : Rough_Gradient;
      begin
         for I in G'Range loop
            G (I) := 2.0 * (C.Plain.Re * C.Gr (I) + C.Plain.Im * C.Gi (I));
         end loop;
         declare
            Sd : constant Real := Deviation (G, U, Rho);
         begin
            if not Finite (Sd) then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
            end if;
            return
              (Ok   => True,
               Item => Ang.Make_Output (Plain.Value, Sd, C.Note),
               Grad => G);
         end;
      end;
   end Rough_Interface_Reflectance;

end Ricemath_Thinfilm.Plane_Interface;
