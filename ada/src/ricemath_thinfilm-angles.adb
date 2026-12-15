with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Thinfilm.Angles
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi       : constant Real := Real (Ada.Numerics.Pi);
   Not_Fin  : constant String := "must be finite";
   Not_Real : constant String := "the result is not a finite value of the type";

   function Finite (V : Real) return Boolean
   is (V - V = 0.0);

   function Fail (Name, Reason : String) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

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
         (Ok => False,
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

   function Refraction_Angle (Incident, Transmitted, Angle : Real) return Result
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
         Phi := [-(Fn.Arctan (W, Cs) * 2.0), -(Fn.Arctan (W, N * N * Cs) * 2.0)];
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

end Ricemath_Thinfilm.Angles;
