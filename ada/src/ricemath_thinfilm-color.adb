with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Color
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  A constant that Rust builds from an f64 is built from a Long_Float.
   function C64 (X : Long_Float) return Real
   is (Real (X));

   Pi       : constant Real := Real (Ada.Numerics.Pi);
   Not_Fin  : constant String := "must be finite";
   Not_Real : constant String :=
     "the result is not a finite value of the type";

   function Finite (V : Real) return Boolean
   is (V - V = 0.0);

   function Fail (E : Error) return Result
   is (Ok => False, Failure => E);

   function Fail (E : Error) return Pair_Result
   is (Ok => False, Failure => E);

   function Fail (E : Error) return Triple_Result
   is (Ok => False, Failure => E);

   function Bad_Value return Error
   is (No_Value_Error (Not_Real));

   --  The cube root: exp (log (t) / 3), then one step of Newton's method. T > 0.
   function Cbrt (T : Real) return Real is
      Y : constant Real := Fn.Exp (Fn.Log (T) / 3.0);
   begin
      return Y - (Y - T / (Y * Y)) / 3.0;
   end Cbrt;

   --  sqrt (a * a + b * b) without overflow in the squares.
   function Hypot (A, B : Real) return Real is
      Aa : constant Real := abs A;
      Bb : constant Real := abs B;
      M  : constant Real := Real'Max (Aa, Bb);
   begin
      if M <= 0.0 or else not Finite (M) then
         return M;
      end if;
      return M * Fn.Sqrt ((Aa / M) * (Aa / M) + (Bb / M) * (Bb / M));
   end Hypot;

   --  atan2 (b, a), with 0 for a = b = 0 as in libm.
   function Atan2 (B, A : Real) return Real
   is (if A = 0.0 and then B = 0.0 then 0.0 else Fn.Arctan (B, A));

   --  The hue in [0, 2 pi).
   function Hue (B, A : Real) return Real is
      H : constant Real := Atan2 (B, A);
   begin
      return (if H < 0.0 then H + 2.0 * Pi else H);
   end Hue;

   function Pow7 (X : Real) return Real is
      X2 : constant Real := X * X;
   begin
      return X2 * X2 * X2 * X;
   end Pow7;

   --  Triple helpers: All_Finite is true when every component is finite.
   function All_Finite (V : Triple) return Boolean
   is (for all X of V => Finite (X));

   function Value (V : Real) return Result
   is (if Finite (V) then (Ok => True, Value => V) else Fail (Bad_Value));

   function Triple_Value (V : Triple) return Triple_Result
   is (if All_Finite (V) then (Ok => True, Value => V) else Fail (Bad_Value));

   function Not_Positive (Name : String; V : Real) return Error
   is (Invalid
         (Name, (if Finite (V) then "must be greater than 0" else Not_Fin)));

   function Check_Lab (Name : String; Lab : Triple) return Status
   is (if All_Finite (Lab)
       then (Ok => True)
       else (Ok => False, Failure => Invalid (Name, Not_Fin)));

   function Check_White (White : Triple) return Status is
   begin
      for W of White loop
         if not Finite (W) or else W <= 0.0 then
            return (Ok => False, Failure => Not_Positive ("white", W));
         end if;
      end loop;
      return (Ok => True);
   end Check_White;

   --  Spectrum-like slice: nonempty is checked by the caller; same length, all finite.
   function Check_Weights
     (Name : String; V : Vector; N : Natural) return Status is
   begin
      if V'Length /= N then
         return
           (Ok      => False,
            Failure =>
              Invalid (Name, "must have the same length as the spectrum"));
      end if;
      for X of V loop
         if not Finite (X) then
            return (Ok => False, Failure => Invalid (Name, Not_Fin));
         end if;
      end loop;
      return (Ok => True);
   end Check_Weights;

   function Tristimulus
     (Spectrum, X_Weights, Y_Weights, Z_Weights : Vector) return Triple_Result
   is
      N      : constant Natural := Spectrum'Length;
      Sx, Sy : Real := 0.0;
      Sz, W  : Real := 0.0;
   begin
      if N = 0 then
         return Fail (Invalid ("spectrum", "must not be empty"));
      end if;
      for S of Spectrum loop
         if not Finite (S) then
            return Fail (Invalid ("spectrum", Not_Fin));
         end if;
      end loop;
      declare
         Cx : constant Status := Check_Weights ("x_weights", X_Weights, N);
         Cy : constant Status := Check_Weights ("y_weights", Y_Weights, N);
         Cz : constant Status := Check_Weights ("z_weights", Z_Weights, N);
      begin
         if not Cx.Ok then
            return Fail (Cx.Failure);
         elsif not Cy.Ok then
            return Fail (Cy.Failure);
         elsif not Cz.Ok then
            return Fail (Cz.Failure);
         end if;
      end;
      for I in 0 .. N - 1 loop
         declare
            S : constant Real := Spectrum (Spectrum'First + I);
            X : constant Real := X_Weights (X_Weights'First + I);
            Y : constant Real := Y_Weights (Y_Weights'First + I);
            Z : constant Real := Z_Weights (Z_Weights'First + I);
         begin
            Sx := Sx + S * X;
            Sy := Sy + S * Y;
            Sz := Sz + S * Z;
            W := W + Y;
         end;
      end loop;
      if abs W <= 0.0 then
         return Fail (No_Value_Error ("the sum of the y weights is 0"));
      end if;
      declare
         K : constant Real := C64 (100.0) / W;
      begin
         return Triple_Value ([Sx * K, Sy * K, Sz * K]);
      end;
   end Tristimulus;

   function Chromaticity (XYZ : Triple) return Pair_Result is
      Sum : constant Real := (XYZ (1) + XYZ (2)) + XYZ (3);
      P   : constant Pair := [XYZ (1) / Sum, XYZ (2) / Sum];
   begin
      if not All_Finite (XYZ) then
         return Fail (Invalid ("xyz", Not_Fin));
      elsif abs Sum <= 0.0 then
         return Fail (No_Value_Error ("X + Y + Z is 0"));
      elsif Finite (P (1)) and then Finite (P (2)) then
         return (Ok => True, Value => P);
      end if;
      return Fail (Bad_Value);
   end Chromaticity;

   D3    : constant Real := C64 (216.0 / 24_389.0);
   Kappa : constant Real := C64 (24_389.0 / 27.0);
   C1    : constant Real := C64 (841.0 / 108.0);
   C2    : constant Real := C64 (4.0 / 29.0);

   function F (T : Real) return Real
   is (if T > D3 then Cbrt (T) else T * C1 + C2);

   --  f (t1) - f (t2), exact on the linear segment for a very dark colour.
   function Diff (T1, T2 : Real) return Real
   is (if T1 <= D3 and then T2 <= D3 then (T1 - T2) * C1 else F (T1) - F (T2));

   function Cielab (XYZ, White : Triple) return Triple_Result is
   begin
      for V of XYZ loop
         if not Finite (V) then
            return Fail (Invalid ("xyz", Not_Fin));
         elsif V < 0.0 then
            return Fail (Invalid ("xyz", "must be at least 0"));
         end if;
      end loop;
      declare
         Wh : constant Status := Check_White (White);
      begin
         if not Wh.Ok then
            return Fail (Wh.Failure);
         end if;
      end;
      declare
         Tx    : constant Real := XYZ (1) / White (1);
         Ty    : constant Real := XYZ (2) / White (2);
         Tz    : constant Real := XYZ (3) / White (3);
         L_Str : constant Real :=
           (if Ty <= D3
            then Ty * Kappa
            else C64 (116.0) * Cbrt (Ty) - C64 (16.0));
      begin
         return
           Triple_Value
             ([L_Str,
               C64 (500.0) * Diff (Tx, Ty),
               C64 (200.0) * Diff (Ty, Tz)]);
      end;
   end Cielab;

   Six_29 : constant Long_Float := 6.0 / 29.0;

   function Xyz_From_Cielab (Lab, White : Triple) return Triple_Result is
      Sl : constant Status := Check_Lab ("lab", Lab);
      Sw : constant Status := (if Sl.Ok then Check_White (White) else Sl);
   begin
      if not Sw.Ok then
         return Fail (Sw.Failure);
      end if;
      declare
         Fy   : constant Real := (Lab (1) + C64 (16.0)) / C64 (116.0);
         Fx   : constant Real := Fy + Lab (2) / C64 (500.0);
         Fz   : constant Real := Fy - Lab (3) / C64 (200.0);
         Edge : constant Real := C64 (Six_29);
         Cf   : constant Real := C64 (3.0 * Six_29 * Six_29);
         function Inv (G : Real) return Real
         is (if G > Edge then G * G * G else Cf * (G - C2));
      begin
         return
           Triple_Value
             ([White (1) * Inv (Fx),
               White (2) * Inv (Fy),
               White (3) * Inv (Fz)]);
      end;
   end Xyz_From_Cielab;

   function Cielch (Lab : Triple) return Triple_Result is
      S : constant Status := Check_Lab ("lab", Lab);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      return
        Triple_Value
          ([Lab (1), Hypot (Lab (2), Lab (3)), Hue (Lab (3), Lab (2))]);
   end Cielch;

   --  The error of the first bad colour, lab1 first, or Ok.
   function Check_Pair (Lab1, Lab2 : Triple) return Status is
      S : constant Status := Check_Lab ("lab1", Lab1);
   begin
      return (if S.Ok then Check_Lab ("lab2", Lab2) else S);
   end Check_Pair;

   function Delta_E76 (Lab1, Lab2 : Triple) return Result is
      S : constant Status := Check_Pair (Lab1, Lab2);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      return
        Value
          (Hypot
             (Hypot (Lab2 (1) - Lab1 (1), Lab2 (2) - Lab1 (2)),
              Lab2 (3) - Lab1 (3)));
   end Delta_E76;

   --  The mean hue of CIEDE2000, moved by pi when the hues are more than pi apart.
   function Mean_Hue (H1, H2 : Real; Zero : Boolean) return Real is
      Hs     : constant Real := H1 + H2;
      Two_Pi : constant Real := 2.0 * Pi;
   begin
      if Zero then
         return Hs;
      elsif abs (H1 - H2) <= Pi then
         return Hs * 0.5;
      elsif Hs < Two_Pi then
         return (Hs + Two_Pi) * 0.5;
      end if;
      return (Hs - Two_Pi) * 0.5;
   end Mean_Hue;

   --  The hue weight T of CIEDE2000.
   function Weight_T (Hm, Deg : Real) return Real
   is (1.0
       - C64 (0.17) * Fn.Cos (Hm - C64 (30.0) * Deg)
       + C64 (0.24) * Fn.Cos (2.0 * Hm)
       + C64 (0.32) * Fn.Cos (C64 (3.0) * Hm + C64 (6.0) * Deg)
       - C64 (0.20) * Fn.Cos (C64 (4.0) * Hm - C64 (63.0) * Deg));

   function Delta_E2000 (Lab1, Lab2 : Triple) return Result is
      S : constant Status := Check_Pair (Lab1, Lab2);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      --  An overflowing seventh power makes the Rust ratio nonfinite. Return its
      --  value error before passing that ratio to an elementary function.
      if not Finite
               (Pow7
                  ((Hypot (Lab1 (2), Lab1 (3)) + Hypot (Lab2 (2), Lab2 (3)))
                   * 0.5))
      then
         return Fail (Bad_Value);
      end if;
      declare
         Two_Pi : constant Real := 2.0 * Pi;
         Deg    : constant Real := C64 (Long_Float (Ada.Numerics.Pi) / 180.0);
         P25    : constant Real := C64 (6_103_515_625.0);  --  25^7
         L1     : constant Real := Lab1 (1);
         L2     : constant Real := Lab2 (1);
         Cm7    : constant Real :=
           Pow7
             ((Hypot (Lab1 (2), Lab1 (3)) + Hypot (Lab2 (2), Lab2 (3))) * 0.5);
         G      : constant Real := (1.0 - Fn.Sqrt (Cm7 / (Cm7 + P25))) * 0.5;
         Ap1    : constant Real := Lab1 (2) * (1.0 + G);
         Ap2    : constant Real := Lab2 (2) * (1.0 + G);
         Cp1    : constant Real := Hypot (Ap1, Lab1 (3));
         Cp2    : constant Real := Hypot (Ap2, Lab2 (3));
         H1     : constant Real := Hue (Lab1 (3), Ap1);
         H2     : constant Real := Hue (Lab2 (3), Ap2);
         Prod   : constant Real := Cp1 * Cp2;
         Zero   : constant Boolean := abs Prod <= 0.0;
         Dh0    : constant Real := H2 - H1;
         Dh1    : constant Real :=
           (if Dh0 > Pi
            then Dh0 - Two_Pi
            elsif Dh0 < -Pi
            then Dh0 + Two_Pi
            else Dh0);
         Dh     : constant Real := (if Zero then 0.0 else Dh1);
         Big_Dh : constant Real := 2.0 * Fn.Sqrt (Prod) * Fn.Sin (Dh * 0.5);
         Lm     : constant Real := (L1 + L2) * 0.5;
         Cmp    : constant Real := (Cp1 + Cp2) * 0.5;
         Hm     : constant Real := Mean_Hue (H1, H2, Zero);
         Tt     : constant Real := Weight_T (Hm, Deg);
         Z      : constant Real := (Hm / Deg - C64 (275.0)) / C64 (25.0);
         Dtheta : constant Real := C64 (30.0) * Deg * Fn.Exp (-(Z * Z));
         Cp7    : constant Real := Pow7 (Cmp);
         Rc     : constant Real := 2.0 * Fn.Sqrt (Cp7 / (Cp7 + P25));
         L50    : constant Real := (Lm - C64 (50.0)) * (Lm - C64 (50.0));
         Sl     : constant Real :=
           1.0 + C64 (0.015) * L50 / Fn.Sqrt (C64 (20.0) + L50);
         Sc     : constant Real := 1.0 + C64 (0.045) * Cmp;
         Sh     : constant Real := 1.0 + C64 (0.015) * Cmp * Tt;
         Rt     : constant Real := -Fn.Sin (2.0 * Dtheta) * Rc;
         X      : constant Real := (L2 - L1) / Sl;
         Y      : constant Real := (Cp2 - Cp1) / Sc;
         W      : constant Real := Big_Dh / Sh;
         Radic  : constant Real := X * X + Y * Y + W * W + Rt * Y * W;
      begin
         if not Finite (Radic) then
            return Fail (Bad_Value);
         end if;
         return Value (Fn.Sqrt (Real'Max (Radic, 0.0)));
      end;
   end Delta_E2000;

end Ricemath_Thinfilm.Color;
