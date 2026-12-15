with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Stack
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   use P;
   use type P.Polarization;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi   : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
   Zero : constant Complex := (0.0, 0.0);

   function Check_Finite (Name : String; V : Real) return Status
   is (if V - V = 0.0
       then (Ok => True)
       else (Ok => False, Failure => Invalid (Name, "must be finite")));

   function Check_All
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Status
   is
      S : Status := Check_Positive ("ambient", Ambient);
      pragma Unreferenced (Pol);
   begin
      if not S.Ok then
         return S;
      end if;
      for L of Layers loop
         S := Check_Index ("layers", L.Index);
         if S.Ok then
            S := Check_Non_Negative ("layers", L.Thickness);
         end if;
         if not S.Ok then
            return S;
         end if;
      end loop;
      S := Check_Index ("substrate", Substrate);
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if S.Ok then
         S := Check_Finite ("angle", Angle);
      end if;
      if S.Ok and then (Angle < 0.0 or else Angle >= Pi * 0.5) then
         S :=
           (Ok      => False,
            Failure =>
              Invalid ("angle", "must be at least 0 and less than pi/2"));
      end if;
      return S;
   end Check_All;

   type Wave (Ok : Boolean := True) is record
      case Ok is
         when True =>
            R, T                       : Complex := Zero;
            Xi                         : Real := 0.0;
            Carried, Below, Phase, Top : Complex := Zero;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Recursion
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural := Natural'Last) return Wave
   is
      S            : constant Status :=
        Check_All (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
      W            : Wave;
      Incident     : constant Complex := (Ambient, 0.0);
      Last, Before : Complex := Incident;
      C            : Coefficient_Pair;
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      W.Xi := Ambient * Fn.Sin (Angle);
      if Layers'Length > 0 then
         Last := Layers (Layers'Last).Index;
      end if;
      C := Coefficients (Pol, Last, Substrate, W.Xi);
      W.R := C.R;
      W.T := C.T;
      for J in reverse Layers'Range loop
         Before := Incident;
         if J > Layers'First then
            Before := Layers (J - 1).Index;
         end if;
         declare
            L          : constant Layer := Layers (J);
            Beta       : constant Complex :=
              Scale
                (Q_Of (L.Index, W.Xi),
                 (Pi * 2.0) * (L.Thickness / Wavelength));
            Phase      : constant Complex := Cis (Beta);
            Round_Trip : constant Complex := Phase * Phase;
            Pair       : constant Coefficient_Pair :=
              Coefficients (Pol, Before, L.Index, W.Xi);
            Carried    : constant Complex := W.R * Round_Trip;
            Den        : constant Complex :=
              Complex'(1.0, 0.0) + Pair.R * Carried;
            Offset     : constant Natural := J - Layers'First;
         begin
            if Offset = Selected then
               W.Carried := Carried;
               W.Below := W.R;
               W.Phase := Phase;
               W.Top := Pair.T / Den;
            elsif Offset < Selected then
               W.Top := W.Top * ((Pair.T * Phase) / Den);
            end if;
            W.R := (Pair.R + Carried) / Den;
            W.T := ((Pair.T * W.T) * Phase) / Den;
         end;
      end loop;
      return W;
   end Recursion;

   function Stack_Reflection
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      return Complex_Value (W.R);
   end Stack_Reflection;

   function Stack_Transmission
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      return Complex_Value (W.T);
   end Stack_Transmission;

   function Stack_Reflectance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      return Real_Value (Norm_Sqr (W.R));
   end Stack_Reflectance;

   function Stack_Transmittance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      return Power_Transmittance (Pol, W.T, (Ambient, 0.0), Substrate, W.Xi);
   end Stack_Transmittance;

   function Stack_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      declare
         T : constant Result :=
           Power_Transmittance (Pol, W.T, (Ambient, 0.0), Substrate, W.Xi);
      begin
         return
           (if T.Ok then Real_Value ((1.0 - Norm_Sqr (W.R)) - T.Value) else T);
      end;
   end Stack_Absorptance;

   function Net_Flux (Pol : P.Polarization; N, Q, F, B : Complex) return Real
   is
      Waves   : constant Real := Norm_Sqr (F) - Norm_Sqr (B);
      Product : constant Complex := B * Conj (F);
      Cross   : constant Real := Product.Im;
      W       : constant Complex := (N * Conj (Q)) / Conj (N);
   begin
      return
        (if Pol = Ty.S
         then Q.Re * Waves + 2.0 * (Q.Im * Cross)
         else W.Re * Waves - 2.0 * (W.Im * Cross));
   end Net_Flux;

   function Incoming (Pol : P.Polarization; Ambient, Xi : Real) return Result
   is
      N : constant Complex := (Ambient, 0.0);
      V : constant Real := Flux (Pol, N, Q_Of (N, Xi));
   begin
      return
        (if V <= 0.0
         then
           (Ok      => False,
            Failure =>
              No_Value_Error ("no energy flux in the incident medium"))
         else (Ok => True, Value => V));
   end Incoming;

   function Check_Layer
     (Selected : Natural; Layers : Layer_Array) return Status
   is (if Selected < Layers'Length
       then (Ok => True)
       else
         (Ok      => False,
          Failure =>
            Invalid ("layer", "must be less than the number of layers")));

   function Stack_Layer_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Result
   is
      W : constant Wave :=
        Recursion
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
      S : constant Status := Check_Layer (Selected, Layers);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      elsif not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         N              : constant Complex :=
           Layers (Layers'First + Selected).Index;
         F              : constant Result := Incoming (Pol, Ambient, W.Xi);
         Q              : constant Complex := Q_Of (N, W.Xi);
         Bottom         : constant Complex := W.Top * W.Phase;
         Enters, Leaves : Real;
      begin
         if not F.Ok then
            return F;
         end if;
         Enters := Net_Flux (Pol, N, Q, W.Top, W.Carried * W.Top) / F.Value;
         Leaves := Net_Flux (Pol, N, Q, Bottom, W.Below * Bottom) / F.Value;
         return Real_Value (Enters - Leaves);
      end;
   end Stack_Layer_Absorptance;

   function Stack_Layer_Absorptances
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Output            : in out Real_Array) return Status
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      end if;
      if Output'Length /= Layers'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("out", "must have one element for each layer"));
      end if;
      for J in Output'Range loop
         declare
            R : constant Result :=
              Stack_Layer_Absorptance
                (Pol,
                 Ambient,
                 Layers,
                 Substrate,
                 Wavelength,
                 Angle,
                 J - Output'First);
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            end if;
            Output (J) := R.Value;
         end;
      end loop;
      return (Ok => True);
   end Stack_Layer_Absorptances;

   function Profile
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real;
      Density           : Boolean) return Result
   is
      W : constant Wave :=
        Recursion
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
      S : Status := Check_Layer (Selected, Layers);
   begin
      if not W.Ok then
         return (Ok => False, Failure => W.Failure);
      elsif not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      S := Check_Finite ("depth", Depth);
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      if Depth < 0.0 or else Depth > Layers (Layers'First + Selected).Thickness
      then
         return
           (Ok      => False,
            Failure => Invalid ("depth", "must lie within the layer"));
      end if;
      declare
         L                                  : constant Layer :=
           Layers (Layers'First + Selected);
         F                                  : constant Result :=
           Incoming (Pol, Ambient, W.Xi);
         Q                                  : constant Complex :=
           Q_Of (L.Index, W.Xi);
         K                                  : constant Complex :=
           Scale (Q, (Pi * 2.0) / Wavelength);
         Forward, Backward, Weight, Product : Complex;
         Cross, Interference, Base          : Real;
      begin
         if not F.Ok then
            return F;
         end if;
         Forward := W.Top * Cis (Scale (K, Depth));
         Backward :=
           (W.Below * (W.Top * W.Phase))
           * Cis (Scale (K, L.Thickness - Depth));
         Weight :=
           (if Pol = Ty.S then Q else (L.Index * Conj (Q)) / Conj (L.Index));
         Product := Backward * Conj (Forward);
         Cross := Product.Re;
         Interference := (2.0 * 2.0) * K.Re * Weight.Im * Cross;
         Base :=
           2.0 * K.Im * Weight.Re * (Norm_Sqr (Forward) + Norm_Sqr (Backward));
         return
           Real_Value
             (if Density
              then
                (if Pol = Ty.S
                 then Base + Interference
                 else Base - Interference)
                / F.Value
              else Net_Flux (Pol, L.Index, Q, Forward, Backward) / F.Value);
      end;
   end Profile;

   function Stack_Flux_At
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real) return Result
   is (Profile
         (Pol,
          Ambient,
          Layers,
          Substrate,
          Wavelength,
          Angle,
          Selected,
          Depth,
          False));

   function Stack_Absorption_Density
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural;
      Depth             : Real) return Result
   is (Profile
         (Pol,
          Ambient,
          Layers,
          Substrate,
          Wavelength,
          Angle,
          Selected,
          Depth,
          True));
end Ricemath_Thinfilm.Stack;
