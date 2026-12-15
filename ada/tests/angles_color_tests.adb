with Ada.Numerics;
with Ada.Exceptions;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Thinfilm.Angles;
with Ricemath_Thinfilm.Color;

package body Angles_Color_Tests is

   use AUnit.Assertions;
   use Ricemath_Thinfilm;

   --  Each check is generic over the float type; the replay and the properties run twice.
   generic
      type Real is digits <>;
      Suffix : String;
      Eps : Long_Float;
      Loose : Long_Float;
   package Checks is
      procedure Replay_Rows;
      procedure Properties_Angles;
      procedure Properties_Color;
   end Checks;

   package body Checks is

      package A is new Ricemath_Thinfilm.Angles (Real);
      package C is new Ricemath_Thinfilm.Color (Real);

      use type C.Pair;
      use type C.Triple;

      type Outcome (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Y : Long_Float := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Of_Result (R : A.Result) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value))
          else (Ok => False, Failure => R.Failure));

      function Of_Result (R : C.Result) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value))
          else (Ok => False, Failure => R.Failure));

      function Of_Pair (R : C.Pair_Result; Ix : Positive) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value (Ix)))
          else (Ok => False, Failure => R.Failure));

      function Of_Triple (R : C.Triple_Result; Ix : Positive) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value (Ix)))
          else (Ok => False, Failure => R.Failure));

      function Parse (S : String) return C.Vector is
         N          : Natural := 1;
         First      : Positive := S'First;
         K          : Natural := 0;
         Value      : Long_Float;
         Absent, Ok : Boolean;
      begin
         if S = "-" then
            return C.Vector'(1 .. 0 => 0.0);
         end if;
         for Ch of S loop
            N := N + (if Ch = ';' then 1 else 0);
         end loop;
         return V : C.Vector (1 .. N) do
            for I in S'First .. S'Last + 1 loop
               if I > S'Last or else S (I) = ';' then
                  Fixture_Reader.Parse_Number
                    (S (First .. I - 1), Value, Absent, Ok);
                  Assert (Ok and then not Absent, "number " & S);
                  K := K + 1;
                  V (K) := Real (Value);
                  First := I + 1;
               end if;
            end loop;
         end return;
      end Parse;

      --  The function of a fixture row; Known is false for a name that is not replayed here.
      procedure Call
        (Name    : String;
         Variant : Character;
         V       : C.Vector;
         Known   : out Boolean;
         Got     : out Outcome)
      is
         Ix : constant Positive :=
           (case Variant is
              when 'x' | 'l'       => 1,
              when 'y' | 'a' | 'c' => 2,
              when others          => 3);
         N  : constant Natural := V'Length / 4;
         function Tr (F : Positive) return C.Triple
         is ([V (F), V (F + 1), V (F + 2)]);
      begin
         Known := True;
         Got := (Ok => True, Y => 0.0);
         if Name = "brewster_angle" then
            Got := Of_Result (A.Brewster_Angle (V (1), V (2)));
         elsif Name = "critical_angle" then
            Got := Of_Result (A.Critical_Angle (V (1), V (2)));
         elsif Name = "refraction_angle" then
            Got := Of_Result (A.Refraction_Angle (V (1), V (2), V (3)));
         elsif Name = "tristimulus" then
            Got :=
              Of_Triple
                (C.Tristimulus
                   (V (1 .. N),
                    V (N + 1 .. 2 * N),
                    V (2 * N + 1 .. 3 * N),
                    V (3 * N + 1 .. 4 * N)),
                 Ix);
         elsif Name = "chromaticity" then
            Got := Of_Pair (C.Chromaticity (Tr (1)), Ix);
         elsif Name = "cielab" then
            Got := Of_Triple (C.Cielab (Tr (1), Tr (4)), Ix);
         elsif Name = "xyz_from_cielab" then
            Got := Of_Triple (C.Xyz_From_Cielab (Tr (1), Tr (4)), Ix);
         elsif Name = "cielch" then
            Got := Of_Triple (C.Cielch (Tr (1)), Ix);
         elsif Name = "delta_e76" then
            Got := Of_Result (C.Delta_E76 (Tr (1), Tr (4)));
         elsif Name = "delta_e2000" then
            Got := Of_Result (C.Delta_E2000 (Tr (1), Tr (4)));
         else
            Known := False;
         end if;
      end Call;

      function Matches (E : Error; Want : String) return Boolean
      is (if Want = "NoValue"
          then E.Kind = No_Value
          else
            E.Kind = Invalid_Input
            and then Image (E.Name) = Want (Want'First + 13 .. Want'Last));

      procedure Replay_File (Path : String; Rows, Errors : out Natural) is
         T       : Fixture_Reader.Table;
         Outcome : Status;
         Known   : Boolean;
         Got     : Checks.Outcome;
         use Fixture_Reader;
         function Cell (R : Row; Name : String) return String
         is (R.Element (Col (T, Name)));
         function Variant (R : Row) return Character is
            Text : constant String := Cell (R, "variant");
         begin
            return Text (Text'First);
         end Variant;
         function Num (R : Row; Name : String) return Long_Float is
            V          : Long_Float;
            Absent, Ok : Boolean;
         begin
            Parse_Number (Cell (R, Name), V, Absent, Ok);
            return V;
         end Num;
      begin
         Rows := 0;
         Errors := 0;
         Read (Path, T, Outcome);
         Assert (Outcome.Ok, "read " & Path);
         for R of T.Rows loop
            begin
               Call
                 (Cell (R, "function"), Variant (R),
                  Parse (Cell (R, "args")), Known, Got);
            exception
               when E : others =>
                  Assert
                    (False, Path & ": " & Cell (R, "function") & " "
                     & Cell (R, "args") & ": "
                     & Ada.Exceptions.Exception_Message (E));
            end;
            if Known then
               Rows := Rows + 1;
               if Cell (R, "error") /= "-" then
                  Errors := Errors + 1;
                  Assert
                    (not Got.Ok
                     and then Matches (Got.Failure, Cell (R, "error")),
                     Path
                     & ": error row "
                     & Cell (R, "function")
                     & " "
                     & Cell (R, "args"));
               else
                  Assert
                    (Got.Ok,
                     Path
                     & ": value row "
                     & Cell (R, "function")
                     & " "
                     & Cell (R, "args"));
                  declare
                     O     : constant Long_Float := Num (R, "o");
                     Bound : constant Long_Float :=
                       Num (R, "k") * (Eps * Num (R, "scale"));
                  begin
                     Assert
                       (Replay.Route_O_Ok
                          (Got.Y, O, Eps, Num (R, "scale"), Num (R, "k")),
                        Path
                        & ": route O "
                        & Cell (R, "function")
                        & " "
                        & Cell (R, "args"));
                     if Cell (R, "x") /= "-" then
                        Assert
                          (Replay.Route_X_Ok (Got.Y, Num (R, "x"), O, Bound),
                           Path
                           & ": route X "
                           & Cell (R, "function")
                           & " "
                           & Cell (R, "args"));
                     end if;
                  end;
               end if;
            end if;
         end loop;
      end Replay_File;

      procedure Replay_Rows is
         Rows, Errors : Natural;
      begin
         Replay_File ("tests/fixtures/values" & Suffix & ".tsv", Rows, Errors);
         Assert
           (Rows > 150 and then Errors > 20, "angle and colour rows replayed");
         Replay_File ("tests/data/color2" & Suffix & ".tsv", Rows, Errors);
         Assert (Rows > 300 and then Errors > 15, "color2 rows replayed");
      end Replay_Rows;

      function Near (Got, Want : Real; K : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Long_Float (Want)) <= K * Eps);

      Half_Pi : constant Real := Real (Ada.Numerics.Pi) * 0.5;

      --  Ports of the route P tests of tests/angles.rs.
      procedure Properties_Angles is
         type Pairs is array (1 .. 5, 1 .. 2) of Real;
         P        : constant Pairs :=
           [[1.0, 1.5], [1.5, 1.0], [1.0, 1.0], [2.4, 1.38], [4.15, 1.0]];
         Critical : constant A.Result := A.Critical_Angle (1.5, 1.0);
      begin
         for I in P'Range (1) loop
            declare
               B1 : constant A.Result := A.Brewster_Angle (P (I, 1), P (I, 2));
               B2 : constant A.Result := A.Brewster_Angle (P (I, 2), P (I, 1));
            begin
               Assert (B1.Ok and then B2.Ok, "Brewster values");
               Assert
                 (Near (B1.Value + B2.Value, Half_Pi, 4.0),
                  "Brewster angles sum to pi/2");
            end;
         end loop;
         Assert (Critical.Ok, "critical value");
         declare
            R : constant A.Result :=
              A.Refraction_Angle (1.5, 1.0, Critical.Value);
         begin
            Assert
              (R.Ok and then abs (Long_Float (R.Value - Half_Pi)) < Loose,
               "right angle");
         end;
         Assert
           (not A.Critical_Angle (1.0, 1.5).Ok
            and then A.Critical_Angle (1.0, 1.5).Failure.Kind = No_Value,
            "denser medium");
         Assert
           (A.Refraction_Angle (1.5, 1.0, 1.2).Failure.Kind = No_Value,
            "total reflection");
         Assert
           (Image (A.Refraction_Angle (1.0, 1.5, 1.6).Failure.Name) = "angle",
            "bad angle");
         Assert
           (A.Refraction_Angle (1.5, 1.0, 0.0).Value = 0.0,
            "normal incidence");
         Assert
           (A.Brewster_Angle (1.0, 1.0).Ok
            and then Near
                       (A.Brewster_Angle (1.0, 1.0).Value, Half_Pi * 0.5, 4.0),
            "equal indices");
         Assert
           (A.Tir_Phase_Shifts (1.5, 1.0, 1.0).Value (1) < 0.0,
            "tir shift is negative");
         Assert (A.Tir_Phase_Difference (1.5, 1.0, 1.0).Ok, "tir difference");
         Assert
           (A.Penetration_Depth (1.5, 1.0, 1.0, 550.0).Value > 0.0,
            "penetration depth");
         Assert
           (A.Tir_Phase_Shifts (1.0, 1.5, 1.0).Failure.Kind = No_Value,
            "tir needs a rarer medium");
         Assert
           (Image (A.Penetration_Depth (1.5, 1.0, 1.0, 0.0).Failure.Name)
            = "wavelength",
            "bad wavelength");
      end Properties_Angles;

      --  Ports of the route P tests of tests/color.rs and tests/color2.rs.
      procedure Properties_Color is
         White : constant C.Triple := [95.047, 100.0, 108.883];
         Xyz   : constant C.Triple := [41.24, 21.26, 1.93];
         Lab   : constant C.Triple_Result := C.Cielab (Xyz, White);
         Back  : constant C.Triple_Result :=
           C.Xyz_From_Cielab (Lab.Value, White);
         Same  : constant C.Triple_Result := C.Cielab (White, White);
         Ts    : constant C.Triple_Result :=
           C.Tristimulus ([1.0], [2.0], [4.0], [1.0]);
         Xy    : constant C.Pair_Result := C.Chromaticity ([3.0, 1.0, 0.0]);
         Lch   : constant C.Triple_Result := C.Cielch ([50.0, 0.0, 3.0]);
         D76   : constant C.Result :=
           C.Delta_E76 ([50.0, 0.0, 0.0], [53.0, 4.0, 0.0]);
         D1    : constant C.Result :=
           C.Delta_E2000 ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485]);
         D2    : constant C.Result :=
           C.Delta_E2000 ([50.0, 0.0, -82.7485], [50.0, 2.6772, -79.7751]);
      begin
         Assert
           (Ts.Ok and then Ts.Value = [50.0, 100.0, 25.0],
            "tristimulus of one sample");
         Assert (Xy.Ok and then Xy.Value = [0.75, 0.25], "chromaticity");
         Assert
           (Same.Ok and then Same.Value = [100.0, 0.0, 0.0],
            "white maps to L 100");
         Assert (Lab.Ok and then Back.Ok, "round trip values");
         for I in 1 .. 3 loop
            Assert
              (abs (Long_Float (Back.Value (I)) - Long_Float (Xyz (I)))
               <= Loose * 100.0,
               "round trip");
         end loop;
         Assert
           (Lch.Ok
            and then abs (Long_Float (Lch.Value (2)) - 3.0) < Loose
            and then abs (Long_Float (Lch.Value (3) - Half_Pi)) < Loose,
            "LCh");
         Assert
           (D76.Ok and then abs (Long_Float (D76.Value) - 5.0) < Loose,
            "delta E 76");
         Assert
           (D1.Ok and then abs (Long_Float (D1.Value) - 2.0425) < 1.0E-4,
            "delta E 2000");
         Assert
           (D2.Ok and then Near (D1.Value, D2.Value, 16.0),
            "delta E 2000 is symmetric");
         Assert (C.Delta_E2000 (White, White).Value = 0.0, "equal colours");
         Assert
           (Image
              (C.Tristimulus ([1.0, 2.0], [1.0], [1.0, 1.0], [1.0, 1.0])
                 .Failure
                 .Name)
            = "x_weights",
            "first bad slice");
         Assert
           (Display (C.Cielab ([-1.0, 0.0, 0.0], White).Failure)
            = "invalid input xyz: must be at least 0",
            "text");
         Assert
           (C.Chromaticity ([0.0, 0.0, 0.0]).Failure.Kind = No_Value, "black");
      end Properties_Color;

   end Checks;

   package F64 is new Checks (Long_Float, "", 2.0**(-52), 1.0E-7);
   package F32 is new Checks (Float, "_f32", 2.0**(-23), 1.0E-3);

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F64.Replay_Rows;
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Replay_Rows;
   end Test_Replay_F32;

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F64.Properties_Angles;
      F32.Properties_Angles;
      F64.Properties_Color;
      F32.Properties_Color;
   end Test_Properties;

   overriding
   function Name (T : Angles_Color_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Angles and color");
   end Name;

   overriding
   procedure Register_Tests (T : in out Angles_Color_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay_F64'Access, "Replay of the angle and color rows, f64");
      Register_Routine
        (T, Test_Replay_F32'Access, "Replay of the angle and color rows, f32");
      Register_Routine (T, Test_Properties'Access, "Ports of the Rust tests");
   end Register_Tests;

end Angles_Color_Tests;
