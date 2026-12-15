with Ada.Exceptions;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Thinfilm.Incoherent;
with Ricemath_Thinfilm.Plane_Interface;
with Ricemath_Thinfilm.Quarterwave;

package body Incoherent_Quarter_Tests is

   use AUnit.Assertions;
   use Ricemath_Thinfilm;

   generic
      type Real is digits <>;
      Suffix : String;
      Eps : Long_Float;
      Tight : Long_Float;
      Want_Rows : Natural;
      Want_Errors : Natural;
   package Checks is
      procedure Replay_Rows;
      procedure Properties;
   end Checks;

   package body Checks is

      package I is new Ricemath_Thinfilm.Plane_Interface (Real);
      package Inc is new Ricemath_Thinfilm.Incoherent (I);
      package Qw is new Ricemath_Thinfilm.Quarterwave (I);
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use I;

      type Vector is array (Positive range <>) of Real;

      type Outcome (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Y : Long_Float := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Of_Result (R : Result) return Outcome
      is (if R.Ok
          then (Ok => True, Y => Long_Float (R.Value))
          else (Ok => False, Failure => R.Failure));

      function Cx (Re, Im : Real) return Complex
      is (Re => Re, Im => Im);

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

      Names : constant array (1 .. 8) of access constant String :=
        [new String'("internal_transmittance"),
         new String'("cascade_reflectance"),
         new String'("cascade_transmittance"),
         new String'("slab_reflectance"),
         new String'("slab_transmittance"),
         new String'("quarter_wave_thickness"),
         new String'("bragg_reflectance"),
         new String'("bragg_bandwidth")];

      function Is_Mine (Name : String) return Boolean is
      begin
         for N of Names loop
            if N.all = Name then
               return True;
            end if;
         end loop;
         return False;
      end Is_Mine;

      function Call (Name, Variant : String; V : Vector) return Outcome is
         Pol : constant Polarization :=
           (if Variant (Variant'First) = 's' then Ty.S else Ty.P);
      begin
         if Name = "internal_transmittance" then
            return
              Of_Result
                (Inc.Internal_Transmittance
                   ((Index => Cx (V (1), V (2)), Thickness => V (3)), V (4),
                    V (5)));
         elsif Name = "cascade_reflectance" then
            return
              Of_Result
                (Inc.Cascade_Reflectance (V (1), V (2), V (3), V (4), V (5), V (6)));
         elsif Name = "cascade_transmittance" then
            return
              Of_Result
                (Inc.Cascade_Transmittance (V (1), V (2), V (3), V (4), V (5)));
         elsif Name in "slab_reflectance" | "slab_transmittance" then
            declare
               Lay : constant Ty.Layer :=
                 (Index => Cx (V (2), V (3)), Thickness => V (4));
            begin
               return
                 Of_Result
                   (if Name = "slab_reflectance"
                    then Inc.Slab_Reflectance (Pol, V (1), Lay, V (5), V (6), V (7))
                    else Inc.Slab_Transmittance (Pol, V (1), Lay, V (5), V (6), V (7)));
            end;
         elsif Name = "quarter_wave_thickness" then
            return Of_Result (Qw.Quarter_Wave_Thickness (V (1), V (2), V (3)));
         elsif Name = "bragg_reflectance" then
            return
              Of_Result
                (Qw.Bragg_Reflectance
                   (V (1), V (2), Interfaces.Unsigned_32 (V (3)), V (4), V (5)));
         else
            return Of_Result (Qw.Bragg_Bandwidth (V (1), V (2)));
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
         Read_Status : Status;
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
         Read (Path, T, Read_Status);
         Assert (Read_Status.Ok, "read " & Path);
         for R of T.Rows loop
            if Is_Mine (Cell (R, "function")) then
               declare
                  Id  : constant String :=
                    Cell (R, "function") & " " & Cell (R, "variant") & " "
                    & Cell (R, "args");
                  Got : Outcome;
               begin
                  Got := Call (Cell (R, "function"), Cell (R, "variant"), Parse (Cell (R, "args")));
                  Rows := Rows + 1;
                  if Cell (R, "error") /= "-" then
                     Errors := Errors + 1;
                     Assert
                       (not Got.Ok and then Matches (Got.Failure, Cell (R, "error")),
                        Path & ": error row " & Id);
                  else
                     Assert (Got.Ok, Path & ": value row " & Id);
                     Assert
                       (Replay.Route_O_Ok
                          (Got.Y, Num (R, "o"), Eps, Num (R, "scale"), Num (R, "k")),
                        Path & ": route O " & Id);
                     if Cell (R, "x") /= "-" then
                        Assert
                          (Replay.Route_X_Ok
                             (Got.Y, Num (R, "x"), Num (R, "o"),
                              Num (R, "k") * (Eps * Num (R, "scale"))),
                           Path & ": route X " & Id);
                     end if;
                  end if;
               exception
                  when E : Constraint_Error | Program_Error =>
                     Assert (False, Id & ": " & Ada.Exceptions.Exception_Message (E));
               end;
            end if;
         end loop;
      end Replay_File;

      procedure Replay_Rows is
         Rows, Errors : Natural;
      begin
         Replay_File ("tests/fixtures/values" & Suffix & ".tsv", Rows, Errors);
         Assert (Rows = Want_Rows and then Errors = Want_Errors, "all rows replayed");
      end Replay_Rows;

      function Near (Got, Want : Real; Tol : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Long_Float (Want)) <= Tol);

      --  Ports of the unit tests of tests/incoherent.rs and tests/quarterwave.rs.
      procedure Properties is
         Slab : constant Ty.Layer := (Index => Cx (1.5, 0.0), Thickness => 1000.0);
         Lossy : constant Ty.Layer := (Index => Cx (1.5, 0.125), Thickness => 200.0);
         Thick : constant Ty.Layer := (Index => Cx (1.5, 1.0), Thickness => 1.0E6);
         Thin  : Real;
      begin
         --  A lossless layer transmits all the flux; absorption grows with thickness.
         Assert
           (Inc.Internal_Transmittance ((Cx (1.5, 0.0), 0.0), 0.0, 500.0).Value = 1.0, "a = 1");
         Assert (Inc.Internal_Transmittance (Slab, 0.5, 550.0).Value = 1.0, "lossless");
         Thin := Inc.Internal_Transmittance ((Cx (1.5, 0.25), 10.0), 0.0, 500.0).Value;
         Assert
           (Inc.Internal_Transmittance ((Cx (1.5, 0.25), 1000.0), 0.0, 500.0).Value < Thin
            and then Thin < 1.0, "absorption grows");
         --  A lossless slab conserves energy.
         for Pol in Ty.Polarization loop
            for Angle of Vector'[0.0, 0.5, 1.0, 1.25] loop
               Assert
                 (Near
                    (Inc.Slab_Reflectance (Pol, 1.0, Slab, 1.0, 550.0, Angle).Value
                     + Inc.Slab_Transmittance (Pol, 1.0, Slab, 1.0, 550.0, Angle).Value,
                     1.0, Tight),
                  "R + T = 1");
            end loop;
         end loop;
         --  The slab equals the cascade of its interfaces.
         for Pol in Ty.Polarization loop
            declare
               Xi : constant Real := 1.0 * Fn.Sin (0.5);
               N0 : constant Complex := Cx (1.0, 0.0);
               Ne : constant Complex := Cx (1.25, 0.0);
               Fr : constant Real := Interface_Reflectance (Pol, N0, Lossy.Index, Xi).Value;
               Ft : constant Real := Interface_Transmittance (Pol, N0, Lossy.Index, Xi).Value;
               Rr : constant Real := Interface_Reflectance (Pol, Lossy.Index, N0, Xi).Value;
               Rt : constant Real := Interface_Transmittance (Pol, Lossy.Index, N0, Xi).Value;
               Br : constant Real := Interface_Reflectance (Pol, Lossy.Index, Ne, Xi).Value;
               Bt : constant Real := Interface_Transmittance (Pol, Lossy.Index, Ne, Xi).Value;
               A  : constant Real := Inc.Internal_Transmittance (Lossy, Xi, 500.0).Value;
               Cr : constant Real := Inc.Cascade_Reflectance (Fr, Ft, Rr, Rt, Br, A).Value;
               Ct : constant Real := Inc.Cascade_Transmittance (Ft, Rr, Br, Bt, A).Value;
            begin
               Assert
                 (Near (Inc.Slab_Reflectance (Pol, 1.0, Lossy, 1.25, 500.0, 0.5).Value / Cr,
                        1.0, Tight), "slab R = cascade");
               Assert
                 (Near (Inc.Slab_Transmittance (Pol, 1.0, Lossy, 1.25, 500.0, 0.5).Value / Ct,
                        1.0, Tight), "slab T = cascade");
            end;
         end loop;
         --  A thick absorbing slab is its front interface.
         for Pol in Ty.Polarization loop
            Assert
              (Near (Inc.Slab_Reflectance (Pol, 1.0, Thick, 1.0, 550.0, 0.5).Value,
                     Interface_Reflectance (Pol, Cx (1.0, 0.0), Thick.Index, Fn.Sin (0.5)).Value,
                     Tight), "thick slab R");
            Assert
              (Inc.Slab_Transmittance (Pol, 1.0, Thick, 1.0, 550.0, 0.5).Value = 0.0,
               "thick slab T");
         end loop;
         --  Error names and order.
         Assert
           (Image (Inc.Cascade_Reflectance (1.5, 0.5, 0.25, 0.25, 0.25, 0.5).Failure.Name)
            = "front_reflectance", "cascade name");
         Assert
           (Inc.Cascade_Reflectance (0.5, 0.5, 1.0, 0.5, 1.0, 1.0).Failure.Kind = No_Value,
            "no convergence");
         Assert
           (Image (Inc.Slab_Reflectance (Ty.S, 1.0, Slab, 1.0, 550.0, 1.6).Failure.Name)
            = "angle", "slab angle");
         --  An empty incoherent stack is the bare interface; layers add absorption.
         declare
            None : constant Inc.Layer_Array (1 .. 0) := [others => Slab];
            One  : constant Inc.Layer_Array := [Slab];
         begin
            Assert
              (Near (Inc.Incoherent_Stack_Reflectance (Ty.S, 1.0, None, 1.5, 550.0, 0.0).Value,
                     0.04, Tight), "empty stack");
            Assert
              (Near (Inc.Incoherent_Stack_Reflectance (Ty.S, 1.0, One, 1.0, 550.0, 0.3).Value,
                     Inc.Slab_Reflectance (Ty.S, 1.0, Slab, 1.0, 550.0, 0.3).Value, Tight),
               "one layer is the slab");
            Assert
              (Near (Inc.Incoherent_Stack_Absorptance (Ty.S, 1.0, One, 1.0, 550.0, 0.3).Value,
                     0.0, Tight), "lossless absorptance");
            Assert
              (Near (Inc.Incoherent_Stack_Transmittance (Ty.S, 1.0, One, 1.0, 550.0, 0.3).Value
                     + Inc.Incoherent_Stack_Reflectance (Ty.S, 1.0, One, 1.0, 550.0, 0.3).Value,
                     1.0, Tight), "stack R + T");
         end;
         --  Quarter-wave thickness is wavelength / (4 n) at normal incidence.
         for N of Vector'[1.0, 1.38, 1.5, 2.4, 4.0] loop
            Assert
              (Near (Qw.Quarter_Wave_Thickness (N, 550.0, 0.0).Value, 550.0 / (4.0 * N),
                     Tight * 1.0E3), "quarter wave");
         end loop;
         --  Reflectance rises with pairs; zero pairs is the bare interface.
         declare
            Prev : Real := 0.0;
            R    : Real;
            Ratio : constant Real := (1.0 - 1.52) / (1.0 + 1.52);
         begin
            for Pairs in 0 .. 40 loop
               R :=
                 Qw.Bragg_Reflectance
                   (2.4, 1.46, Interfaces.Unsigned_32 (Pairs), 1.0, 1.52).Value;
               Assert (R <= 1.0 and then (Pairs = 0 or else R >= Prev), "rises");
               Prev := R;
            end loop;
            Assert
              (Near (Qw.Bragg_Reflectance (2.4, 1.46, 0, 1.0, 1.52).Value, Ratio * Ratio, Tight),
               "zero pairs");
            R := Qw.Bragg_Reflectance (2.4, 1.46, 2000, 1.0, 1.52).Value;
            Assert (R - R = 0.0 and then R <= 1.0, "2000 pairs");
         end;
         --  Bandwidth is symmetric and zero for equal indices.
         Assert
           (Qw.Bragg_Bandwidth (2.4, 1.46).Value = Qw.Bragg_Bandwidth (1.46, 2.4).Value,
            "symmetric");
         Assert (Qw.Bragg_Bandwidth (2.0, 2.0).Value = 0.0, "equal indices");
         --  Errors.
         Assert (Qw.Quarter_Wave_Thickness (1.0, 550.0, 1.2).Failure.Kind = No_Value, "evanescent");
         Assert
           (Image (Qw.Bragg_Reflectance (-1.0, 1.46, 5, 1.0, 1.52).Failure.Name) = "high",
            "negative high");
         --  Ideal AR index and quarter-wave AR reflectance.
         Assert (Near (Qw.Ideal_Ar_Index (1.0, 2.25).Value, 1.5, Tight), "ideal index");
         Assert (Near (Qw.Quarter_Wave_Ar_Reflectance (1.0, 1.5, 2.25).Value, 0.0, Tight), "AR");
         declare
            V : constant Qw.Pair_Result := Qw.V_Coat_Thicknesses (1.0, 1.0, 1.0, 1.0, 550.0);
         begin
            Assert (V.Ok and then Near (V.Outer, 137.5, Tight * 1.0E3) and then V.Outer = V.Inner,
                    "v coat equal indices");
         end;
      end Properties;

   end Checks;

   package F64 is new Checks (Long_Float, "", 2.0**(-52), 1.0E-14, 441, 139);
   package F32 is new Checks (Float, "_f32", 2.0**(-23), 1.0E-5, 417, 140);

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
   function Name (T : Incoherent_Quarter_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Incoherent and quarter-wave");
   end Name;

   overriding
   procedure Register_Tests (T : in out Incoherent_Quarter_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay_F64'Access, "Replay of incoherent rows, f64");
      Register_Routine
        (T, Test_Replay_F32'Access, "Replay of incoherent rows, f32");
      Register_Routine (T, Test_Properties'Access, "Ports of the Rust tests");
   end Register_Tests;

end Incoherent_Quarter_Tests;
