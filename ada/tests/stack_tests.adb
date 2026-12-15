with Ada.Exceptions;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Ada.Strings.Fixed;
with Replay;
with Ricemath_Thinfilm.Stack;
with Ricemath_Thinfilm.Plane_Interface;


package body Stack_Tests is

   use AUnit.Assertions;
   use Ricemath_Thinfilm;

   generic
      type Real is digits <>;
      Suffix : String;
      Eps : Long_Float;
      Tight : Long_Float;
      Want_Rows : Natural;
   package Checks is
      procedure Replay_Rows;
      procedure Properties;
      procedure Profiles;
      function Sample (Name, Variant : String) return Long_Float;
   end Checks;

   package body Checks is

      package I is new Ricemath_Thinfilm.Plane_Interface (Real);
      package St is new Ricemath_Thinfilm.Stack (I);
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use I;

      type Vector is array (Positive range <>) of Real;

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

      function Is_Mine (Name : String) return Boolean
      is (Name'Length > 6 and then Name (Name'First .. Name'First + 5) = "stack_");

      function Call (Name, Variant : String; V : Vector) return Result is
         Pol : constant Polarization := (if Variant (Variant'First) = 's' then Ty.S else Ty.P);
         Profile : constant Boolean := Name in "stack_flux_at" | "stack_absorption_density";
         N : constant Positive := V'Last - (if Profile then 1 else 0);
         Layers : St.Layer_Array (7 .. 7 + (N - 5) / 3 - 1);
         Sub : constant Complex := Cx (V (N - 3), V (N - 2));
         J : Natural := 0;
         Dot : constant Natural := Ada.Strings.Fixed.Index (Variant, ".");
         Z : Complex_Result;
         R : Result;
         Out_Values : St.Real_Array (13 .. 12 + Layers'Length);
         S : Status;
      begin
         for K in Layers'Range loop
            declare
               A : constant Positive := 2 + 3 * (K - Layers'First);
            begin
               Layers (K) := (Cx (V (A), V (A + 1)), V (A + 2));
            end;
         end loop;
         if Dot > 0 and then Name not in "stack_reflection" | "stack_transmission" then
            J := Natural'Value (Variant (Dot + 1 .. Variant'Last));
         end if;
         if Name in "stack_reflection" | "stack_transmission" then
            Z := (if Name = "stack_reflection"
                  then St.Stack_Reflection (Pol, V (1), Layers, Sub, V (N - 1), V (N))
                  else St.Stack_Transmission (Pol, V (1), Layers, Sub, V (N - 1), V (N)));
            if not Z.Ok then
               return (Ok => False, Failure => Z.Failure);
            end if;
            return Real_Value
              (if Variant (Variant'Last) = 'm' then Z.Value.Im else Z.Value.Re);
         elsif Name = "stack_reflectance" then
            R := St.Stack_Reflectance (Pol, V (1), Layers, Sub, V (N - 1), V (N));
         elsif Name = "stack_transmittance" then
            R := St.Stack_Transmittance (Pol, V (1), Layers, Sub, V (N - 1), V (N));
         elsif Name = "stack_absorptance" then
            R := St.Stack_Absorptance (Pol, V (1), Layers, Sub, V (N - 1), V (N));
         elsif Name = "stack_layer_absorptances" then
            S := St.Stack_Layer_Absorptances
              (Pol, V (1), Layers, Sub, V (N - 1), V (N), Out_Values);
            if not S.Ok then
               return (Ok => False, Failure => S.Failure);
            end if;
            R := St.Stack_Layer_Absorptance (Pol, V (1), Layers, Sub, V (N - 1), V (N), J);
            Assert (R.Ok and then Replay.Same_Bits
                    (Long_Float (R.Value), Long_Float (Out_Values (Out_Values'First + J))),
                    "bulk equals single by bits");
         elsif Name = "stack_layer_absorptance" then
            R := St.Stack_Layer_Absorptance (Pol, V (1), Layers, Sub, V (N - 1), V (N), J);
         elsif Name = "stack_flux_at" then
            R := St.Stack_Flux_At (Pol, V (1), Layers, Sub, V (N - 1), V (N), J, V (V'Last));
         else
            R := St.Stack_Absorption_Density
              (Pol, V (1), Layers, Sub, V (N - 1), V (N), J, V (V'Last));
         end if;
         return R;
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
                  Got : Result;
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
                          (Long_Float (Got.Value), Num (R, "o"), Eps, Num (R, "scale"),
                            Num (R, "k")),
                        Path & ": route O " & Id);
                     if Cell (R, "x") /= "-" then
                        Assert
                          (Replay.Route_X_Ok
                             (Long_Float (Got.Value), Num (R, "x"), Num (R, "o"),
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
         Assert (Rows = Want_Rows and then Errors = 100, "all stack rows replayed");
         Replay_File ("tests/data/layer_abs" & Suffix & ".tsv", Rows, Errors);
         Assert (Rows = (if Suffix = "" then 138 else 134) and then Errors = 18,
                 "all layer rows replayed");
         Replay_File ("tests/data/profile" & Suffix & ".tsv", Rows, Errors);
         Assert (Rows = (if Suffix = "" then 362 else 346) and then Errors > 0,
                 "all profile rows replayed");
      end Replay_Rows;

      function Near (Got, Want : Real; Tol : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Long_Float (Want)) <= Tol);

      function Sample (Name, Variant : String) return Long_Float is
         V : constant Vector := Parse
           ("1;2.25;0.5;40;1.5;0;80;1.5;0.25;500;0.5"
            & (if Name in "stack_flux_at" | "stack_absorption_density" then ";33" else ""));
      begin
         return Long_Float (Call (Name, Variant, V).Value);
      end Sample;

      --  Given lossless or absorbing stacks, when evaluated, then Rust route P holds.
      procedure Properties is
         Sub : constant Complex := Cx (1.52, 0.0);
         Base : constant St.Layer_Array (1 .. 3) :=
           [(Cx (1.7, 0.0), 80.0), (Cx (1.45, 0.02), 40.0), (Cx (2.1, 0.0), 25.0)];
         Lossless : St.Layer_Array (1 .. 10);
         Ns : constant Vector := [1.38, 1.46, 1.55, 1.7, 1.8, 1.9, 2.0, 2.05, 2.2, 2.3];
         Ds : constant Vector := [30.0, 45.0, 60.0, 20.0, 80.0, 50.0, 40.0, 70.0, 25.0, 55.0];
         Changed : St.Layer_Array (1 .. 4);
         Mirror : St.Layer_Array (1 .. 16);
         None : St.Layer_Array (1 .. 0);
         Values : St.Real_Array (1 .. 10);
         Empty : St.Real_Array (1 .. 0);
         S : Status;
         R, Tr, A, Original : Real;
      begin
         for J in Lossless'Range loop
            Lossless (J) := (Cx (Ns (J), 0.0), Ds (J));
         end loop;
         for J in Mirror'Range loop
            Mirror (J) := (Cx ((if J mod 2 = 1 then 2.3 else 1.38), 0.0),
                           550.0 / (4.0 * (if J mod 2 = 1 then 2.3 else 1.38)));
         end loop;
         for Pol in Ty.Polarization loop
            for Angle of Vector'[0.0, 0.5, 1.2] loop
               R := St.Stack_Reflectance (Pol, 1.0, None, Sub, 550.0, Angle).Value;
               Assert (Near (R, Interface_Reflectance
                       (Pol, Cx (1.0, 0.0), Sub, Fn.Sin (Angle)).Value, Tight), "empty R");
               Assert (Near (St.Stack_Transmittance (Pol, 1.0, None, Sub, 550.0, Angle).Value,
                       Interface_Transmittance
                       (Pol, Cx (1.0, 0.0), Sub, Fn.Sin (Angle)).Value, Tight), "empty T");
               R := St.Stack_Reflectance (Pol, 1.0, Lossless, Sub, 550.0, Angle).Value;
               Tr := St.Stack_Transmittance (Pol, 1.0, Lossless, Sub, 550.0, Angle).Value;
               A := St.Stack_Absorptance (Pol, 1.0, Lossless, Sub, 550.0, Angle).Value;
               Assert (Near (R + Tr, 1.0, Tight) and then Near (A, 0.0, Tight), "energy");
               S := St.Stack_Layer_Absorptances
                 (Pol, 1.5, Lossless, Sub, 550.0, Angle, Values);
               Assert (S.Ok, "all lossless layers");
               for V of Values loop
                  Assert (Near (V, 0.0, Tight), "lossless layer, also evanescent");
               end loop;
            end loop;
            Original := St.Stack_Reflectance (Pol, 1.0, Base, Sub, 500.0, 0.6).Value;
            for At_Pos in 1 .. 4 loop
               for J in Changed'Range loop
                  Changed (J) := (if J = At_Pos then (Cx (1.9, 0.01), 0.0)
                                  else Base (J - (if J > At_Pos then 1 else 0)));
               end loop;
               Assert (Near (St.Stack_Reflectance (Pol, 1.0, Changed, Sub, 500.0, 0.6).Value,
                             Original, Tight), "zero thickness anywhere");
            end loop;
            R := (2.3 / 1.38) ** 16 * 1.52;
            Assert (Near (St.Stack_Reflectance (Pol, 1.0, Mirror, Sub, 550.0, 0.0).Value,
                          ((1.0 - R) / (1.0 + R)) ** 2, Tight), "quarter wave closed form");
         end loop;
         S := St.Stack_Layer_Absorptances (Ty.S, 1.0, Base, Sub, 550.0, 0.0, Empty);
         Assert (not S.Ok and then Image (S.Failure.Name) = "out", "output length");
         S := St.Stack_Layer_Absorptances (Ty.S, 1.0, None, Sub, 550.0, 0.0, Empty);
         Assert (S.Ok, "empty bulk");
      end Properties;

      --  Given profiles, their flux difference and integrated density equal absorption.
      procedure Profiles is
         Layers : constant St.Layer_Array (1 .. 2) :=
           [(Cx (1.46, 0.0), 80.0), (Cx (0.97, 1.87), 20.0)];
         Sub : constant Complex := Cx (1.5, 0.0);
         Sum, A, D, Total : Real;
         F : Result;
      begin
         for Pol in Ty.Polarization loop
            Total := 0.0;
            for J in 0 .. 1 loop
               D := Layers (Layers'First + J).Thickness;
               A := St.Stack_Layer_Absorptance (Pol, 1.0, Layers, Sub, 550.0, 0.5, J).Value;
               Total := Total + A;
               Assert (Near (St.Stack_Flux_At (Pol, 1.0, Layers, Sub, 550.0, 0.5, J, 0.0).Value
                       - St.Stack_Flux_At (Pol, 1.0, Layers, Sub, 550.0, 0.5, J, D).Value,
                       A, Tight), "flux difference");
               Sum := 0.0;
               for K in 0 .. 64 loop
                  Sum := Sum + St.Stack_Absorption_Density
                    (Pol, 1.0, Layers, Sub, 550.0, 0.5, J, D * Real (K) / 64.0).Value
                    * (if K in 0 | 64 then 1.0 elsif K mod 2 = 0 then 2.0 else 4.0);
               end loop;
               Assert (Near (Sum * D / 192.0, A, Long_Float'Max (Tight, 1.0E-8)),
                       "integrated density");
            end loop;
            Assert (Near (Total, St.Stack_Absorptance
                    (Pol, 1.0, Layers, Sub, 550.0, 0.5).Value, Tight), "sum of layer A");
         end loop;
         F := St.Stack_Layer_Absorptance (Ty.S, 1.0, Layers, Sub, 550.0, 0.5, 2);
         Assert (not F.Ok and then Image (F.Failure.Name) = "layer", "layer offset");
      end Profiles;
   end Checks;

   package F64 is new Checks (Long_Float, "", 2.0 ** (-52), 1.0E-13, 552);
   package F32 is new Checks (Float, "_f32", 2.0 ** (-23), 1.0E-5, 512);

   procedure Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F64.Replay_Rows;
      F32.Replay_Rows;
   end Fixtures;

   type Names is array (Positive range <>) of access constant String;

   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F64.Properties;
      F32.Properties;
      F64.Profiles;
      F32.Profiles;
      for N of Names'[new String'("stack_reflection"), new String'("stack_transmission"),
                 new String'("stack_reflectance"), new String'("stack_transmittance"),
                 new String'("stack_absorptance"), new String'("stack_flux_at"),
                 new String'("stack_absorption_density")] loop
         for V of Names'[new String'("s.re"), new String'("p.re"),
                    new String'("s.im"), new String'("p.im")] loop
            declare
               Variant : constant String :=
                 (if N.all in "stack_flux_at" | "stack_absorption_density" then V (1) & ".0"
                  else V.all);
               X : constant Long_Float := F32.Sample (N.all, Variant);
               Y : constant Long_Float := F64.Sample (N.all, Variant);
            begin
               Assert (abs (X / Y - 1.0) < 1.0E-5, "precision agreement " & N.all);
            end;
         end loop;
      end loop;
   end Properties;

   overriding function Name (T : Stack_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Stack");
   end Name;

   overriding procedure Register_Tests (T : in out Stack_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Fixtures'Access, "Given stack fixtures, replay both precisions");
      Register_Routine (T, Properties'Access, "Given stacks, verify conservation and limits");
   end Register_Tests;
end Stack_Tests;
