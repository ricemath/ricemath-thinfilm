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

end Ricemath_Thinfilm.Film;
