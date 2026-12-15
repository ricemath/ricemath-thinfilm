with Ada.Numerics, Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Stack
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   use P;
   use type P.Polarization;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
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
         return
           (Ok      => False,
            Failure =>
              Invalid ("angle", "must be at least 0 and less than pi/2"));
      end if;
      return S;
   end Check_All;
   type Wave is record
      State                            : Status := (Ok => True);
      Xi                               : Real := 0.0;
      R, T, Carried, Below, Phase, Top : Complex := (0.0, 0.0);
   end record;
   function Recursion
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural := Natural'Last) return Wave
   is
      S        : constant Status :=
        Check_All (Ambient, Layers, Substrate, Wavelength, Angle);
      W        : Wave;
      Incident : constant Complex := (Ambient, 0.0);
      Last     : constant Complex :=
        (if Layers'Length > 0 then Layers (Layers'Last).Index else Incident);
      Before   : Complex;
      C        : Coefficient_Pair;
   begin
      if not S.Ok then
         return (State => S, others => <>);
      end if;
      W.Xi := Ambient * Fn.Sin (Angle);
      C := Coefficients (Pol, Last, Substrate, W.Xi);
      W.R := C.R;
      W.T := C.T;
      for J in reverse Layers'Range loop
         Before :=
           (if J > Layers'First then Layers (J - 1).Index else Incident);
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
   function Amplitude (W : Wave; Transmission : Boolean) return Complex_Result
   is (if W.State.Ok
       then Complex_Value ((if Transmission then W.T else W.R))
       else (Ok => False, Failure => W.State.Failure));
   function Stack_Reflection
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result
   is (Amplitude
         (Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle),
          False));
   function Stack_Transmission
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real) return Complex_Result
   is (Amplitude
         (Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle),
          True));
   type Power_Kind is (Reflected, Transmitted, Absorbed);
   function Power
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Kind              : Power_Kind) return Result
   is
      T : Result;
      W : constant Wave :=
        Recursion (Pol, Ambient, Layers, Substrate, Wavelength, Angle);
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
      W       : constant Complex := (N * Conj (Q)) / Conj (N);
   begin
      return
        (if Pol = Ty.S
         then Q.Re * Waves + 2.0 * (Q.Im * Product.Im)
         else W.Re * Waves - 2.0 * (W.Im * Product.Im));
   end Net_Flux;
   type Field_Kind is (Layer_Absorbed, Flux_Value, Density);
   function Profile
     (Pol                      : P.Polarization;
      Ambient                  : Real;
      Layers                   : Layer_Array;
      Substrate                : Complex;
      Wavelength, Angle, Depth : Real;
      Selected                 : Natural;
      Mode                     : Field_Kind) return Result
   is
      S : Status;
      W : constant Wave :=
        Recursion
          (Pol, Ambient, Layers, Substrate, Wavelength, Angle, Selected);
   begin
      if not W.State.Ok then
         return (Ok => False, Failure => W.State.Failure);
      end if;
      if Selected >= Layers'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("layer", "must be less than the number of layers"));
      end if;
      if Mode /= Layer_Absorbed then
         S := Check_Finite ("depth", Depth);
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         if Depth < 0.0
           or else Depth > Layers (Layers'First + Selected).Thickness
         then
            return
              (Ok      => False,
               Failure => Invalid ("depth", "must lie within the layer"));
         end if;
      end if;
      declare
         L                                  : constant Layer :=
           Layers (Layers'First + Selected);
         F                                  : constant Real :=
           Flux (Pol, (Ambient, 0.0), Q_Of ((Ambient, 0.0), W.Xi));
         Q, K, Bottom                       : Complex;
         Forward, Backward, Weight, Product : Complex;
         Interference, Base, Enters, Leaves : Real;
      begin
         if F <= 0.0 then
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error ("no energy flux in the incident medium"));
         end if;
         Q := Q_Of (L.Index, W.Xi);
         if Mode = Layer_Absorbed then
            Bottom := W.Top * W.Phase;
            Enters := Net_Flux (Pol, L.Index, Q, W.Top, W.Carried * W.Top) / F;
            Leaves := Net_Flux (Pol, L.Index, Q, Bottom, W.Below * Bottom) / F;
            return Real_Value (Enters - Leaves);
         end if;
         K := Scale (Q, (Pi * 2.0) / Wavelength);
         Forward := W.Top * Cis (Scale (K, Depth));
         Backward :=
           (W.Below * (W.Top * W.Phase))
           * Cis (Scale (K, L.Thickness - Depth));
         Weight :=
           (if Pol = Ty.S then Q else (L.Index * Conj (Q)) / Conj (L.Index));
         Product := Backward * Conj (Forward);
         Interference := (2.0 * 2.0) * K.Re * Weight.Im * Product.Re;
         Base :=
           2.0 * K.Im * Weight.Re * (Norm_Sqr (Forward) + Norm_Sqr (Backward));
         return
           Real_Value
             (if Mode = Density
              then
                (if Pol = Ty.S
                 then Base + Interference
                 else Base - Interference)
                / F
              else Net_Flux (Pol, L.Index, Q, Forward, Backward) / F);
      end;
   end Profile;
   function Stack_Layer_Absorptance
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Selected          : Natural) return Result
   is (Profile
         (Pol,
          Ambient,
          Layers,
          Substrate,
          Wavelength,
          Angle,
          0.0,
          Selected,
          Layer_Absorbed));
   function Stack_Layer_Absorptances
     (Pol               : P.Polarization;
      Ambient           : Real;
      Layers            : Layer_Array;
      Substrate         : Complex;
      Wavelength, Angle : Real;
      Output            : in out Real_Array) return Status
   is
      S : constant Status :=
        Check_All (Ambient, Layers, Substrate, Wavelength, Angle);
   begin
      if not S.Ok then
         return S;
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
          Depth,
          Selected,
          Flux_Value));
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
          Depth,
          Selected,
          Density));
end Ricemath_Thinfilm.Stack;
