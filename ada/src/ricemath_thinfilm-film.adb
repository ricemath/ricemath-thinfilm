with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Film
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   use P;

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));

   function Check_Angle (Angle : Real) return Status
   is (if Angle - Angle = 0.0 and then Angle >= 0.0 and then Angle < Pi * 0.5
       then (Ok => True)
       else
         (Ok      => False,
          Failure => Invalid ("angle", "must be finite and in [0, pi/2)")));

   function Check_Film (Film : Layer) return Status is
      S : constant Status := Check_Index ("film", Film.Index);
   begin
      return (if S.Ok then Check_Non_Negative ("film", Film.Thickness) else S);
   end Check_Film;

   --  The first failing check, in argument order; Ok when all pass.
   function Check_All
     (Ambient       : Real;
      Film          : Layer;
      Substrate     : Complex;
      Wavelength    : Real;
      Angle         : Real;
      Use_Substrate : Boolean) return Status
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Film (Film);
      end if;
      if S.Ok and then Use_Substrate then
         S := Check_Index ("substrate", Substrate);
      end if;
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      return (if S.Ok then Check_Angle (Angle) else S);
   end Check_All;

   type Amplitudes (Ok : Boolean := True) is record
      case Ok is
         when True =>
            R, T : Complex;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Beta (Film : Layer; Xi, Wavelength : Real) return Complex
   is (Scale
         (Q_Of (Film.Index, Xi), (Pi * 2.0) * (Film.Thickness / Wavelength)));

   function Get_Amplitudes
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Amplitudes
   is
      S : constant Status :=
        Check_All (Ambient, Film, Substrate, Wavelength, Angle, True);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Xi  : constant Real := Ambient * Fn.Sin (Angle);
         N0  : constant Complex := (Re => Ambient, Im => 0.0);
         C01 : constant Coefficient_Pair :=
           Coefficients (Pol, N0, Film.Index, Xi);
         C12 : constant Coefficient_Pair :=
           Coefficients (Pol, Film.Index, Substrate, Xi);
         E1  : constant Complex := Cis (Beta (Film, Xi, Wavelength));
         E2  : constant Complex := E1 * E1;
         X   : constant Complex := C12.R * E2;
         Den : constant Complex := (Re => 1.0, Im => 0.0) + (C01.R * X);
      begin
         return
           (Ok => True,
            R  => (C01.R + X) / Den,
            T  => ((C01.T * C12.T) * E1) / Den);
      end;
   end Get_Amplitudes;

   function Film_Reflection
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Complex_Result
   is
      A : constant Amplitudes :=
        Get_Amplitudes (Pol, Ambient, Film, Substrate, Wavelength, Angle);
   begin
      return
        (if A.Ok
         then Complex_Value (A.R)
         else (Ok => False, Failure => A.Failure));
   end Film_Reflection;

   function Film_Transmission
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Complex_Result
   is
      A : constant Amplitudes :=
        Get_Amplitudes (Pol, Ambient, Film, Substrate, Wavelength, Angle);
   begin
      return
        (if A.Ok
         then Complex_Value (A.T)
         else (Ok => False, Failure => A.Failure));
   end Film_Transmission;

   function Film_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Result
   is
      A : constant Amplitudes :=
        Get_Amplitudes (Pol, Ambient, Film, Substrate, Wavelength, Angle);
   begin
      return
        (if A.Ok
         then Real_Value (Norm_Sqr (A.R))
         else (Ok => False, Failure => A.Failure));
   end Film_Reflectance;

   function Film_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Real;
      Film       : Layer;
      Substrate  : Complex;
      Wavelength : Real;
      Angle      : Real) return Result
   is
      A : constant Amplitudes :=
        Get_Amplitudes (Pol, Ambient, Film, Substrate, Wavelength, Angle);
   begin
      if not A.Ok then
         return (Ok => False, Failure => A.Failure);
      end if;
      return
        Power_Transmittance
          (Pol,
           A.T,
           (Re => Ambient, Im => 0.0),
           Substrate,
           Ambient * Fn.Sin (Angle));
   end Film_Transmittance;

   function Film_Phase_Thickness
     (Ambient : Real; Film : Layer; Wavelength : Real; Angle : Real)
      return Complex_Result
   is
      S : constant Status :=
        Check_All
          (Ambient, Film, (Re => 1.0, Im => 0.0), Wavelength, Angle, False);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return Complex_Value (Beta (Film, Ambient * Fn.Sin (Angle), Wavelength));
   end Film_Phase_Thickness;

   --  q = sqrt (n^2 - xi^2) of a real film index; No_Value when n^2 - xi^2 <= 0.
   function Real_Q (Ambient, Film_Index, Angle : Real) return Result is
      Xi   : constant Real := Ambient * Fn.Sin (Angle);
      Diff : constant Real := (Film_Index * Film_Index) - (Xi * Xi);
   begin
      if Diff <= 0.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("film index is not above the ambient sine"));
      end if;
      return Real_Value (Fn.Sqrt (Diff));
   end Real_Q;

   function Failure_Of (S : Status) return Result
   is (Ok => False, Failure => S.Failure);

   function Film_Extremum_Wavelength
     (Ambient, Film_Index, Thickness, Angle, Order : Real) return Result
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Positive ("film_index", Film_Index);
      end if;
      if S.Ok then
         S := Check_Positive ("thickness", Thickness);
      end if;
      if S.Ok then
         S := Check_Angle (Angle);
      end if;
      if S.Ok then
         S := Check_Positive ("order", Order);
      end if;
      if not S.Ok then
         return Failure_Of (S);
      end if;
      if Order < 1.0 or else Real'Floor (Order) < Order then
         return
           (Ok      => False,
            Failure => Invalid ("order", "must be a whole number >= 1"));
      end if;
      declare
         Q : constant Result := Real_Q (Ambient, Film_Index, Angle);
      begin
         if not Q.Ok then
            return Q;
         end if;
         return Real_Value (((2.0 * 2.0) * Thickness * Q.Value) / Order);
      end;
   end Film_Extremum_Wavelength;

   function Film_Thickness_From_Fringes
     (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Real)
      return Result
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Positive ("film_index", Film_Index);
      end if;
      if S.Ok then
         S := Check_Angle (Angle);
      end if;
      if S.Ok then
         S := Check_Positive ("wavelength_1", Wavelength_1);
      end if;
      if S.Ok then
         S := Check_Positive ("wavelength_2", Wavelength_2);
      end if;
      if not S.Ok then
         return Failure_Of (S);
      end if;
      declare
         Gap : constant Real := abs (Wavelength_1 - Wavelength_2);
      begin
         if Gap <= 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("wavelength_2", "must differ from wavelength_1"));
         end if;
         declare
            Q : constant Result := Real_Q (Ambient, Film_Index, Angle);
         begin
            if not Q.Ok then
               return Q;
            end if;
            return
              Real_Value
                ((Wavelength_1 * Wavelength_2) / ((2.0 * Q.Value) * Gap));
         end;
      end;
   end Film_Thickness_From_Fringes;

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   type Vec5 is array (1 .. 5) of Real;
   type Name_List is array (Positive range <>) of access constant String;

   Ambient_Name        : aliased constant String := "ambient";
   Index_Name          : aliased constant String := "film_index";
   Thickness_Nm        : aliased constant String := "thickness";
   Angle_Name          : aliased constant String := "angle";
   Film_Thickness_Name : aliased constant String := "film.thickness";
   Index_Re_Name       : aliased constant String := "film.index.re";
   Index_Im_Name       : aliased constant String := "film.index.im";
   Wavelength_Name     : aliased constant String := "wavelength";
   Wavelength_1N       : aliased constant String := "wavelength_1";
   Wavelength_2N       : aliased constant String := "wavelength_2";

   function Is_Finite (V : Real) return Boolean
   is (V - V = 0.0);

   --  Std_Dev and Rho checks, before any other work.
   function Check_Spread (U : Vec5; N : Positive; Rho : Real) return Status is
   begin
      for I in 1 .. N loop
         if not Is_Finite (U (I)) or else U (I) < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      if not Is_Finite (Rho)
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

   --  Square root of the variance of the sum of G (I) x (I): the full gradient and the
   --  matrix with 1 on the diagonal and Rho elsewhere.
   function Deviation (G, U : Vec5; N : Positive; Rho : Real) return Real is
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

   --  The note: an input within 2 Std_Dev of its limit (the angle: of 0 or pi/2), else the
   --  gap n^2 - xi^2 (value Gap, gradient Gap_G) within 2 Std_Dev of 0.
   function Note_Of
     (V, U, Gap_G : Vec5;
      N           : Positive;
      Rho         : Real;
      Names       : Name_List;
      Angle_At    : Natural;
      Gap         : Real) return Ang.Note
   is
      Any : Boolean := False;
   begin
      for I in 1 .. N loop
         Any := Any or else U (I) > 0.0;
         if (if I = Angle_At
             then
               V (I) - 2.0 * U (I) < 0.0
               or else V (I) + 2.0 * U (I) >= Pi * 0.5
             else V (I) - 2.0 * U (I) <= 0.0)
         then
            return (Kind => Ang.Near_Limit, Detail => To_Text (Names (I).all));
         end if;
      end loop;
      if Any and then Gap <= 2.0 * Deviation (Gap_G, U, N, Rho) then
         return (Kind => Ang.Near_Limit, Detail => To_Text ("film_index"));
      end if;
      return (others => <>);
   end Note_Of;

   function Film_Extremum_Wavelength
     (Ambient, Film_Index, Thickness, Angle : Measured;
      Order                                 : Real;
      Rho                                   : Real := 0.0)
      return Measured_Result
   is
      V : constant Vec5 :=
        [Ambient.Value, Film_Index.Value, Thickness.Value, Angle.Value, 0.0];
      U : constant Vec5 :=
        [Ambient.Std_Dev,
         Film_Index.Std_Dev,
         Thickness.Std_Dev,
         Angle.Std_Dev,
         0.0];
      S : constant Status := Check_Spread (U, 4, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Film_Extremum_Wavelength (V (1), V (2), V (3), V (4), Order);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Sn  : constant Real := Fn.Sin (V (4));
            Cs  : constant Real := Fn.Cos (V (4));
            Gap : constant Real := V (2) * V (2) - (V (1) * Sn)**2;
            Q   : constant Real := Fn.Sqrt (Gap);
            K   : constant Real := 4.0 / Order;
            G   : constant Vec5 :=
              [K * V (3) * (-V (1) * Sn * Sn) / Q,
               K * V (3) * V (2) / Q,
               K * Q,
               K * V (3) * (-V (1) * V (1) * Sn * Cs) / Q,
               0.0];
            Gg  : constant Vec5 :=
              [-2.0 * V (1) * Sn * Sn,
               2.0 * V (2),
               0.0,
               -2.0 * V (1) * V (1) * Sn * Cs,
               0.0];
            Sd  : constant Real := Deviation (G, U, 4, Rho);
         begin
            if not Is_Finite (Sd) then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
            end if;
            return
              (Ok   => True,
               Item =>
                 Ang.Make_Output
                   (Plain.Value,
                    Sd,
                    Note_Of
                      (V,
                       U,
                       Gg,
                       4,
                       Rho,
                       [Ambient_Name'Access,
                        Index_Name'Access,
                        Thickness_Nm'Access,
                        Angle_Name'Access],
                       4,
                       Gap)),
               Grad => [G (1), G (2), G (3), G (4)]);
         end;
      end;
   end Film_Extremum_Wavelength;

   function Film_Thickness_From_Fringes
     (Ambient, Film_Index, Angle, Wavelength_1, Wavelength_2 : Measured;
      Rho                                                    : Real := 0.0)
      return Fringe_Measured_Result
   is
      V : constant Vec5 :=
        [Ambient.Value,
         Film_Index.Value,
         Angle.Value,
         Wavelength_1.Value,
         Wavelength_2.Value];
      U : constant Vec5 :=
        [Ambient.Std_Dev,
         Film_Index.Std_Dev,
         Angle.Std_Dev,
         Wavelength_1.Std_Dev,
         Wavelength_2.Std_Dev];
      S : constant Status := Check_Spread (U, 5, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Film_Thickness_From_Fringes (V (1), V (2), V (3), V (4), V (5));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Sn  : constant Real := Fn.Sin (V (3));
            Cs  : constant Real := Fn.Cos (V (3));
            Gap : constant Real := V (2) * V (2) - (V (1) * Sn)**2;
            Q   : constant Real := Fn.Sqrt (Gap);
            Dl  : constant Real := V (4) - V (5);
            Sg  : constant Real := (if Dl > 0.0 then 1.0 else -1.0);
            W   : constant Real := Plain.Value;
            Dq  : constant Vec5 :=
              [-V (1) * Sn * Sn / Q,
               V (2) / Q,
               -V (1) * V (1) * Sn * Cs / Q,
               0.0,
               0.0];
            G   : constant Vec5 :=
              [-W / Q * Dq (1),
               -W / Q * Dq (2),
               -W / Q * Dq (3),
               W / V (4) - W * Sg / abs Dl,
               W / V (5) + W * Sg / abs Dl];
            Gg  : constant Vec5 :=
              [-2.0 * V (1) * Sn * Sn,
               2.0 * V (2),
               -2.0 * V (1) * V (1) * Sn * Cs,
               0.0,
               0.0];
            Sd  : constant Real := Deviation (G, U, 5, Rho);
         begin
            if not Is_Finite (Sd) then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
            end if;
            return
              (Ok   => True,
               Item =>
                 Ang.Make_Output
                   (W,
                    Sd,
                    Note_Of
                      (V,
                       U,
                       Gg,
                       5,
                       Rho,
                       [Ambient_Name'Access,
                        Index_Name'Access,
                        Angle_Name'Access,
                        Wavelength_1N'Access,
                        Wavelength_2N'Access],
                       3,
                       Gap)),
               Grad => Fringe_Gradient (G));
         end;
      end;
   end Film_Thickness_From_Fringes;

   ---------------------------------------------------------------------------
   --  Uncertain Film_Phase_Thickness (six inputs)
   ---------------------------------------------------------------------------

   function Film_Phase_Thickness
     (Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Phase_Measured_Result
   is
      U : constant Phase_Gradient :=
        [Ambient.Std_Dev,
         Film_Index.Re.Std_Dev,
         Film_Index.Im.Std_Dev,
         Thickness.Std_Dev,
         Wavelength.Std_Dev,
         Angle.Std_Dev];
      V : constant Phase_Gradient :=
        [Ambient.Value,
         Film_Index.Re.Value,
         Film_Index.Im.Value,
         Thickness.Value,
         Wavelength.Value,
         Angle.Value];

      function Deviation (G : Phase_Gradient) return Real is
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
      end Deviation;

      Names :
        constant array (Phase_Gradient'Range) of access constant String :=
          [Ambient_Name'Access,
           Index_Re_Name'Access,
           Index_Im_Name'Access,
           Film_Thickness_Name'Access,
           Wavelength_Name'Access,
           Angle_Name'Access];
   begin
      for I in U'Range loop
         if not Is_Finite (U (I)) or else U (I) < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      if not Is_Finite (Rho)
        or else Rho > 1.0
        or else Rho < -1.0
        or else Rho * 5.0 < -1.0
      then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      declare
         Index : constant Complex := (Re => V (2), Im => V (3));
         Plain : constant Complex_Result :=
           Film_Phase_Thickness
             (V (1), (Index => Index, Thickness => V (4)), V (5), V (6));
         Gr    : Phase_Gradient := [others => 0.0];
         Gi    : Phase_Gradient := [others => 0.0];
         Note  : Ang.Note := (others => <>);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Xi     : constant Real := V (1) * Fn.Sin (V (6));
            Q      : constant Complex := Q_Of (Index, Xi);
            Factor : constant Real := 2.0 * Pi * (V (4) / V (5));
         begin
            for J in Gr'Range loop
               declare
                  function Unit (K : Positive) return Real
                  is (if J = K then 1.0 else 0.0);
                  Dxi  : constant Real :=
                    Unit (1)
                    * Fn.Sin (V (6))
                    + V (1) * Fn.Cos (V (6)) * Unit (6);
                  Top  : constant Complex :=
                    Index
                    * (Re => Unit (2), Im => Unit (3))
                    - (Re => Xi * Dxi, Im => 0.0);
                  Dq   : constant Complex :=
                    (if abs Top.Re + abs Top.Im <= 0.0
                     then (Re => 0.0, Im => 0.0)
                     elsif Norm_Sqr (Q) <= 0.0
                     then (Re => Real'Last, Im => Real'Last)
                     else Top / Q);
                  Dfac : constant Real :=
                    2.0
                    * Pi
                    * (Unit (4) / V (5) - (V (4) / V (5)) * Unit (5) / V (5));
                  D    : constant Complex :=
                    Scale (Q, Dfac) + Scale (Dq, Factor);
               begin
                  Gr (J) := D.Re;
                  Gi (J) := D.Im;
               end;
            end loop;
         end;
         for I in U'Range loop
            if (if I = 6
                then
                  V (I) - 2.0 * U (I) < 0.0
                  or else V (I) + 2.0 * U (I) >= Pi * 0.5
                else V (I) - 2.0 * U (I) <= 0.0)
            then
               Note :=
                 (Kind => Ang.Near_Limit, Detail => To_Text (Names (I).all));
               exit;
            end if;
         end loop;
         declare
            Sr   : constant Real := Deviation (Gr);
            Si   : constant Real := Deviation (Gi);
            Ok_R : constant Boolean := Is_Finite (Sr);
            Ok_I : constant Boolean := Is_Finite (Si);
         begin
            if not Ok_R and then not Ok_I then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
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
   end Film_Phase_Thickness;

   ---------------------------------------------------------------------------
   --  Uncertain Film_Reflection, Film_Transmission, Film_Reflectance and
   --  Film_Transmittance (eight inputs). Forward-mode slopes only; the value comes
   --  from the plain function.
   ---------------------------------------------------------------------------

   type Dual is record
      V : Real;
      G : Film_Gradient := [others => 0.0];
   end record;

   type Dual_Complex is record
      Re, Im : Dual;
   end record;

   function Const (X : Real) return Dual
   is (V => X, G => [others => 0.0]);

   function Seed (I : Positive; X : Real) return Dual is
      R : Dual := (V => X, G => [others => 0.0]);
   begin
      R.G (I) := 1.0;
      return R;
   end Seed;

   function "+" (A, B : Dual) return Dual is
      R : Dual := (V => A.V + B.V, G => [others => 0.0]);
   begin
      for K in R.G'Range loop
         R.G (K) := A.G (K) + B.G (K);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual := (V => A.V - B.V, G => [others => 0.0]);
   begin
      for K in R.G'Range loop
         R.G (K) := A.G (K) - B.G (K);
      end loop;
      return R;
   end "-";

   function "-" (A : Dual) return Dual
   is (Const (0.0) - A);

   function "*" (A, B : Dual) return Dual is
      R : Dual := (V => A.V * B.V, G => [others => 0.0]);
   begin
      for K in R.G'Range loop
         R.G (K) := A.G (K) * B.V + A.V * B.G (K);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      Q : constant Real := A.V / B.V;
      R : Dual := (V => Q, G => [others => 0.0]);
   begin
      for K in R.G'Range loop
         R.G (K) := (A.G (K) - Q * B.G (K)) / B.V;
      end loop;
      return R;
   end "/";

   function D_Sin (A : Dual) return Dual is
      R : Dual := (V => Fn.Sin (A.V), G => [others => 0.0]);
      C : constant Real := Fn.Cos (A.V);
   begin
      for K in R.G'Range loop
         R.G (K) := C * A.G (K);
      end loop;
      return R;
   end D_Sin;

   function D_Cos (A : Dual) return Dual is
      R : Dual := (V => Fn.Cos (A.V), G => [others => 0.0]);
      S : constant Real := -Fn.Sin (A.V);
   begin
      for K in R.G'Range loop
         R.G (K) := S * A.G (K);
      end loop;
      return R;
   end D_Cos;

   function D_Exp (A : Dual) return Dual is
      E : constant Real := Fn.Exp (A.V);
      R : Dual := (V => E, G => [others => 0.0]);
   begin
      for K in R.G'Range loop
         R.G (K) := E * A.G (K);
      end loop;
      return R;
   end D_Exp;

   function "+" (A, B : Dual_Complex) return Dual_Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "-" (A, B : Dual_Complex) return Dual_Complex
   is (Re => A.Re - B.Re, Im => A.Im - B.Im);

   function "*" (A, B : Dual_Complex) return Dual_Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Conj (A : Dual_Complex) return Dual_Complex
   is (Re => A.Re, Im => -A.Im);

   function Norm_Sqr (A : Dual_Complex) return Dual
   is (A.Re * A.Re + A.Im * A.Im);

   function "/" (A, B : Dual_Complex) return Dual_Complex is
      N : constant Dual_Complex := A * Conj (B);
      D : constant Dual := Norm_Sqr (B);
   begin
      return (Re => N.Re / D, Im => N.Im / D);
   end "/";

   function Scale (A : Dual_Complex; S : Dual) return Dual_Complex
   is (Re => A.Re * S, Im => A.Im * S);

   function Real_Z (A : Dual) return Dual_Complex
   is (Re => A, Im => Const (0.0));

   function Cis (A : Dual_Complex) return Dual_Complex is
      M : constant Dual := D_Exp (-A.Im);
   begin
      return (Re => M * D_Cos (A.Re), Im => M * D_Sin (A.Re));
   end Cis;

   --  q = sqrt (n^2 - xi^2): the value has the branch of the plain function, the slope is
   --  dz / (2 q) (0 when dz is 0).
   function Q_Dual (N : Dual_Complex; Xi : Dual) return Dual_Complex is
      Q     : constant Complex := Q_Of ((Re => N.Re.V, Im => N.Im.V), Xi.V);
      Z     : constant Dual_Complex := N * N - Real_Z (Xi * Xi);
      Out_Q : Dual_Complex := (Re => Const (Q.Re), Im => Const (Q.Im));
   begin
      for K in Film_Gradient'Range loop
         declare
            Top : constant Complex := (Re => Z.Re.G (K), Im => Z.Im.G (K));
            S   : constant Complex :=
              (if abs Top.Re + abs Top.Im <= 0.0
               then (Re => 0.0, Im => 0.0)
               elsif Norm_Sqr (Q) <= 0.0
               then (Re => Real'Last, Im => Real'Last)
               else Top / Scale (Q, 2.0));
         begin
            Out_Q.Re.G (K) := S.Re;
            Out_Q.Im.G (K) := S.Im;
         end;
      end loop;
      return Out_Q;
   end Q_Dual;

   type Dual_Pair is record
      R, T : Dual_Complex;
   end record;

   function Coeffs_Dual
     (Pol : P.Polarization; Ni, Nt : Dual_Complex; Xi : Dual) return Dual_Pair
   is
      Qi  : constant Dual_Complex := Q_Dual (Ni, Xi);
      Qt  : constant Dual_Complex := Q_Dual (Nt, Xi);
      Two : constant Dual := Const (2.0);
   begin
      if Pol in P.Ty.S then
         declare
            Den : constant Dual_Complex := Qi + Qt;
         begin
            return (R => (Qi - Qt) / Den, T => Scale (Qi, Two) / Den);
         end;
      end if;
      declare
         U   : constant Dual_Complex := Nt * Nt * Qi;
         W   : constant Dual_Complex := Ni * Ni * Qt;
         Den : constant Dual_Complex := U + W;
      begin
         return (R => (U - W) / Den, T => Scale (Ni * Nt * Qi, Two) / Den);
      end;
   end Coeffs_Dual;

   function Flux_Dual (Pol : P.Polarization; N, Q : Dual_Complex) return Dual
   is
   begin
      if Pol in P.Ty.S then
         return Q.Re;
      end if;
      declare
         Z : constant Dual_Complex := (N * Conj (Q)) / Conj (N);
      begin
         return Z.Re;
      end;
   end Flux_Dual;

   Sub_Re_Name : aliased constant String := "substrate.re";
   Sub_Im_Name : aliased constant String := "substrate.im";

   --  Common run: the unit tests compare with the plain value. Kind 1 reflection,
   --  2 transmission, 3 reflectance, 4 transmittance.
   function Film_Run
     (Kind       : Positive;
      Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real;
      Cx         : out Film_Complex_Measured_Result;
      Rx         : out Film_Real_Measured_Result) return Boolean
   is
      U : constant Film_Gradient :=
        [Ambient.Std_Dev,
         Film_Index.Re.Std_Dev,
         Film_Index.Im.Std_Dev,
         Thickness.Std_Dev,
         Substrate.Re.Std_Dev,
         Substrate.Im.Std_Dev,
         Wavelength.Std_Dev,
         Angle.Std_Dev];
      V : constant Film_Gradient :=
        [Ambient.Value,
         Film_Index.Re.Value,
         Film_Index.Im.Value,
         Thickness.Value,
         Substrate.Re.Value,
         Substrate.Im.Value,
         Wavelength.Value,
         Angle.Value];

      function Name (I : Positive) return String
      is (case I is
            when 1      => Ambient_Name,
            when 2      => Index_Re_Name,
            when 3      => Index_Im_Name,
            when 4      => Film_Thickness_Name,
            when 5      => Sub_Re_Name,
            when 6      => Sub_Im_Name,
            when 7      => Wavelength_Name,
            when others => Angle_Name);

      function Deviation (G : Film_Gradient) return Real is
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
      end Deviation;

      procedure Check_Inputs (Bad : out Boolean) is
      begin
         Bad := True;
         for I in U'Range loop
            if not Is_Finite (U (I)) or else U (I) < 0.0 then
               Cx :=
                 (Ok      => False,
                  Failure =>
                    Invalid ("std_dev", "must be finite and not negative"));
               Rx := (Ok => False, Failure => Cx.Failure);
               return;
            end if;
         end loop;
         if not Is_Finite (Rho)
           or else Rho > 1.0
           or else Rho < -1.0
           or else Rho * 7.0 < -1.0
         then
            Cx :=
              (Ok      => False,
               Failure =>
                 Invalid ("correlation", "not a correlation matrix"));
            Rx := (Ok => False, Failure => Cx.Failure);
            return;
         end if;
         Bad := False;
      end Check_Inputs;

      Bad     : Boolean;
      Plain_C : Complex_Result;
      Plain_R : Result;
      Note    : Ang.Note := (others => <>);
      X       : array (Film_Gradient'Range) of Dual;

      procedure Find_Note is
      begin
         for I in U'Range loop
            if U (I) > 0.0
              and then (V (I) - 2.0 * U (I) <= 0.0
                        or else (I = 8
                                 and then V (I) + 2.0 * U (I) >= Pi * 0.5))
            then
               Note := (Kind => Ang.Near_Limit, Detail => To_Text (Name (I)));
               exit;
            end if;
         end loop;
      end Find_Note;

   begin
      Check_Inputs (Bad);
      if Bad then
         return False;
      end if;
      declare
         Lay : constant Layer :=
           (Index => (Re => V (2), Im => V (3)), Thickness => V (4));
         Sub : constant Complex := (Re => V (5), Im => V (6));
      begin
         case Kind is
            when 1      =>
               Plain_C := Film_Reflection (Pol, V (1), Lay, Sub, V (7), V (8));

            when 2      =>
               Plain_C :=
                 Film_Transmission (Pol, V (1), Lay, Sub, V (7), V (8));

            when 3      =>
               Plain_R :=
                 Film_Reflectance (Pol, V (1), Lay, Sub, V (7), V (8));

            when others =>
               Plain_R :=
                 Film_Transmittance (Pol, V (1), Lay, Sub, V (7), V (8));
         end case;
      end;
      if Kind <= 2 and then not Plain_C.Ok then
         Cx := (Ok => False, Failure => Plain_C.Failure);
         Rx := (Ok => False, Failure => Plain_C.Failure);
         return False;
      elsif Kind > 2 and then not Plain_R.Ok then
         Cx := (Ok => False, Failure => Plain_R.Failure);
         Rx := (Ok => False, Failure => Plain_R.Failure);
         return False;
      end if;
      for I in X'Range loop
         X (I) := Seed (I, V (I));
      end loop;
      declare
         Film  : constant Dual_Complex := (Re => X (2), Im => X (3));
         Sub   : constant Dual_Complex := (Re => X (5), Im => X (6));
         Xi    : constant Dual := X (1) * D_Sin (X (8));
         N0    : constant Dual_Complex := Real_Z (X (1));
         C01   : constant Dual_Pair := Coeffs_Dual (Pol, N0, Film, Xi);
         C12   : constant Dual_Pair := Coeffs_Dual (Pol, Film, Sub, Xi);
         Beta  : constant Dual_Complex :=
           Scale (Q_Dual (Film, Xi), Const (2.0 * Pi) * (X (4) / X (7)));
         E1    : constant Dual_Complex := Cis (Beta);
         X2    : constant Dual_Complex := C12.R * (E1 * E1);
         Den   : constant Dual_Complex := Real_Z (Const (1.0)) + C01.R * X2;
         Rr    : constant Dual_Complex := (C01.R + X2) / Den;
         Tt    : constant Dual_Complex := ((C01.T * C12.T) * E1) / Den;
         Gr    : Film_Gradient := [others => 0.0];
         Gi    : Film_Gradient := [others => 0.0];
         Nom_R : Real := 0.0;
         Nom_I : Real := 0.0;
      begin
         Find_Note;
         case Kind is
            when 1      =>
               Gr := Rr.Re.G;
               Gi := Rr.Im.G;
               Nom_R := Plain_C.Value.Re;
               Nom_I := Plain_C.Value.Im;

            when 2      =>
               Gr := Tt.Re.G;
               Gi := Tt.Im.G;
               Nom_R := Plain_C.Value.Re;
               Nom_I := Plain_C.Value.Im;

            when 3      =>
               Gr := Norm_Sqr (Rr).G;
               Nom_R := Plain_R.Value;

            when others =>
               declare
                  Nt : constant Dual_Complex := Sub;
                  D  : constant Dual :=
                    Norm_Sqr (Tt)
                    * (Flux_Dual (Pol, Nt, Q_Dual (Nt, Xi))
                       / Flux_Dual (Pol, N0, Q_Dual (N0, Xi)));
               begin
                  Gr := D.G;
                  Nom_R := Plain_R.Value;
               end;
         end case;
         if Kind <= 2 then
            declare
               Sr   : constant Real := Deviation (Gr);
               Si   : constant Real := Deviation (Gi);
               Ok_R : constant Boolean := Is_Finite (Sr);
               Ok_I : constant Boolean := Is_Finite (Si);
            begin
               if not Ok_R and then not Ok_I then
                  Cx :=
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         ("the standard deviation is not finite"));
                  return False;
               end if;
               Cx :=
                 (Ok      => True,
                  Re_Item =>
                    (if Ok_R
                     then Ang.Make_Output (Nom_R, Sr, Note)
                     else
                       Ang.Make_Unavailable
                         ("the standard deviation is not finite")),
                  Im_Item =>
                    (if Ok_I
                     then Ang.Make_Output (Nom_I, Si, Note)
                     else
                       Ang.Make_Unavailable
                         ("the standard deviation is not finite")),
                  Re_Grad => Gr,
                  Im_Grad => Gi);
               return True;
            end;
         end if;
         declare
            Sr : constant Real := Deviation (Gr);
         begin
            if not Is_Finite (Sr) then
               Rx :=
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the standard deviation is not finite"));
               return False;
            end if;
            Rx :=
              (Ok   => True,
               Item => Ang.Make_Output (Nom_R, Sr, Note),
               Grad => Gr);
            return True;
         end;
      end;
   end Film_Run;

   function Film_Reflection
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Complex_Measured_Result
   is
      Cx : Film_Complex_Measured_Result;
      Rx : Film_Real_Measured_Result;
   begin
      if Film_Run
           (1,
            Pol,
            Ambient,
            Film_Index,
            Thickness,
            Substrate,
            Wavelength,
            Angle,
            Rho,
            Cx,
            Rx)
      then
         null;
      end if;
      return Cx;
   end Film_Reflection;

   function Film_Transmission
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Complex_Measured_Result
   is
      Cx : Film_Complex_Measured_Result;
      Rx : Film_Real_Measured_Result;
   begin
      if Film_Run
           (2,
            Pol,
            Ambient,
            Film_Index,
            Thickness,
            Substrate,
            Wavelength,
            Angle,
            Rho,
            Cx,
            Rx)
      then
         null;
      end if;
      return Cx;
   end Film_Transmission;

   function Film_Reflectance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Real_Measured_Result
   is
      Cx : Film_Complex_Measured_Result;
      Rx : Film_Real_Measured_Result;
   begin
      if Film_Run
           (3,
            Pol,
            Ambient,
            Film_Index,
            Thickness,
            Substrate,
            Wavelength,
            Angle,
            Rho,
            Cx,
            Rx)
      then
         null;
      end if;
      return Rx;
   end Film_Reflectance;

   function Film_Transmittance
     (Pol        : P.Polarization;
      Ambient    : Measured;
      Film_Index : Measured_Complex;
      Thickness  : Measured;
      Substrate  : Measured_Complex;
      Wavelength : Measured;
      Angle      : Measured;
      Rho        : Real := 0.0) return Film_Real_Measured_Result
   is
      Cx : Film_Complex_Measured_Result;
      Rx : Film_Real_Measured_Result;
   begin
      if Film_Run
           (4,
            Pol,
            Ambient,
            Film_Index,
            Thickness,
            Substrate,
            Wavelength,
            Angle,
            Rho,
            Cx,
            Rx)
      then
         null;
      end if;
      return Rx;
   end Film_Transmittance;

end Ricemath_Thinfilm.Film;
