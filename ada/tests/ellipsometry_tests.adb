with Ada.Numerics, Ada.Numerics.Generic_Elementary_Functions, Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Replay;
with Ricemath_Thinfilm.Ellipsometry, Ricemath_Thinfilm.Plane_Interface;
package body Ellipsometry_Tests is
   use AUnit.Assertions; use Ricemath_Thinfilm;
   generic
      type Real is digits <>;
      Suffix : String; Eps : Long_Float;
   package Checks is
      procedure Fixtures; procedure Properties;
      function Sample (K : Positive) return Long_Float;
   end Checks;
   package body Checks is
      package I is new Ricemath_Thinfilm.Plane_Interface (Real);
      package E is new Ricemath_Thinfilm.Ellipsometry (I);
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use I;
      type Vector is array (Positive range <>) of Long_Float;
      type Outcome (Ok : Boolean := True) is record
         case Ok is
            when True => Values : Vector (1 .. 3) := [others => 0.0]; Count : Positive := 1;
            when False => Failure : Error;
         end case;
      end record;
      function Parse (S : String) return Vector is
         First : Positive := S'First; K : Natural := 0; Absent, Ok : Boolean;
      begin
         return A : Vector (1 .. 1 + Ada.Strings.Fixed.Count (S, ";")) do
            for J in S'First .. S'Last + 1 loop
               if J > S'Last or else S (J) = ';' then
                  K := K + 1;
                  Fixture_Reader.Parse_Number (S (First .. J - 1), A (K), Absent, Ok);
                  Assert (Ok and then not Absent, "number " & S); First := J + 1;
               end if;
            end loop;
         end return;
      end Parse;
      function Call (Name, Tag : String; Args : Vector) return Outcome is
         type Reals is array (Positive range <>) of Real;
         V : Reals (Args'Range); Z : Complex_Result; A : E.Pair_Result; N : E.Triple_Result;
      begin
         for J in V'Range loop V (J) := Real (Args (J)); end loop;
         if Name = "ellipsometric_angles" then
            A := E.Ellipsometric_Angles ((V (1), V (2)), (V (3), V (4)));
         elsif Name = "stack_ellipsometric_angles" then
            declare
               L : E.St.Layer_Array (7 .. 6 + (V'Length - 5) / 3);
               Last : constant Positive := V'Last;
            begin
               for J in L'Range loop
                  declare K : constant Positive := 2 + 3 * (J - L'First); begin
                     L (J) := ((V (K), V (K + 1)), V (K + 2)); end;
               end loop;
               A := E.Stack_Ellipsometric_Angles
                 (V (1), L, (V (Last - 3), V (Last - 2)), V (Last - 1), V (Last));
            end;
         elsif Name = "ellipsometric_nsc" then
            N := E.Ellipsometric_Nsc (V (1), V (2));
            if not N.Ok then return (Ok => False, Failure => N.Failure); end if;
            return (True, [Long_Float (N.Value (1)), Long_Float (N.Value (2)),
                           Long_Float (N.Value (3))], 3);
         else
            if Name = "pseudo_dielectric" then
               Z := E.Pseudo_Dielectric ((V (1), V (2)), (V (3), V (4)), V (5), V (6));
            elsif Name = "rho_from_angles" then Z := E.Rho_From_Angles (V (1), V (2));
            else Z := E.Pseudo_Dielectric_From_Angles (V (1), V (2), V (3), V (4)); end if;
            if not Z.Ok then return (Ok => False, Failure => Z.Failure); end if;
            return (True, (if Tag = "im" then [Long_Float (Z.Value.Im), 0.0, 0.0]
                    else [Long_Float (Z.Value.Re), Long_Float (Z.Value.Im), 0.0]),
                    (if Tag in "re" | "im" then 1 else 2));
         end if;
         if not A.Ok then return (Ok => False, Failure => A.Failure); end if;
         return (True, (if Tag = "delta" then [Long_Float (A.Value (2)), 0.0, 0.0]
                 else [Long_Float (A.Value (1)), Long_Float (A.Value (2)), 0.0]),
                 (if Tag in "psi" | "delta" then 1 else 2));
      end Call;
      --  Given both fixture sets, when replayed, then O/X and named errors match.
      procedure Replay_File (Path : String; Expected, Errors : Natural) is
         T : Fixture_Reader.Table; S : Status; Rows, Errs : Natural := 0;
         use Fixture_Reader;
         function C (R : Row; Name : String) return String is (R.Element (Col (T, Name)));
         function Num (R : Row; Name : String) return Long_Float is (Parse (C (R, Name)) (1));
      begin
         Read (Path, T, S); Assert (S.Ok, Path);
         for R of T.Rows loop
            declare Name : constant String := C (R, "function"); begin
               if Name in "ellipsometric_angles" | "pseudo_dielectric" |
                 "stack_ellipsometric_angles" | "rho_from_angles" |
                 "ellipsometric_nsc" | "pseudo_dielectric_from_angles" then
                  Rows := Rows + 1;
                  declare
                     Tag : constant String := (if Ada.Strings.Fixed.Index (Path, "fixtures") > 0
                                              then C (R, "variant") else "-");
                     Got : constant Outcome := Call (Name, Tag, Parse (C (R, "args")));
                     Want : constant String := C (R, "error");
                     Id : constant String := Name & " " & C (R, "args");
                  begin
                     if Want /= "-" then
                        Errs := Errs + 1;
                        Assert (not Got.Ok and then (if Want = "NoValue"
                          then Got.Failure.Kind = No_Value else Got.Failure.Kind = Invalid_Input
                          and then Image (Got.Failure.Name) = Want (Want'First + 13 .. Want'Last)),
                          "error " & Id);
                     else
                        Assert (Got.Ok, "value " & Id);
                        declare
                           O : constant Vector := Parse (C (R, "o"));
                           X : constant Vector :=
                             (if C (R, "x") = "-" then O else Parse (C (R, "x")));
                           Bound : constant Long_Float := Num (R, "k") * (Eps * Num (R, "scale"));
                        begin
                           Assert (Got.Count = O'Length, "component count " & Id);
                           for J in O'Range loop
                              Assert (Replay.Within (abs (Got.Values (J) - O (J)), Bound),
                                      "O " & Id);
                              Assert (Replay.Route_X_Ok (Got.Values (J), X (J), O (J), Bound),
                                      "X " & Id);
                           end loop;
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Assert (Rows = Expected and then Errs = Errors, "replay counts " & Path);
      end Replay_File;
      procedure Fixtures is
      begin
         Replay_File ("tests/fixtures/values" & Suffix & ".tsv", 85,
                      (if Suffix = "" then 13 else 15));
         Replay_File ("tests/data/ellips2" & Suffix & ".tsv", 25, 7);
      end Fixtures;
      --  Given coefficients and measured angles, when converted, then Rust route P holds.
      procedure Properties is
         Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
         Tol : constant Real := Real (256.0 * Eps);
         type Samples is array (Positive range <>) of Complex;
         Rp : constant Complex := (0.25, -0.5); Rs : constant Complex := (-0.75, 0.25);
         Base : constant E.Pair := E.Ellipsometric_Angles (Rp, Rs).Value;
         A : E.Pair; Z, P, S : Complex; N : E.Triple; None : E.St.Layer_Array (1 .. 0);
         procedure Close (X, Y : Real; Bound : Real := Tol) is
         begin Assert (abs (X - Y) <= Bound, "route P"); end Close;
      begin
         for C of Samples'[(0.5, -0.25), (-0.5, 0.25), (0.0, 0.75), (-1.0, 0.0), (2.0, -1.0)] loop
            A := E.Ellipsometric_Angles (C, C).Value;
            Close (A (1), Pi * 0.25, Real (5.0 * Eps)); Close (A (2), 0.0, Real (5.0 * Eps));
         end loop;
         for F of Samples'[(2.0, 0.0), (0.5, -0.5), (-1.25, 0.75), (0.0, 3.0)] loop
            A := E.Ellipsometric_Angles (Rp * F, Rs * F).Value;
            Close (A (1), Base (1)); Close (A (2), Base (2)); end loop;
         for Psi of E.Triple'[0.1, 0.7, 1.5] loop
            for Phase of E.Triple'[-Pi, 0.0, Pi] loop
               N := E.Ellipsometric_Nsc (Psi, Phase).Value;
               Close (N (1) * N (1) + N (2) * N (2) + N (3) * N (3), 1.0);
               A := E.Ellipsometric_Angles (E.Rho_From_Angles (Psi, Phase).Value, (1.0, 0.0)).Value;
               Close (A (1), Psi); Close (Fn.Sin (A (2) - Phase), 0.0);
               Assert (Fn.Cos (A (2) - Phase) > 0.0, "phase branch"); end loop; end loop;
         for Sub of Samples'[(4.15, 0.044), (1.5, 0.0), (0.97, 1.87)] loop
            for Angle of E.Triple'[Pi / 6.0, Pi / 4.0, Pi / 3.0] loop
               P := Fresnel_Reflection (Ty.P, (1.0, 0.0), Sub, Fn.Sin (Angle)).Value;
               S := Fresnel_Reflection (Ty.S, (1.0, 0.0), Sub, Fn.Sin (Angle)).Value;
               Z := E.Pseudo_Dielectric (P, S, 1.0, Angle).Value; P := Sub * Sub;
               Close (Z.Re, P.Re, Tol * abs P.Re); Close (Z.Im, P.Im, Tol * (1.0 + abs P.Im));
               A := E.Stack_Ellipsometric_Angles (1.0, None, Sub, 633.0, Angle).Value;
               Z := E.Pseudo_Dielectric_From_Angles (A (1), A (2), 1.0, Angle).Value;
               Close (Z.Re, P.Re, Tol * abs P.Re); Close (Z.Im, P.Im, Tol * (1.0 + abs P.Im));
            end loop; end loop;
         Assert (E.Ellipsometric_Angles ((0.0, 0.0), Rs).Failure.Kind = No_Value, "zero rp");
         Assert (Image (E.Pseudo_Dielectric (Rp, Rs, 1.0, 0.0).Failure.Name) = "angle",
                 "zero angle");
      end Properties;
      function Sample (K : Positive) return Long_Float is
         A : constant E.Pair_Result := E.Ellipsometric_Angles ((0.25, 0.5), (-0.75, 0.25));
         Z : constant Complex_Result := E.Pseudo_Dielectric ((0.25, 0.5), (-0.75, 0.25), 1.5, 0.5);
      begin return Long_Float (if K <= 2 then A.Value (K)
                              elsif K = 3 then Z.Value.Re else Z.Value.Im); end Sample;
   end Checks;
   package F64 is new Checks (Long_Float, "", 2.0 ** (-52));
   package F32 is new Checks (Float, "_f32", 2.0 ** (-23));
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin F64.Fixtures; F32.Fixtures; F64.Properties; F32.Properties;
      for K in 1 .. 4 loop
         Assert (abs (F32.Sample (K) / F64.Sample (K) - 1.0) < 1.0E-5, "f32 agrees");
      end loop;
   end Run;
   overriding function Name (T : Ellipsometry_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin return AUnit.Format ("Ellipsometry"); end Name;
   overriding procedure Register_Tests (T : in out Ellipsometry_Case) is
   begin AUnit.Test_Cases.Registration.Register_Routine (T, Run'Access, "Fixtures and properties");
   end Register_Tests;
end Ellipsometry_Tests;
