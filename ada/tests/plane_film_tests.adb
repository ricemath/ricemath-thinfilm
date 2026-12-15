with Ada.Exceptions;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Thinfilm.Film;
with Ricemath_Thinfilm.Plane_Interface;

package body Plane_Film_Tests is

   use AUnit.Assertions;
   use Ricemath_Thinfilm;

   --  Each check is generic over the float type; the replay and the properties run twice.
   generic
      type Real is digits <>;
      Suffix : String;
      Eps : Long_Float;
      Tight : Long_Float;
   package Checks is
      procedure Replay_Rows;
      procedure Properties;
   end Checks;

   package body Checks is

      package I is new Ricemath_Thinfilm.Plane_Interface (Real);
      package F is new Ricemath_Thinfilm.Film (I);
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use I;
      use type Ty.Complex;

      type Vector is array (Positive range <>) of Real;

      type Outcome (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Y : Long_Float := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Cx (Re, Im : Real) return Complex
      is (Re => Re, Im => Im);

      function Part (Z : Complex_Result; Re : Boolean) return Outcome
      is (if not Z.Ok
          then (Ok => False, Failure => Z.Failure)
          else (Ok => True, Y => Long_Float (if Re then Z.Value.Re else Z.Value.Im)));

      function Of_Result (R : Result) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value))
          else (Ok => False, Failure => R.Failure));

      function Parse (S : String) return Vector is
         N          : Natural := 1;
         First      : Positive := S'First;
         K          : Natural := 0;
         Value      : Long_Float;
         Absent, Ok : Boolean;
      begin
         for Ch of S loop
            N := N + (if Ch = ';' then 1 else 0);
         end loop;
         return V : Vector (1 .. N) do
            for J in S'First .. S'Last + 1 loop
               if J > S'Last or else S (J) = ';' then
                  Fixture_Reader.Parse_Number
                    (S (First .. J - 1), Value, Absent, Ok);
                  Assert (Ok and then not Absent, "number " & S);
                  K := K + 1;
                  V (K) := Real (Value);
                  First := J + 1;
               end if;
            end loop;
         end return;
      end Parse;

      --  The function of a fixture row; Known is false for a name that is not replayed here.
      procedure Call
        (Name    : String;
         Variant : String;
         V       : Vector;
         Known   : out Boolean;
         Got     : out Outcome)
      is
         Pol : constant Polarization :=
           (if Variant (Variant'First) = 'p' then Ty.P else Ty.S);
         Re  : constant Boolean := Variant (Variant'Last) = 'e';
         N0  : constant Complex := Cx (V (1), V (2));
      begin
         Known := True;
         Got := (Ok => True, Y => 0.0);
         if Name = "normal_index" then
            Got :=
              Part (Normal_Index (N0, V (3)), Variant (Variant'First) = 'r');
         elsif Name = "fresnel_reflection" then
            Got :=
              Part
                (Fresnel_Reflection (Pol, N0, Cx (V (3), V (4)), V (5)), Re);
         elsif Name = "fresnel_transmission" then
            Got :=
              Part
                (Fresnel_Transmission (Pol, N0, Cx (V (3), V (4)), V (5)),
                 Re);
         elsif Name = "interface_reflectance" then
            Got :=
              Of_Result
                (Interface_Reflectance (Pol, N0, Cx (V (3), V (4)), V (5)));
         elsif Name = "interface_transmittance" then
            Got :=
              Of_Result
                (Interface_Transmittance (Pol, N0, Cx (V (3), V (4)), V (5)));
         elsif Name in "film_reflection" | "film_transmission"
           | "film_reflectance" | "film_transmittance"
         then
            declare
               Lay : constant Ty.Layer :=
                 (Index => Cx (V (2), V (3)), Thickness => V (4));
               Sub : constant Complex := Cx (V (5), V (6));
            begin
               if Name = "film_reflection" then
                  Got :=
                    Part
                      (F.Film_Reflection (Pol, V (1), Lay, Sub, V (7), V (8)),
                       Re);
               elsif Name = "film_transmission" then
                  Got :=
                    Part
                      (F.Film_Transmission
                         (Pol, V (1), Lay, Sub, V (7), V (8)),
                       Re);
               elsif Name = "film_reflectance" then
                  Got :=
                    Of_Result
                      (F.Film_Reflectance
                         (Pol, V (1), Lay, Sub, V (7), V (8)));
               else
                  Got :=
                    Of_Result
                      (F.Film_Transmittance
                         (Pol, V (1), Lay, Sub, V (7), V (8)));
               end if;
            end;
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
            declare
               Text : constant String := Cell (R, "args");
               Id   : constant String :=
                 Cell (R, "function") & " " & Cell (R, "variant") & " " & Text;
            begin
               begin
                  --  Other modules can have non-scalar fixture arguments.
                  Known := Cell (R, "function") in
                    "normal_index" | "fresnel_reflection" | "fresnel_transmission"
                    | "interface_reflectance" | "interface_transmittance"
                    | "film_reflection" | "film_transmission"
                    | "film_reflectance" | "film_transmittance";
                  if Known then
                     Call
                       (Cell (R, "function"), Cell (R, "variant"), Parse (Text),
                        Known, Got);
                  end if;
               exception
                  when E : others =>
                     Known := False;
                     Assert (False, Id & ": " & Ada.Exceptions.Exception_Message (E));
               end;
               if Known then
                  Rows := Rows + 1;
                  if Cell (R, "error") /= "-" then
                     Errors := Errors + 1;
                     Assert
                       (not Got.Ok
                        and then Matches (Got.Failure, Cell (R, "error")),
                        Path & ": error row " & Id);
                  else
                     Assert (Got.Ok, Path & ": value row " & Id);
                     Assert
                       (Replay.Route_O_Ok
                          (Got.Y, Num (R, "o"), Eps, Num (R, "scale"),
                           Num (R, "k")),
                        Path & ": route O " & Id);
                     if Cell (R, "x") /= "-" then
                        Assert
                          (Replay.Route_X_Ok
                             (Got.Y, Num (R, "x"), Num (R, "o"),
                              Num (R, "k") * (Eps * Num (R, "scale"))),
                           Path & ": route X " & Id);
                     end if;
                  end if;
               end if;
            end;
         end loop;
      end Replay_File;

      procedure Replay_Rows is
         Rows, Errors : Natural;
      begin
         Replay_File ("tests/fixtures/values" & Suffix & ".tsv", Rows, Errors);
         Assert
           (Rows = (if Suffix = "" then 2290 else 2266) and then Errors = 194,
            "all interface and film rows replayed");
      end Replay_Rows;

      function Near (Got, Want : Real; Tol : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Long_Float (Want)) <= Tol);

      Air   : constant Complex := Cx (1.0, 0.0);
      Glass : constant Complex := Cx (1.5, 0.0);
      Gold  : constant Complex := Cx (0.97, 1.87);

      --  Ports of the unit tests of src/interface.rs, tests/interface.rs and tests/film.rs.
      procedure Properties is
         Q : Complex := Q_Of (Cx (1.0, 0.0), 1.5);
      begin
         --  branch_rule: above the critical angle the root is +i sqrt (xi^2 - n^2).
         Assert (Q.Re = 0.0 and then Near (Q.Im, 1.118033988749895, Tight * 10.0), "branch");
         Q := Q_Of (Cx (0.05, 3.1), 0.7);
         Assert (Q.Im > 0.0 and then Q.Re > 0.0, "absorbing branch");
         --  A negative Im is flipped; xi = n gives +0 + 0i.
         Assert
           (Q_Of (Cx (1.0, -0.5), 0.3).Im > 0.0
            and then Q_Of (Cx (1.0, -0.5), 0.3).Im = Q_Of (Cx (1.0, 0.5), 0.3).Im,
            "sign flip");
         Assert (Replay.Same_Bits (Long_Float (Q_Of (Cx (1.0, 0.0), 1.0).Re), 0.0)
                 and then Replay.Same_Bits (Long_Float (Q_Of (Cx (1.0, 0.0), 1.0).Im), 0.0),
                 "zero bits");
         --  Doc examples: air to glass at normal incidence.
         Assert (Near (Fresnel_Reflection (Ty.S, Air, Glass, 0.0).Value.Re, -0.2, Tight), "r_s");
         Assert (Near (Fresnel_Transmission (Ty.P, Air, Glass, 0.0).Value.Re, 0.8, Tight), "t_p");
         Assert (Near (Interface_Reflectance (Ty.S, Air, Glass, 0.0).Value, 0.04, Tight), "R");
         Assert (Near (Interface_Transmittance (Ty.S, Air, Glass, 0.0).Value, 0.96, Tight), "T");
         --  Energy is conserved; p convention at normal incidence.
         for Pol in Ty.Polarization loop
            for Xi of Vector'[0.0, 0.2, 0.5, 0.8, 0.99] loop
               Assert
                 (Near
                    (Interface_Reflectance (Pol, Air, Glass, Xi).Value
                     + Interface_Transmittance (Pol, Air, Glass, Xi).Value,
                     1.0, Tight),
                  "R + T = 1");
               Assert
                 (Near
                    (Interface_Transmittance (Pol, Glass, Air, Xi).Value,
                     Interface_Transmittance (Pol, Air, Glass, Xi).Value,
                     Tight),
                  "reciprocity");
            end loop;
         end loop;
         Assert
           (Fresnel_Reflection (Ty.P, Air, Glass, 0.0).Value.Re
            = -Fresnel_Reflection (Ty.S, Air, Glass, 0.0).Value.Re,
            "r_p = -r_s");
         --  Total reflection: R = 1, T = 0.
         Assert (Near (Interface_Reflectance (Ty.S, Glass, Air, 1.2).Value, 1.0, Tight), "TIR R");
         Assert (Interface_Transmittance (Ty.P, Glass, Air, 1.2).Value = 0.0, "TIR T");
         --  Gold: Im q > 0, R between 0.4 and 0.5; an evanescent incident wave has no T.
         Assert (Normal_Index (Gold, 0.5).Value.Im > 0.0, "gold q");
         Assert (Interface_Reflectance (Ty.S, Air, Gold, 0.0).Value in 0.4 .. 0.5, "gold R");
         Assert
           (Interface_Transmittance (Ty.S, Air, Gold, 1.5).Failure.Kind = No_Value,
            "evanescent incident wave");
         --  Error order and kinds.
         Assert (Image (Fresnel_Reflection (Ty.S, Cx (0.0, 0.0), Cx (0.0, 0.0), -1.0)
                        .Failure.Name) = "incident", "error order");
         Assert (Image (Normal_Index (Glass, -1.0).Failure.Name) = "tangential_index", "xi");
         --  A rough interface with no roughness is the Fresnel coefficient.
         Assert
           (Rough_Reflection (Ty.S, Air, Glass, 0.0, 550.0, 0.0).Value
            = Fresnel_Reflection (Ty.S, Air, Glass, 0.0).Value,
            "sigma = 0");
         Assert
           (Rough_Interface_Reflectance (Ty.S, Air, Glass, 0.0, 550.0, 2.0).Value
            < 0.04,
            "roughness lowers R");
         Assert
           (Image (Rough_Transmission (Ty.S, Air, Glass, 0.0, 0.0, 2.0).Failure.Name)
            = "wavelength",
            "wavelength");
         Assert
           (Image (Debye_Waller_Reflection (Ty.S, Air, Glass, 0.0, 550.0, -1.0)
                   .Failure.Name) = "roughness",
            "roughness");
         --  Film: zero thickness is the bare substrate; a lossless film conserves energy.
         for Pol in Ty.Polarization loop
            for Angle of Vector'[0.0, 0.3, 0.8, 1.3] loop
               declare
                  Zero : constant Ty.Layer := (Index => Cx (2.0, 0.2), Thickness => 0.0);
                  R    : constant Real :=
                    F.Film_Reflectance (Pol, 1.0, Zero, Gold, 550.0, Angle).Value;
                  Bare : constant Real :=
                    Interface_Reflectance (Pol, Air, Gold, Fn.Sin (Angle)).Value;
                  Lay  : constant Ty.Layer := (Index => Cx (2.0, 0.0), Thickness => 123.0);
               begin
                  Assert (Near (R / Bare, 1.0, Tight), "zero thickness");
                  Assert
                    (Near
                       (F.Film_Reflectance (Pol, 1.0, Lay, Glass, 550.0, Angle).Value
                        + F.Film_Transmittance (Pol, 1.0, Lay, Glass, 550.0, Angle).Value,
                        1.0, Tight),
                     "film energy");
               end;
            end loop;
         end loop;
         Assert
           (F.Film_Reflection (Ty.S, 1.0, (Index => Cx (1.0, 0.0), Thickness => 0.0),
                               Glass, 550.0, 0.0).Value.Re in -0.2 - 1.0E-6 .. -0.2 + 1.0E-6,
            "film doc example");
         Assert
           (F.Film_Phase_Thickness (1.0, (Index => Cx (2.0, 0.0), Thickness => 137.5), 550.0, 0.0)
              .Value.Re in 3.1415 .. 3.1417,
            "phase thickness");
         Assert
           (Near (F.Film_Extremum_Wavelength (1.0, 2.0, 275.0, 0.0, 4.0).Value,
                     550.0, Tight * 100.0),
            "extremum");
         Assert
           (Near (F.Film_Thickness_From_Fringes (1.0, 2.0, 0.0, 400.0, 600.0).Value,
                     300.0, Tight * 100.0),
            "fringes");
         --  Invalid thickness and angle name the argument.
         Assert
           (Image (F.Film_Reflectance (Ty.S, 1.0, (Index => Glass, Thickness => -1.0),
                                       Glass, 550.0, 0.0).Failure.Name) = "film",
            "thickness");
         Assert
           (Image (F.Film_Reflectance (Ty.S, 1.0, (Index => Glass, Thickness => 1.0),
                                       Glass, 550.0, 1.6).Failure.Name) = "angle",
            "angle");
         Assert
           (F.Film_Extremum_Wavelength (1.0, 2.0, 275.0, 0.0, 1.5).Failure.Kind = Invalid_Input,
            "order");
         Assert
           (F.Film_Thickness_From_Fringes (1.0, 2.0, 0.0, 400.0, 400.0).Failure.Kind
            = Invalid_Input,
            "equal");
         Assert
           (F.Film_Extremum_Wavelength (2.0, 1.0, 275.0, 1.0, 1.0).Failure.Kind = No_Value,
            "no q");
      end Properties;

   end Checks;

   package F64 is new Checks (Long_Float, "", 2.0**(-52), 1.0E-14);
   package F32 is new Checks (Float, "_f32", 2.0**(-23), 1.0E-5);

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
      F64.Properties;
      F32.Properties;
   end Test_Properties;

   overriding
   function Name (T : Plane_Film_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Plane interface and film");
   end Name;

   overriding
   procedure Register_Tests (T : in out Plane_Film_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay_F64'Access, "Replay of interface and film rows, f64");
      Register_Routine
        (T, Test_Replay_F32'Access, "Replay of interface and film rows, f32");
      Register_Routine (T, Test_Properties'Access, "Ports of the Rust tests");
   end Register_Tests;

end Plane_Film_Tests;
