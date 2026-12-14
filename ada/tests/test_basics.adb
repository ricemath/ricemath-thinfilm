with Ada.Environment_Variables;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Thinfilm;
with Ricemath_Thinfilm.Float_Types;
with Ricemath_Thinfilm.Long_Float_Types;

package body Test_Basics is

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

   overriding
   function Name (T : Basics_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Basics");
   end Name;

   overriding
   procedure Register_Tests (T : in out Basics_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Access, "Error texts equal Rust Display");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Types'Access, "Types for both float types");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Basics_Case);
      return Result;
   end Suite;

end Test_Basics;
