with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Angles
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi       : constant Real := Real (Ada.Numerics.Pi);
   Not_Fin  : constant String := "must be finite";
   Not_Real : constant String :=
     "the result is not a finite value of the type";

   function Finite (V : Real) return Boolean
   is (V - V = 0.0);

   function No_Val (Reason : String) return Result
   is (Ok => False, Failure => No_Value_Error (Reason));

   function Pair_Fail (E : Error) return Pair_Result
   is (Ok => False, Failure => E);

   --  The result is finite, else No_Value.
   function Value (V : Real) return Result
   is (if Finite (V) then (Ok => True, Value => V) else No_Val (Not_Real));

   --  The first failing check of the indices, in the order of the arguments.
   function Check_Positive (Name : String; V : Real) return Status
   is (if not Finite (V)
       then (Ok => False, Failure => Invalid (Name, Not_Fin))
       elsif V > 0.0
       then (Ok => True)
       else
         (Ok => False, Failure => Invalid (Name, "must be greater than 0")));

   --  The angle is finite and 0 <= angle < pi/2.
   function Check_Angle (Angle : Real) return Status
   is (if not Finite (Angle)
       then (Ok => False, Failure => Invalid ("angle", Not_Fin))
       elsif Angle >= 0.0 and then Angle < Pi * 0.5
       then (Ok => True)
       else
         (Ok      => False,
          Failure =>
            Invalid ("angle", "must be at least 0 and less than pi/2")));

   function Check_Indices (Incident, Transmitted : Real) return Status is
      S : constant Status := Check_Positive ("incident", Incident);
   begin
      return (if S.Ok then Check_Positive ("transmitted", Transmitted) else S);
   end Check_Indices;

   function Check_Three (Incident, Transmitted, Angle : Real) return Status is
      S : constant Status := Check_Indices (Incident, Transmitted);
   begin
      return (if S.Ok then Check_Angle (Angle) else S);
   end Check_Three;

   function Brewster_Angle (Incident, Transmitted : Real) return Result is
      S : constant Status := Check_Indices (Incident, Transmitted);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return Value (Fn.Arctan (Transmitted, Incident));
   end Brewster_Angle;

   function Critical_Angle (Incident, Transmitted : Real) return Result is
      S : constant Status := Check_Indices (Incident, Transmitted);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      elsif Transmitted >= Incident then
         return No_Val ("no total internal reflection");
      end if;
      declare
         Gap : constant Real :=
           Fn.Sqrt ((Incident - Transmitted) * (Incident + Transmitted));
      begin
         if Finite (Gap) and then Gap > 0.0 then
            return Value (Fn.Arctan (Transmitted, Gap));
         end if;
         --  The gap overflowed or underflowed: use the normalized form.
         declare
            Ratio  : constant Real := Transmitted / Incident;
            Scaled : constant Real :=
              Fn.Sqrt (((Incident - Transmitted) / Incident) * (1.0 + Ratio));
         begin
            return Value (Fn.Arctan (Ratio, Scaled));
         end;
      end;
   end Critical_Angle;

   function Refraction_Angle
     (Incident, Transmitted, Angle : Real) return Result
   is
      S : constant Status := Check_Three (Incident, Transmitted, Angle);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      declare
         Sn : constant Real := (Incident * Fn.Sin (Angle)) / Transmitted;
      begin
         if Sn > 1.0 then
            return No_Val ("total internal reflection");
         end if;
         return Value (Fn.Arctan (Sn, Fn.Sqrt ((1.0 - Sn) * (1.0 + Sn))));
      end;
   end Refraction_Angle;

   function Tir_Phase_Shifts
     (Incident, Transmitted, Angle : Real) return Pair_Result
   is
      S : constant Status := Check_Three (Incident, Transmitted, Angle);
   begin
      if not S.Ok then
         return Pair_Fail (S.Failure);
      elsif Transmitted >= Incident then
         return Pair_Fail (No_Value_Error ("no total internal reflection"));
      end if;
      declare
         N   : constant Real := Transmitted / Incident;
         Sn  : constant Real := Fn.Sin (Angle);
         Cs  : constant Real := Fn.Cos (Angle);
         W2  : constant Real := Sn * Sn - N * N;
         W   : Real;
         Phi : Pair;
      begin
         if W2 <= 0.0 then
            return
              Pair_Fail
                (No_Value_Error ("angle is not beyond the critical angle"));
         end if;
         W := Fn.Sqrt (W2);
         Phi :=
           [-(Fn.Arctan (W, Cs) * 2.0), -(Fn.Arctan (W, N * N * Cs) * 2.0)];
         for V of Phi loop
            if not Finite (V) then
               return Pair_Fail (No_Value_Error (Not_Real));
            end if;
         end loop;
         return (Ok => True, Value => Phi);
      end;
   end Tir_Phase_Shifts;

   function Tir_Phase_Difference
     (Incident, Transmitted, Angle : Real) return Result
   is
      P : constant Pair_Result :=
        Tir_Phase_Shifts (Incident, Transmitted, Angle);
   begin
      if not P.Ok then
         return (Ok => False, Failure => P.Failure);
      end if;
      return Value (P.Value (2) - P.Value (1));
   end Tir_Phase_Difference;

   function Penetration_Depth
     (Incident, Transmitted, Angle, Wavelength : Real) return Result
   is
      S  : constant Status := Check_Three (Incident, Transmitted, Angle);
      Sw : constant Status :=
        (if S.Ok then Check_Positive ("wavelength", Wavelength) else S);
   begin
      if not Sw.Ok then
         return (Ok => False, Failure => Sw.Failure);
      elsif Transmitted >= Incident then
         return No_Val ("no total internal reflection");
      end if;
      declare
         Sn  : constant Real := Fn.Sin (Angle);
         Gap : constant Real :=
           Sn * Sn - (Transmitted / Incident) * (Transmitted / Incident);
      begin
         if Gap <= 0.0 then
            return No_Val ("angle is not beyond the critical angle");
         end if;
         return Value (Wavelength / (2.0 * Pi * Incident * Fn.Sqrt (Gap)));
      end;
   end Penetration_Depth;

   ---------------------------------------------------------------------------
   --  Uncertain forms
   ---------------------------------------------------------------------------

   function Image (N : Note) return String
   is (case N.Kind is
         when Clear       => "clear",
         when Near_Limit  =>
           "near_limit: " & Ricemath_Thinfilm.Image (N.Detail),
         when Unavailable =>
           "unavailable: " & Ricemath_Thinfilm.Image (N.Detail));

   function Value (O : Output) return Real is
   begin
      if not O.Available then
         raise Unavailable_Output with Ricemath_Thinfilm.Image (O.Nt.Detail);
      end if;
      return O.Val;
   end Value;

   function Std_Dev (O : Output) return Real is
   begin
      if not O.Available then
         raise Unavailable_Output with Ricemath_Thinfilm.Image (O.Nt.Detail);
      end if;
      return O.Dev;
   end Std_Dev;

   function Note_Of (O : Output) return Note
   is (O.Nt);

   function Make_Output
     (Value, Std_Dev : Real; N : Note := (others => <>)) return Output
   is (Available => True, Val => Value, Dev => Std_Dev, Nt => N);

   function Make_Unavailable (Reason : String) return Output
   is (Available => False,
       Val       => 0.0,
       Dev       => 0.0,
       Nt        => (Kind => Unavailable, Detail => To_Text (Reason)));

   function Check_Std_Dev (Z : Measured_Complex) return Status is
   begin
      if not Finite (Z.Re.Std_Dev) or else Z.Re.Std_Dev < 0.0 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("std_dev", "must be finite and not negative: re"));
      elsif not Finite (Z.Im.Std_Dev) or else Z.Im.Std_Dev < 0.0 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("std_dev", "must be finite and not negative: im"));
      end if;
      return (Ok => True);
   end Check_Std_Dev;

   type Kind is
     (Brewster, Critical, Refraction, Phase_S, Phase_P, Difference, Depth);

   subtype Vec is Gradient;

   function Input_Name (I : Positive) return String
   is (case I is
         when 1      => "incident",
         when 2      => "transmitted",
         when 3      => "angle",
         when others => "wavelength");

   function Check_Std (U : Vec; N : Positive) return Status is
   begin
      for I in 1 .. N loop
         if not Finite (U (I)) or else U (I) < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid
                   ("std_dev",
                    "must be finite and not negative: " & Input_Name (I)));
         end if;
      end loop;
      return (Ok => True);
   end Check_Std;

   --  Partial derivatives of the output of kind K at the nominal inputs V.
   function Slopes (K : Kind; V : Vec) return Gradient is
      A  : constant Real := V (1);
      B  : constant Real := V (2);
      Th : constant Real := V (3);
      Wl : constant Real := V (4);
      N  : constant Real := B / A;
   begin
      if K = Brewster then
         declare
            H : constant Real := Fn.Sqrt (A * A + B * B);
         begin
            return [-(B / H) / H, (A / H) / H, 0.0, 0.0];
         end;
      elsif K = Critical then
         declare
            H : constant Real := Fn.Sqrt ((1.0 - N) * (1.0 + N));
         begin
            return [-N / (A * H), 1.0 / (A * H), 0.0, 0.0];
         end;
      end if;
      declare
         Sn : constant Real := Fn.Sin (Th);
         Cs : constant Real := Fn.Cos (Th);
      begin
         if K = Refraction then
            declare
               S : constant Real := A * Sn / B;
               H : constant Real := Fn.Sqrt ((1.0 - S) * (1.0 + S));
            begin
               return [Sn / (B * H), -S / (B * H), (A / B) * Cs / H, 0.0];
            end;
         end if;
         declare
            W  : constant Real := Fn.Sqrt (Sn * Sn - N * N);
            Dn : constant Vec := [-N / A, 1.0 / A, 0.0, 0.0];
            Y  : constant Real := Wl / (2.0 * Pi * A * W);
            Gs : Vec;
            Gp : Vec;
            Dp : Vec;
         begin
            for I in Vec'Range loop
               declare
                  Da : constant Real := (if I = 3 then 1.0 else 0.0);
                  Dw : constant Real := (Sn * Cs * Da - N * Dn (I)) / W;
                  D  : constant Real := N * N * Cs;
               begin
                  Gs (I) := -2.0 * (Cs * Dw + W * Sn * Da) / (Cs * Cs + W * W);
                  Gp (I) :=
                    -2.0
                    * (D * Dw - W * (2.0 * N * Cs * Dn (I) - N * N * Sn * Da))
                    / (D * D + W * W);
                  Dp (I) :=
                    -Y * Dw / W
                    - (if I = 1 then Y / A else 0.0)
                    + (if I = 4 then 1.0 / (2.0 * Pi * A * W) else 0.0);
               end;
            end loop;
            case K is
               when Phase_S    =>
                  return Gs;

               when Phase_P    =>
                  return Gp;

               when Difference =>
                  return [for I in Vec'Range => Gp (I) - Gs (I)];

               when others     =>
                  return Dp;
            end case;
         end;
      end;
   end Slopes;

   --  The note of the call: an input within 2 Std_Dev of its limit, or the edge where
   --  incident sin (angle) = transmitted.
   function Limit_Note (K : Kind; V, U : Vec; N : Positive) return Note is
      Near : Note := (others => <>);
   begin
      for I in 1 .. N loop
         declare
            Lo : constant Real := V (I) - 2.0 * U (I);
            Hi : constant Real := V (I) + 2.0 * U (I);
         begin
            if (if I = 3 then Lo < 0.0 or else Hi >= Pi * 0.5 else Lo <= 0.0)
            then
               return (Kind => Near_Limit, Detail => To_Text (Input_Name (I)));
            end if;
         end;
      end loop;
      if K /= Brewster then
         declare
            Edge : constant Vec :=
              (if K = Critical
               then [1.0, -1.0, 0.0, 0.0]
               else [-Fn.Sin (V (3)), 1.0, -V (1) * Fn.Cos (V (3)), 0.0]);
            Dist : constant Real :=
              (if K = Critical
               then V (1) - V (2)
               else V (2) - V (1) * Fn.Sin (V (3)));
            Sum  : Real := 0.0;
            Any  : Boolean := False;
         begin
            for I in 1 .. N loop
               Sum := Sum + (Edge (I) * U (I))**2;
               Any := Any or else U (I) > 0.0;
            end loop;
            if Any and then abs Dist <= 2.0 * Fn.Sqrt (Sum) then
               Near :=
                 (Kind   => Near_Limit,
                  Detail => To_Text ("incident sin(angle) = transmitted"));
            end if;
         end;
      end if;
      return Near;
   end Limit_Note;

   function Build
     (Nominal : Real; G, U : Vec; N : Positive; Nt : Note) return Output
   is
      Sum : Real := 0.0;
   begin
      for I in 1 .. N loop
         Sum := Sum + (G (I) * U (I))**2;
      end loop;
      if not Finite (Sum) then
         return Make_Unavailable ("the standard deviation is not finite");
      end if;
      return Make_Output (Nominal, Fn.Sqrt (Sum), Nt);
   end Build;

   function Single
     (K : Kind; V, U : Vec; N : Positive; Plain : Result)
      return Measured_Result
   is
      S : constant Status := Check_Std (U, N);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      elsif not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      declare
         G : constant Vec := Slopes (K, V);
         O : constant Output :=
           Build (Plain.Value, G, U, N, Limit_Note (K, V, U, N));
      begin
         if not O.Available then
            --  One output with no value left is an error.
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error (Ricemath_Thinfilm.Image (O.Nt.Detail)));
         end if;
         return (Ok => True, Item => O, Grad => G);
      end;
   end Single;

   function Brewster_Angle
     (Incident, Transmitted : Measured) return Measured_Result
   is (Single
         (Brewster,
          [Incident.Value, Transmitted.Value, 0.0, 0.0],
          [Incident.Std_Dev, Transmitted.Std_Dev, 0.0, 0.0],
          2,
          Brewster_Angle (Incident.Value, Transmitted.Value)));

   function Critical_Angle
     (Incident, Transmitted : Measured) return Measured_Result
   is (Single
         (Critical,
          [Incident.Value, Transmitted.Value, 0.0, 0.0],
          [Incident.Std_Dev, Transmitted.Std_Dev, 0.0, 0.0],
          2,
          Critical_Angle (Incident.Value, Transmitted.Value)));

   function Refraction_Angle
     (Incident, Transmitted, Angle : Measured) return Measured_Result
   is (Single
         (Refraction,
          [Incident.Value, Transmitted.Value, Angle.Value, 0.0],
          [Incident.Std_Dev, Transmitted.Std_Dev, Angle.Std_Dev, 0.0],
          3,
          Refraction_Angle (Incident.Value, Transmitted.Value, Angle.Value)));

   function Tir_Phase_Difference
     (Incident, Transmitted, Angle : Measured) return Measured_Result
   is (Single
         (Difference,
          [Incident.Value, Transmitted.Value, Angle.Value, 0.0],
          [Incident.Std_Dev, Transmitted.Std_Dev, Angle.Std_Dev, 0.0],
          3,
          Tir_Phase_Difference
            (Incident.Value, Transmitted.Value, Angle.Value)));

   function Penetration_Depth
     (Incident, Transmitted, Angle, Wavelength : Measured)
      return Measured_Result
   is (Single
         (Depth,
          [Incident.Value, Transmitted.Value, Angle.Value, Wavelength.Value],
          [Incident.Std_Dev,
           Transmitted.Std_Dev,
           Angle.Std_Dev,
           Wavelength.Std_Dev],
          4,
          Penetration_Depth
            (Incident.Value,
             Transmitted.Value,
             Angle.Value,
             Wavelength.Value)));

   function Tir_Phase_Shifts
     (Incident, Transmitted, Angle : Measured) return Pair_Measured_Result
   is
      V : constant Vec :=
        [Incident.Value, Transmitted.Value, Angle.Value, 0.0];
      U : constant Vec :=
        [Incident.Std_Dev, Transmitted.Std_Dev, Angle.Std_Dev, 0.0];
      S : constant Status := Check_Std (U, 3);
      P : constant Pair_Result :=
        Tir_Phase_Shifts (Incident.Value, Transmitted.Value, Angle.Value);
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      elsif not P.Ok then
         return (Ok => False, Failure => P.Failure);
      end if;
      declare
         Nt : constant Note := Limit_Note (Phase_S, V, U, 3);
         Gs : constant Vec := Slopes (Phase_S, V);
         Gp : constant Vec := Slopes (Phase_P, V);
         Os : constant Output := Build (P.Value (1), Gs, U, 3, Nt);
         Op : constant Output := Build (P.Value (2), Gp, U, 3, Nt);
      begin
         if not Os.Available and then not Op.Available then
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error (Ricemath_Thinfilm.Image (Os.Nt.Detail)));
         end if;
         return (Ok => True, Items => [Os, Op], Grads => [Gs, Gp]);
      end;
   end Tir_Phase_Shifts;

end Ricemath_Thinfilm.Angles;
