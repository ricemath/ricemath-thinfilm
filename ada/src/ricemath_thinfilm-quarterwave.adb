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

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   High_Name      : aliased constant String := "high";
   Low_Name       : aliased constant String := "low";
   Ambient_Name   : aliased constant String := "ambient";
   Substrate_Name : aliased constant String := "substrate";
   type Name_Ref is access constant String;
   type Name_List is array (Positive range <>) of Name_Ref;

   subtype Vec is Gradient;

   function Is_Finite (V : Real) return Boolean
   is (V - V = 0.0);

   --  Std_Dev and Rho checks, before any other work.
   function Check
     (Names : String; U : Vec; N : Positive; Rho : Real) return Status
   is
      pragma Unreferenced (Names);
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
   end Check;

   --  Standard deviation of the sum of G (I) x (I): the full gradient and the matrix
   --  with 1 on the diagonal and Rho elsewhere.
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

   --  The note: an input within 2 Std_Dev of 0 (the first one), or the seam.
   function Finish
     (Nominal : Real;
      G, V, U : Vec;
      N       : Positive;
      Rho     : Real;
      Names   : Name_List;
      Seam      : Boolean := False;
      Seam_Name : String := "high") return Measured_Result
   is
      Nt : Ang.Note := (others => <>);
      Sd : constant Real := Deviation (G, U, N, Rho);
   begin
      if Seam then
         Nt := (Kind => Ang.Near_Limit, Detail => To_Text (Seam_Name));
      end if;
      for I in 1 .. N loop
         if U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0 then
            Nt := (Kind => Ang.Near_Limit, Detail => To_Text (Names (I).all));
            exit;
         end if;
      end loop;
      if not Is_Finite (Sd) then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("the standard deviation is not finite"));
      end if;
      return
        (Ok => True, Item => Ang.Make_Output (Nominal, Sd, Nt), Grad => G);
   end Finish;

   function Ideal_Ar_Index
     (Ambient, Substrate : Measured; Rho : Real := 0.0) return Measured_Result
   is
      U : constant Vec := [Ambient.Std_Dev, Substrate.Std_Dev, 0.0, 0.0];
      V : constant Vec := [Ambient.Value, Substrate.Value, 0.0, 0.0];
      S : constant Status := Check ("", U, 2, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Ideal_Ar_Index (Ambient.Value, Substrate.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         return
           Finish
             (Plain.Value,
              [Plain.Value / (2.0 * V (1)),
               Plain.Value / (2.0 * V (2)),
               0.0,
               0.0],
              V,
              U,
              2,
              Rho,
              [Ambient_Name'Access, Substrate_Name'Access]);
      end;
   end Ideal_Ar_Index;

   function Bragg_Bandwidth
     (High, Low : Measured; Rho : Real := 0.0) return Measured_Result
   is
      U : constant Vec := [High.Std_Dev, Low.Std_Dev, 0.0, 0.0];
      V : constant Vec := [High.Value, Low.Value, 0.0, 0.0];
      S : constant Status := Check ("", U, 2, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result := Bragg_Bandwidth (High.Value, Low.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            H    : constant Real := High.Value;
            L    : constant Real := Low.Value;
            Den  : constant Real := 2.0 * (Fn.Sqrt (H) * Fn.Sqrt (L));
            D    : constant Real := H - L;
            K    : constant Real := Real (Long_Float'(4.0 / Ada.Numerics.Pi));
            --  Gradient of the side with sign Sg of the difference.
            function Side (Sg : Real) return Vec is
               Num : constant Real := Sg * D;
               Q   : constant Real := Den * Den + Num * Num;
            begin
               return
                 [K * (Den * Sg - Num * (Den / (2.0 * H))) / Q,
                  K * (-Den * Sg - Num * (Den / (2.0 * L))) / Q,
                  0.0,
                  0.0];
            end Side;
            Pos  : constant Vec := Side (1.0);
            Neg  : constant Vec := Side (-1.0);
            Sdd  : constant Real :=
              Fn.Sqrt
                (Real'Max
                   (U (1) * U (1) + U (2) * U (2) - 2.0 * Rho * U (1) * U (2),
                    0.0));
            Any  : constant Boolean := U (1) > 0.0 or else U (2) > 0.0;
            Near : constant Boolean := abs D <= 2.0 * Sdd;
            G    : constant Vec :=
              (if Near
               then
                 (if Deviation (Neg, U, 2, Rho) > Deviation (Pos, U, 2, Rho)
                  then Neg
                  else Pos)
               elsif D > 0.0
               then Pos
               else Neg);
         begin
            return
              Finish
                (Plain.Value,
                 G,
                 V,
                 U,
                 2,
                 Rho,
                 [High_Name'Access, Low_Name'Access],
                 Seam => Near and then Any);
         end;
      end;
   end Bragg_Bandwidth;

   function Bragg_Reflectance
     (High, Low          : Measured;
      Pairs              : Interfaces.Unsigned_32;
      Ambient, Substrate : Measured;
      Rho                : Real := 0.0) return Measured_Result
   is
      U : constant Vec :=
        [High.Std_Dev, Low.Std_Dev, Ambient.Std_Dev, Substrate.Std_Dev];
      V : constant Vec :=
        [High.Value, Low.Value, Ambient.Value, Substrate.Value];
      S : constant Status := Check ("", U, 4, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Bragg_Reflectance
             (High.Value, Low.Value, Pairs, Ambient.Value, Substrate.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Np : constant Real := Real (Pairs);
            A  : constant Real := V (3);
            Sb : constant Real := V (4);
            G  : Vec;
         begin
            if Pairs = 0 then
               declare
                  Q  : constant Real := (A - Sb) / (A + Sb);
                  Dn : constant Real := (A + Sb) * (A + Sb);
               begin
                  G :=
                    [0.0,
                     0.0,
                     2.0 * Q * (2.0 * Sb / Dn),
                     2.0 * Q * (-2.0 * A / Dn)];
               end;
            else
               declare
                  Lg : constant Real :=
                    Np * Fn.Log (V (1) / V (2)) + 0.5 * Fn.Log (Sb / A);
                  T  : constant Real := Fn.Tanh (Lg);
                  F  : constant Real := 2.0 * T * (1.0 - T * T);
               begin
                  G :=
                    [F * Np / V (1),
                     -F * Np / V (2),
                     -F * 0.5 / A,
                     F * 0.5 / Sb];
               end;
            end if;
            return
              Finish
                (Plain.Value,
                 G,
                 V,
                 U,
                 4,
                 Rho,
                 [High_Name'Access,
                  Low_Name'Access,
                  Ambient_Name'Access,
                  Substrate_Name'Access]);
         end;
      end;
   end Bragg_Reflectance;

   Index_Name      : aliased constant String := "index";
   Wavelength_Name : aliased constant String := "wavelength";
   Tangential_Name : aliased constant String := "tangential_index";
   Film_Name       : aliased constant String := "film";

   function Quarter_Wave_Thickness
     (Index, Wavelength, Tangential_Index : Measured;
      Rho                                 : Real := 0.0)
      return Measured_Result
   is
      U : constant Vec :=
        [Index.Std_Dev, Wavelength.Std_Dev, Tangential_Index.Std_Dev, 0.0];
      V : constant Vec :=
        [Index.Value, Wavelength.Value, Tangential_Index.Value, 0.0];
      S : constant Status := Check ("", U, 3, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Quarter_Wave_Thickness (V (1), V (2), V (3));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            Gap  : constant Real := (V (1) - V (3)) * (V (1) + V (3));
            C    : constant Real := Fn.Sqrt (Gap);
            C3   : constant Real := Gap * C;
            G    : constant Vec :=
              [-V (2) * V (1) / (4.0 * C3),
               1.0 / (4.0 * C),
               V (2) * V (3) / (4.0 * C3),
               0.0];
            Gg   : constant Vec := [2.0 * V (1), 0.0, -2.0 * V (3), 0.0];
            Near : constant Boolean :=
              (U (1) > 0.0 or else U (2) > 0.0 or else U (3) > 0.0)
              and then abs Gap <= 2.0 * Deviation (Gg, U, 3, Rho);
            Low  : Boolean := False;
         begin
            for I in 1 .. 3 loop
               Low := Low or else (U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0);
            end loop;
            return
              Finish
                (Plain.Value,
                 G,
                 V,
                 U,
                 3,
                 Rho,
                 [Index_Name'Access,
                  Wavelength_Name'Access,
                  Tangential_Name'Access],
                 Seam      => Near and then not Low,
                 Seam_Name => "tangential_index");
         end;
      end;
   end Quarter_Wave_Thickness;

   function Quarter_Wave_Ar_Reflectance
     (Ambient, Film, Substrate : Measured; Rho : Real := 0.0)
      return Measured_Result
   is
      U : constant Vec :=
        [Ambient.Std_Dev, Film.Std_Dev, Substrate.Std_Dev, 0.0];
      V : constant Vec := [Ambient.Value, Film.Value, Substrate.Value, 0.0];
      S : constant Status := Check ("", U, 3, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Plain : constant Result :=
           Quarter_Wave_Ar_Reflectance (V (1), V (2), V (3));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            M2 : constant Real := V (1) * V (3);
            F2 : constant Real := V (2) * V (2);
            Q  : constant Real := M2 + F2;
            R  : constant Real := (M2 - F2) / Q;
            Dm : constant Real := 2.0 * R * (2.0 * F2 / (Q * Q));
            G  : constant Vec :=
              [Dm * V (3),
               2.0 * R * (-2.0 * M2 / (Q * Q)) * 2.0 * V (2),
               Dm * V (1),
               0.0];
         begin
            return
              Finish
                (Plain.Value,
                 G,
                 V,
                 U,
                 3,
                 Rho,
                 [Ambient_Name'Access,
                  Film_Name'Access,
                  Substrate_Name'Access]);
         end;
      end;
   end Quarter_Wave_Ar_Reflectance;

end Ricemath_Thinfilm.Quarterwave;
