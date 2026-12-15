with Ada.Numerics, Ada.Numerics.Generic_Elementary_Functions;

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
     (Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Status
   is
      S : Status := Check_Positive ("ambient", Ambient);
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

   type Wave is record
      State                      : Status := (Ok => True);
      R, T                       : Complex := Zero;
      Xi                         : Real := 0.0;
      Carried, Below, Phase, Top : Complex := Zero;
      N, Q                       : Complex := Zero;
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
        Check_All (Ambient, Layers, Substrate, Wavelength, Angle);
      W            : Wave;
      Incident     : constant Complex := (Ambient, 0.0);
      Last, Before : Complex := Incident;
      C            : Coefficient_Pair;
   begin
      if not S.Ok then
         return (State => S, others => <>);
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

   type Power_Kind is (Reflected, Transmitted, Absorbed);
   function Power
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Kind              : Power_Kind) return Result
   is
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
      T : Result;
   begin
      if not W.State.Ok then
         return (Ok => False, Failure => W.State.Failure);
      elsif Kind = Reflected then
         return Real_Value (Norm_Sqr (W.R));
      end if;
      T := Power_Transmittance (Pol, W.T, (Ambient, 0.0), Substrate, W.Xi);
      return
        (if not T.Ok or else Kind = Transmitted
         then T
         else Real_Value ((1.0 - Norm_Sqr (W.R)) - T.Value));
   end Power;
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
      return
        (if W.State.Ok
         then Complex_Value (W.R)
         else (Ok => False, Failure => W.State.Failure));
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
      return
        (if W.State.Ok
         then Complex_Value (W.T)
         else (Ok => False, Failure => W.State.Failure));
   end Stack_Transmission;
   function Stack_Reflectance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is (Power (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Reflected));
   function Stack_Transmittance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is (Power
         (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Transmitted));
   function Stack_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Result
   is (Power (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Absorbed));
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

   function Layer_State
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Wave
   is
      W : Wave :=
        Recursion
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
   begin
      if not W.State.Ok then
         return W;
      elsif Selected >= Layers'Length then
         W.State :=
           (Ok      => False,
            Failure =>
              Invalid ("layer", "must be less than the number of layers"));
      else
         W.N := Layers (Layers'First + Selected).Index;

      end if;
      if W.State.Ok then
         W.Q := Q_Of (W.N, W.Xi);
      end if;
      return W;
   end Layer_State;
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
   function Stack_Layer_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Result
   is
      W : constant Wave :=
        Layer_State
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
   begin
      if not W.State.Ok then
         return (Ok => False, Failure => W.State.Failure);

      end if;
      declare
         F              : constant Result := Incoming (Pol, Ambient, W.Xi);
         Bottom         : Complex;
         Enters, Leaves : Real;
      begin
         if not F.Ok then
            return F;
         end if;
         Bottom := W.Top * W.Phase;
         Enters :=
           Net_Flux (Pol, W.N, W.Q, W.Top, W.Carried * W.Top) / F.Value;
         Leaves :=
           Net_Flux (Pol, W.N, W.Q, Bottom, W.Below * Bottom) / F.Value;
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
      if not W.State.Ok then
         return (Ok => False, Failure => W.State.Failure);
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
        Layer_State
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
      S : Status;
   begin
      if not W.State.Ok then
         return (Ok => False, Failure => W.State.Failure);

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
         Q, K                               : Complex;
         Forward, Backward, Weight, Product : Complex;
         Cross, Interference, Base          : Real;
      begin
         if not F.Ok then
            return F;
         end if;
         Q := Q_Of (L.Index, W.Xi);
         K := Scale (Q, (Pi * 2.0) / Wavelength);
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
