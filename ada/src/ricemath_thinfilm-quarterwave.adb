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
      function Check_Inputs return Status is
         R : Status := Check_Positive ("ambient", Ambient);
      begin
         if R.Ok then
            R := Check_Positive ("outer", Outer);
         end if;
         if R.Ok then
            R := Check_Positive ("inner", Inner);
         end if;
         if R.Ok then
            R := Check_Positive ("substrate", Substrate);
         end if;
         if R.Ok then
            R := Check_Positive ("wavelength", Wavelength);
         end if;
         return R;
      end Check_Inputs;

      S : constant Status := Check_Inputs;

      function Bad (E : Error) return Pair_Result
      is ((Ok => False, Failure => E));
   begin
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
         goto Out_Label;
      end if;
      <<Out_Label>>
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
     (Nominal   : Real;
      G, V, U   : Vec;
      N         : Positive;
      Rho       : Real;
      Names     : Name_List;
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
     (Index, Wavelength, Tangential_Index : Measured; Rho : Real := 0.0)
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
               Low :=
                 Low or else (U (I) > 0.0 and then V (I) - 2.0 * U (I) <= 0.0);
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

   ---------------------------------------------------------------------------
   --  V coat thicknesses: forward-mode slopes over the five inputs
   ---------------------------------------------------------------------------

   type Dual is record
      V : Real;
      G : V_Coat_Gradient;
   end record;

   function Const (X : Real) return Dual
   is (V => X, G => [others => 0.0]);

   function Seed (X : Real; K : Positive) return Dual is
      D : Dual := Const (X);
   begin
      D.G (K) := 1.0;
      return D;
   end Seed;

   function "+" (A, B : Dual) return Dual is
      R : Dual := (V => A.V + B.V, G => [others => 0.0]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual := (V => A.V - B.V, G => [others => 0.0]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";

   function "-" (A : Dual) return Dual
   is (Const (0.0) - A);

   function "*" (A, B : Dual) return Dual is
      R : Dual := (V => A.V * B.V, G => [others => 0.0]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      R : Dual := (V => A.V / B.V, G => [others => 0.0]);
   begin
      for I in R.G'Range loop
         R.G (I) := (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V);
      end loop;
      return R;
   end "/";

   function Sqrt (A : Dual) return Dual is
      S : constant Real := Fn.Sqrt (A.V);
      R : Dual := (V => S, G => [others => 0.0]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) / (2.0 * S);
      end loop;
      return R;
   end Sqrt;

   function Sqrt_Abs (A : Dual) return Dual
   is (if A.V < 0.0 then Sqrt (-A) else Sqrt (A));

   function Atan2 (Y, X : Dual) return Dual is
      R : Dual := (V => Fn.Arctan (Y.V, X.V), G => [others => 0.0]);
      H : constant Real := X.V * X.V + Y.V * Y.V;
   begin
      for I in R.G'Range loop
         R.G (I) := (X.V * Y.G (I) - Y.V * X.G (I)) / H;
      end loop;
      return R;
   end Atan2;

   Outer_Name : aliased constant String := "outer";
   Inner_Name : aliased constant String := "inner";
   VC_Names   : constant array (1 .. 5) of Name_Ref :=
     [Ambient_Name'Access,
      Outer_Name'Access,
      Inner_Name'Access,
      Substrate_Name'Access,
      Wavelength_Name'Access];

   B_Name : aliased constant String := "inner - sqrt(ambient substrate)";
   C_Name : aliased constant String := "sqrt(ambient substrate) - outer";
   A_Name : aliased constant String := "substrate - ambient";
   E_Name : aliased constant String :=
     "outer sqrt(substrate) - inner sqrt(ambient)";

   --  Std_Dev of the sum of G (I) x (I): inputs with Std_Dev 0 are left out.
   function VC_Deviation
     (G : V_Coat_Gradient; U : V_Coat_Gradient; Rho : Real) return Real
   is
      Sum : Real := 0.0;
   begin
      for I in 1 .. 5 loop
         for J in 1 .. 5 loop
            if U (I) > 0.0 and then U (J) > 0.0 then
               Sum :=
                 Sum
                 + G (I)
                   * U (I)
                   * G (J)
                   * U (J)
                   * (if I = J then 1.0 else Rho);
            end if;
         end loop;
      end loop;
      return Fn.Sqrt (Real'Max (Sum, 0.0));
   end VC_Deviation;

   function V_Coat_Thicknesses
     (Ambient, Outer, Inner, Substrate, Wavelength : Measured;
      Rho                                          : Real := 0.0)
      return V_Coat_Measured_Result
   is
      Vv : constant V_Coat_Gradient :=
        [Ambient.Value,
         Outer.Value,
         Inner.Value,
         Substrate.Value,
         Wavelength.Value];
      U  : constant V_Coat_Gradient :=
        [Ambient.Std_Dev,
         Outer.Std_Dev,
         Inner.Std_Dev,
         Substrate.Std_Dev,
         Wavelength.Std_Dev];
      S  : constant Status := Check ("", [U (1), U (2), U (3), U (4)], 4, Rho);
      Sw : constant Status := Check ("", [U (5), 0.0, 0.0, 0.0], 1, Rho);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      elsif not Sw.Ok then
         return (Ok => False, Failure => Sw.Failure);
      elsif Rho * 4.0 < -1.0 then
         return
           (Ok      => False,
            Failure => Invalid ("correlation", "not a correlation matrix"));
      end if;
      declare
         Plain : constant Pair_Result :=
           V_Coat_Thicknesses (Vv (1), Vv (2), Vv (3), Vv (4), Vv (5));
      begin
         if not Plain.Ok then
            return (Ok => False, Failure => Plain.Failure);
         end if;
         declare
            X : constant array (1 .. 5) of Dual :=
              [Seed (Vv (1), 1),
               Seed (Vv (2), 2),
               Seed (Vv (3), 3),
               Seed (Vv (4), 4),
               Seed (Vv (5), 5)];

            Index_U    : constant Boolean :=
              U (1) > 0.0
              or else U (2) > 0.0
              or else U (3) > 0.0
              or else U (4) > 0.0;
            Any_U      : constant Boolean := Index_U or else U (5) > 0.0;
            Near_Equal : Boolean := Index_U;
            T1, T2     : Dual;
            Nt         : Ang.Note := (others => <>);

            function Near_Zero (D : Dual) return Boolean
            is (Any_U and then abs D.V <= 2.0 * VC_Deviation (D.G, U, Rho));

            procedure Note_Near_Limit (A, B, C, E : Dual) is
            begin
               for I in 1 .. 5 loop
                  if U (I) > 0.0 and then Vv (I) - 2.0 * U (I) <= 0.0 then
                     Nt :=
                       (Kind   => Ang.Near_Limit,
                        Detail => To_Text (VC_Names (I).all));
                     exit;
                  end if;
               end loop;
               if Ang."=" (Nt.Kind, Ang.Clear) then
                  if Near_Zero (A) then
                     Nt :=
                       (Kind => Ang.Near_Limit, Detail => To_Text (A_Name));
                  elsif Near_Zero (B) then
                     Nt :=
                       (Kind => Ang.Near_Limit, Detail => To_Text (B_Name));
                  elsif Near_Zero (C) then
                     Nt :=
                       (Kind => Ang.Near_Limit, Detail => To_Text (C_Name));
                  elsif Near_Zero (E) then
                     Nt :=
                       (Kind => Ang.Near_Limit, Detail => To_Text (E_Name));
                  end if;
               end if;
            end Note_Near_Limit;

            --  The Output of one thickness: its slopes first, then the std_dev.
            procedure Make
              (T    : Dual;
               Item : out Ang.Output;
               Grad : out V_Coat_Gradient;
               Ok   : in out Boolean)
            is
               Sd : Real;
            begin
               Grad := [others => 0.0];
               for I in 1 .. 5 loop
                  if U (I) > 0.0 and then not Is_Finite (T.G (I)) then
                     Item := Ang.Make_Unavailable (VC_Names (I).all);
                     return;
                  end if;
               end loop;
               Sd := VC_Deviation (T.G, U, Rho);
               if not Is_Finite (Sd) then
                  Item :=
                    Ang.Make_Unavailable
                      ("input uncertainty gives a nonfinite std_dev");
                  return;
               end if;
               for I in 1 .. 5 loop
                  if Is_Finite (T.G (I)) then
                     Grad (I) := T.G (I);
                  end if;
               end loop;
               Item := Ang.Make_Output (T.V, Sd, Nt);
               Ok := True;
            end Make;

            R   : V_Coat_Measured_Result;
            Any : Boolean := False;
         begin
            for K in 2 .. 4 loop
               declare
                  D : constant Dual := X (K) - X (1);
               begin
                  Near_Equal :=
                    Near_Equal
                    and then abs D.V <= 2.0 * VC_Deviation (D.G, U, Rho);
               end;
            end loop;
            if Near_Equal then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error
                      ("ambient, outer, inner, substrate: equal point has no"
                       & " single slope"));
            end if;
            if Vv (1) = Vv (2)
              and then Vv (2) = Vv (3)
              and then Vv (3) = Vv (4)
            then
               T1 := Const (Plain.Outer);
               T2 := Const (Plain.Inner);
               T1.G (5) := 1.0 / (4.0 * Vv (2));
               T2.G (5) := 1.0 / (4.0 * Vv (3));
            else
               declare
                  Tp : constant Dual := Const (2.0 * Pi);
                  M  : constant Dual := Sqrt (X (1)) * Sqrt (X (4));
                  A  : constant Dual := X (4) - X (1);
                  B  : constant Dual := X (3) - M;
                  C  : constant Dual := M - X (2);
                  P  : constant Dual := X (2) * Sqrt (X (4));
                  Q  : constant Dual := X (3) * Sqrt (X (1));
                  E  : constant Dual := P - Q;
                  Sa : constant Dual := Sqrt_Abs (A);
                  Sb : constant Dual := Sqrt_Abs (B) * Sqrt (X (3) + M);
                  Sc : constant Dual := Sqrt_Abs (C) * Sqrt (M + X (2));
                  Se : constant Dual := Sqrt_Abs (E) * Sqrt (P + Q);
                  P1 : constant Dual := Atan2 (X (2) * (Sa * Sb), Se * Sc);
                  P2 : constant Dual := Atan2 (X (3) * (Sa * Sc), Se * Sb);
               begin
                  T1 := P1 / (Tp * X (2)) * X (5);
                  T2 := P2 / (Tp * X (3)) * X (5);
                  T1.V := Plain.Outer;
                  T2.V := Plain.Inner;
                  Note_Near_Limit (A, B, C, E);
               end;
            end if;
            R := (Ok => True, others => <>);
            declare
               Ok1, Ok2 : Boolean := False;
            begin
               Make (T1, R.Outer_Item, R.Outer_Grad, Ok1);
               Make (T2, R.Inner_Item, R.Inner_Grad, Ok2);
               Any := Ok1 or else Ok2;
            end;
            if not Any then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("no thickness has a finite uncertainty"));
            end if;
            return R;
         end;
      end;
   end V_Coat_Thicknesses;

end Ricemath_Thinfilm.Quarterwave;
