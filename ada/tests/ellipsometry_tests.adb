with Ada.Exceptions;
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
      type Vector is array (Positive range <>) of Real;
      function Parse (S : String) return Vector is
         First : Positive := S'First; K : Natural := 0;
         V : Long_Float; Absent, Ok : Boolean;
      begin
         return A : Vector (1 .. 1 + Ada.Strings.Fixed.Count (S, ";")) do
            for J in S'First .. S'Last + 1 loop
               if J > S'Last or else S (J) = ';' then
                  Fixture_Reader.Parse_Number (S (First .. J - 1), V, Absent, Ok);
                  Assert (Ok and then not Absent, "number " & S);
                  K := K + 1; A (K) := Real (V); First := J + 1;
               end if;
            end loop;
         end return;
      end Parse;
      function Call (Name, Tag : String; V : Vector) return Vector is
         Z : Complex_Result; A : E.Pair_Result; N : E.Triple_Result;
      begin
         if Name = "ellipsometric_angles" then
            A := E.Ellipsometric_Angles ((V (1), V (2)), (V (3), V (4)));
         elsif Name = "stack_ellipsometric_angles" then
            declare
               L : E.St.Layer_Array (7 .. 6 + (V'Length - 5) / 3);
               Last : constant Positive := V'Last;
            begin
               for J in L'Range loop
                  declare K : constant Positive := 2 + 3 * (J - L'First); begin
                     L (J) := ((V (K), V (K + 1)), V (K + 2));
                  end;
               end loop;
               A := E.Stack_Ellipsometric_Angles
                 (V (1), L, (V (Last - 3), V (Last - 2)), V (Last - 1), V (Last));
            end;
         elsif Name = "ellipsometric_nsc" then
            N := E.Ellipsometric_Nsc (V (1), V (2));
            if not N.Ok then raise Program_Error with Display (N.Failure); end if;
            return [N.Value (1), N.Value (2), N.Value (3)];
         else
            if Name = "pseudo_dielectric" then
               Z := E.Pseudo_Dielectric ((V (1), V (2)), (V (3), V (4)), V (5), V (6));
            elsif Name = "rho_from_angles" then Z := E.Rho_From_Angles (V (1), V (2));
            else Z := E.Pseudo_Dielectric_From_Angles (V (1), V (2), V (3), V (4));
            end if;
            if not Z.Ok then raise Program_Error with Display (Z.Failure); end if;
            return (if Tag = "re" then [Z.Value.Re] elsif Tag = "im" then [Z.Value.Im]
                    else [Z.Value.Re, Z.Value.Im]);
         end if;
         if not A.Ok then raise Program_Error with Display (A.Failure); end if;
         return (if Tag = "psi" then [A.Value (1)] elsif Tag = "delta" then [A.Value (2)]
                 else [A.Value (1), A.Value (2)]);
      end Call;
      --  Given both fixture sets, when replayed, then O/X and named errors match.
      procedure Replay_File (Path : String; Expected, Errors : Natural) is
         T : Fixture_Reader.Table; S : Status; Rows, Errs : Natural := 0;
         use Fixture_Reader;
         function C (R : Row; Name : String) return String is (R.Element (Col (T, Name)));
         function Num (R : Row; Name : String) return Long_Float is
            V : Long_Float; Absent, Ok : Boolean;
         begin Parse_Number (C (R, Name), V, Absent, Ok); return V; end Num;
      begin
         Read (Path, T, S); Assert (S.Ok, Path);
         for R of T.Rows loop
            declare Name : constant String := C (R, "function"); begin
               if Name in "ellipsometric_angles" | "pseudo_dielectric" |
                 "stack_ellipsometric_angles" | "rho_from_angles" |
                 "ellipsometric_nsc" | "pseudo_dielectric_from_angles" then
                  Rows := Rows + 1;
                  declare
                     Tag : constant String := (if Path = "tests/fixtures/values" & Suffix & ".tsv"
                                              then C (R, "variant") else "-");
                     Got : constant Vector := Call (Name, Tag, Parse (C (R, "args")));
                     O : constant Vector := Parse (C (R, "o"));
                     X : constant Vector := (if C (R, "x") = "-" then O else Parse (C (R, "x")));
                     Bound : constant Long_Float := Num (R, "k") * (Eps * Num (R, "scale"));
                  begin
                     Assert (C (R, "error") = "-", "expected error " & Name);
                     Assert (Got'Length = O'Length, "component count " & Name);
                     for J in Got'Range loop
                        --  Keep oracle values in f64, including for the f32 replay.
                        declare
                           Oracle : Long_Float; Absent, Ok : Boolean;
                           Text : constant String := C (R, "o"); Start : Positive := Text'First;
                           Part : Positive := 1;
                        begin
                           for K in Text'First .. Text'Last + 1 loop
                              if K > Text'Last or else Text (K) = ';' then
                                 if Part = J then
                                    Parse_Number (Text (Start .. K - 1), Oracle, Absent, Ok);
                                    Assert (Replay.Within (abs (Long_Float (Got (J)) - Oracle), Bound),
                                            "O " & Name & " " & C (R, "args"));
                                 end if;
                                 Start := K + 1; Part := Part + 1;
                              end if;
                           end loop;
                        end;
                        Assert (Replay.Route_X_Ok (Long_Float (Got (J)), Long_Float (X (J)),
                          Long_Float (O (J)), Bound + 4.0 * Eps * abs (Long_Float (O (J)))),
                          "X " & Name);
                     end loop;
                  exception
                     when Ex : Program_Error =>
                        Errs := Errs + 1;
                        declare Want : constant String := C (R, "error"); begin
                           Assert ((if Want = "NoValue" then
                             Ada.Exceptions.Exception_Message (Ex) (1 .. 8) = "no value"
                             else Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (Ex),
                               "invalid input " & Want (Want'First + 13 .. Want'Last) & ":") = 1),
                             "error " & Name & " " & C (R, "args"));
                        end;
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
         Replay_File ("tests/data/ellips2" & Suffix & ".tsv", 0, 0);
      end Fixtures;
      procedure Properties is begin null; end Properties;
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
