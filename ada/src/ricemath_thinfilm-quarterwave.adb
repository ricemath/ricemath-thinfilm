with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Quarterwave
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   use P;
   use type Interfaces.Unsigned_32;

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));

   function Failed (S : Status) return Result
   is ((Ok => False, Failure => S.Failure));

   --  Square root of the sum of squares without overflow.
   function Hypot (X, Y : Real) return Real is
      A     : constant Real := abs X;
      B     : constant Real := abs Y;
      Big   : constant Real := Real'Max (A, B);
      Small : constant Real := Real'Min (A, B);
   begin
      if Big = 0.0 or else Big - Big /= 0.0 then
         return Big;
      end if;
      declare
         Q : constant Real := Small / Big;
      begin
         return Big * Fn.Sqrt (1.0 + Q * Q);
      end;
   end Hypot;

   function Tanh (X : Real) return Real is
      E : Real;
   begin
      if abs X > 20.0 then
         return (if X > 0.0 then 1.0 else -1.0);
      end if;
      E := Fn.Exp (2.0 * X);
      return (E - 1.0) / (E + 1.0);
   end Tanh;

   function Quarter_Wave_Thickness
     (Index, Wavelength, Tangential_Index : Real) return Result
   is
      S : Status := Check_Positive ("index", Index);
   begin
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if S.Ok then
         S := Check_Non_Negative ("tangential_index", Tangential_Index);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      if Tangential_Index >= Index then
         return
           (Ok => False, Failure => No_Value_Error ("no propagating wave"));
      end if;
      declare
         C : constant Real :=
           Fn.Sqrt ((Index - Tangential_Index) * (Index + Tangential_Index));
      begin
         return Real_Value (Wavelength / (C * (2.0 * 2.0)));
      end;
   end Quarter_Wave_Thickness;

   function Bragg_Reflectance
     (High, Low          : Real;
      Pairs              : Interfaces.Unsigned_32;
      Ambient, Substrate : Real) return Result
   is
      S : Status := Check_Positive ("high", High);
   begin
      if S.Ok then
         S := Check_Positive ("low", Low);
      end if;
      if S.Ok then
         S := Check_Positive ("ambient", Ambient);
      end if;
      if S.Ok then
         S := Check_Positive ("substrate", Substrate);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      if Pairs = 0 then
         --  No layers: their index ratio must not enter the calculation.
         declare
            Scale : constant Real := Real'Max (Ambient, Substrate);
            A     : constant Real := Ambient / Scale;
            Sb    : constant Real := Substrate / Scale;
            R     : constant Real := (A - Sb) / (A + Sb);
         begin
            return Real_Value (R * R);
         end;
      end if;
      declare
         G : constant Real :=
           Real (Pairs)
           * Fn.Log (High / Low)
           + 0.5 * Fn.Log (Substrate / Ambient);
         R : constant Real := Tanh (G);
      begin
         return Real_Value (R * R);
      end;
   end Bragg_Reflectance;

   function Ideal_Ar_Index (Ambient, Substrate : Real) return Result is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Positive ("substrate", Substrate);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      return Real_Value (Fn.Sqrt (Ambient) * Fn.Sqrt (Substrate));
   end Ideal_Ar_Index;

   function Quarter_Wave_Ar_Reflectance
     (Ambient, Film, Substrate : Real) return Result
   is
      S : Status := Check_Positive ("ambient", Ambient);
   begin
      if S.Ok then
         S := Check_Positive ("film", Film);
      end if;
      if S.Ok then
         S := Check_Positive ("substrate", Substrate);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      declare
         M : constant Real := Fn.Sqrt (Ambient) * Fn.Sqrt (Substrate);
         H : constant Real := Hypot (M, Film);
         R : constant Real := ((M - Film) / H) * ((M + Film) / H);
      begin
         return Real_Value (R * R);
      end;
   end Quarter_Wave_Ar_Reflectance;

   function V_Coat_Thicknesses
     (Ambient, Outer, Inner, Substrate, Wavelength : Real) return Pair_Result
   is
      S : Status := Check_Positive ("ambient", Ambient);

      function Bad (E : Error) return Pair_Result
      is ((Ok => False, Failure => E));
   begin
      if S.Ok then
         S := Check_Positive ("outer", Outer);
      end if;
      if S.Ok then
         S := Check_Positive ("inner", Inner);
      end if;
      if S.Ok then
         S := Check_Positive ("substrate", Substrate);
      end if;
      if S.Ok then
         S := Check_Positive ("wavelength", Wavelength);
      end if;
      if not S.Ok then
         return Bad (S.Failure);
      end if;
      if Ambient = Outer and then Outer = Inner and then Inner = Substrate then
         --  The general sign test divides out factors that vanish in this case.
         declare
            T : constant Result :=
              Real_Value ((Wavelength * 0.5) / Outer * 0.5);
         begin
            return
              (if T.Ok
               then (Ok => True, Outer => T.Value, Inner => T.Value)
               else Bad (T.Failure));
         end;
      end if;
      declare
         Root0       : constant Real := Fn.Sqrt (Ambient);
         Root_S      : constant Real := Fn.Sqrt (Substrate);
         M           : constant Real := Root0 * Root_S;
         A           : constant Real := Substrate - Ambient;
         B           : constant Real := Inner - M;
         C           : constant Real := M - Outer;
         E           : constant Real := Outer * Root_S - Inner * Root0;
         Same_Bc     : constant Boolean :=
           (B > 0.0 and then C > 0.0) or else (B < 0.0 and then C < 0.0);
         Opposite_Ae : constant Boolean :=
           (A > 0.0 and then E < 0.0) or else (A < 0.0 and then E > 0.0);
      begin
         if not Same_Bc or else Opposite_Ae or else abs A <= 0.0 then
            return
              Bad
                (No_Value_Error ("no solution with both phases in (0, pi/2]"));
         end if;
         declare
            Sa     : constant Real := Fn.Sqrt (abs A);
            Sb     : constant Real := Fn.Sqrt (abs B) * Fn.Sqrt (Inner + M);
            Sc     : constant Real := Fn.Sqrt (abs C) * Fn.Sqrt (M + Outer);
            Se     : constant Real :=
              Fn.Sqrt (abs E) * Fn.Sqrt (Outer * Root_S + Inner * Root0);
            Two_Pi : constant Real := 2.0 * Pi;
            P1     : constant Real := Fn.Arctan (Outer * (Sa * Sb), Se * Sc);
            P2     : constant Real := Fn.Arctan (Inner * (Sa * Sc), Se * Sb);
            T1     : constant Result :=
              Real_Value (P1 / (Two_Pi * Outer) * Wavelength);
            T2     : constant Result :=
              Real_Value (P2 / (Two_Pi * Inner) * Wavelength);
         begin
            if not T1.Ok then
               return Bad (T1.Failure);
            elsif not T2.Ok then
               return Bad (T2.Failure);
            end if;
            return (Ok => True, Outer => T1.Value, Inner => T2.Value);
         end;
      end;
   end V_Coat_Thicknesses;

   function Bragg_Bandwidth (High, Low : Real) return Result is
      S : Status := Check_Positive ("high", High);
   begin
      if S.Ok then
         S := Check_Positive ("low", Low);
      end if;
      if not S.Ok then
         return Failed (S);
      end if;
      return
        Real_Value
          (Real (Long_Float'(4.0 / Ada.Numerics.Pi))
           * Fn.Arctan
               (abs (High - Low), 2.0 * (Fn.Sqrt (High) * Fn.Sqrt (Low))));
   end Bragg_Bandwidth;

end Ricemath_Thinfilm.Quarterwave;
