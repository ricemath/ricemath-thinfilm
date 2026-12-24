with Ada.Environment_Variables;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Angles_Color_Tests;
with Docs_Tests;
with Uncertain_Tests;
with Fixture_Tests;
with Ellipsometry_Tests;
with Incoherent_Quarter_Tests;
with Plane_Film_Tests;
with Stack_Tests;
with Ricemath_Thinfilm;

procedure Test_Runner is

   use Ricemath_Thinfilm;
   use AUnit.Assertions;

   --  The version line of the Rust manifest: the first line that starts with version.
   function Cargo_Version return String is
      Path : constant String :=
        (if Ada.Environment_Variables.Exists ("RICEMATH_CARGO_TOML")
         then Ada.Environment_Variables.Value ("RICEMATH_CARGO_TOML")
         else "Cargo.toml");
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11
              and then Line (Line'First .. Line'First + 9) = "version = "
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + 11 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("thickness", "must be at least 0"))
         = "invalid input thickness: must be at least 0",
         "invalid input text");
      Assert
        (Display (Invalid ("n", "must be finite"))
         = "invalid input n: must be finite",
         "invalid input text, second");
      Assert
        (Display
           (No_Value_Error ("the result is not a finite value of the type"))
         = "no value: the result is not a finite value of the type",
         "no value text");
      Assert (Invalid ("a", "b").Kind = Invalid_Input, "kind of invalid");
      Assert (No_Value_Error ("b").Kind = No_Value, "kind of no value");
   end Test_Texts;

   pragma Warnings (Off, "condition is always True");

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Thinfilm.Float_Types;
      use Ricemath_Thinfilm.Long_Float_Types;
      F  : constant Ricemath_Thinfilm.Float_Types.Layer :=
        (Index => (Re => 1.38, Im => 0.0), Thickness => 99.6);
      L  : constant Ricemath_Thinfilm.Long_Float_Types.Layer :=
        (Index => (Re => 1.38, Im => 0.0), Thickness => 99.6);
      FP : constant Ricemath_Thinfilm.Float_Types.Polarization :=
        Ricemath_Thinfilm.Float_Types.Polarization'First;
      LP : constant Ricemath_Thinfilm.Long_Float_Types.Polarization :=
        Ricemath_Thinfilm.Long_Float_Types.Polarization'First;
   begin
      Assert (F.Thickness = 99.6, "Float layer thickness");
      Assert (L.Thickness = 99.6, "Long_Float layer thickness");
      Assert
        (FP /= Ricemath_Thinfilm.Float_Types.P, "Float polarizations differ");
      Assert
        (LP /= Ricemath_Thinfilm.Long_Float_Types.P,
         "Long_Float polarizations differ");
   end Test_Types;

   type Basics_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Basics_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Basics_Case);

   overriding
   function Name (T : Basics_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Basics");
   end Name;

   overriding
   procedure Register_Tests (T : in out Basics_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal Rust Display");
      Register_Routine
        (T, Test_Types'Unrestricted_Access, "Types for both float types");
   end Register_Tests;

   The_Case : aliased Basics_Case;
   The_Fixture_Case : aliased Fixture_Tests.Fixture_Case;
   The_Angles_Color_Case : aliased Angles_Color_Tests.Angles_Color_Case;
   The_Plane_Film_Case : aliased Plane_Film_Tests.Plane_Film_Case;
   The_Incoherent_Quarter_Case :
     aliased Incoherent_Quarter_Tests.Incoherent_Quarter_Case;
   The_Stack_Case : aliased Stack_Tests.Stack_Case;
   The_Ellipsometry_Case : aliased Ellipsometry_Tests.Ellipsometry_Case;
   The_Docs_Case : aliased Docs_Tests.Docs_Case;
   The_Uncertain_Case : aliased Uncertain_Tests.Uncertain_Case;
   The_Suite : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      The_Suite.Add_Test (The_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Fixture_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Angles_Color_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Plane_Film_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Incoherent_Quarter_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Stack_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Ellipsometry_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Docs_Case'Unchecked_Access);
      The_Suite.Add_Test (The_Uncertain_Case'Unchecked_Access);
      return The_Suite'Unchecked_Access;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
