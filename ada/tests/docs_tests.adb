with Ada.Containers.Indefinite_Vectors;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with GNAT.OS_Lib;

package body Docs_Tests is

   use AUnit.Assertions;

   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   Doc_Path : constant String := "docs/ada.md";

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Has_Line (Doc : Lines; Text : String) return Boolean is
   begin
      return (for some L of Doc => L = Text);
   end Has_Line;

   function Starts (Line, Prefix : String) return Boolean is
   begin
      return Line'Length >= Prefix'Length
        and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix;
   end Starts;

   --  The lines of the code block that follows Marker, and the line number of its first line.
   procedure Block (Doc : Lines; Marker : String; Found : out Lines; First : out Positive) is
      Index : Positive := 1;
   begin
      First := 1;
      while Index <= Natural (Doc.Length) and then Doc (Index) /= Marker loop
         Index := Index + 1;
      end loop;
      Assert (Index + 1 <= Natural (Doc.Length), Doc_Path & " has no " & Marker);
      First := Index + 2;
      Index := First;
      while Doc (Index) /= "```" loop
         Found.Append (Doc (Index));
         Index := Index + 1;
      end loop;
   end Block;

   procedure Same (What : String; Marker : String; Expected : Lines) is
      Doc   : constant Lines := Read_Lines (Doc_Path);
      Found : Lines;
      First : Positive;
   begin
      Block (Doc, Marker, Found, First);
      for I in 1 .. Natural (Expected.Length) loop
         Assert
           (I <= Natural (Found.Length) and then Found (I) = Expected (I),
            Doc_Path & " line" & Integer'Image (First + I - 1) & ": the " & What
            & " differs: expected " & Expected (I));
      end loop;
      Assert (Found.Length = Expected.Length, Doc_Path & ": the " & What & " has a wrong length");
   end Same;

   function Object_Root return String is
   begin
      return
        (if Ada.Environment_Variables.Exists ("RICEMATH_ADA_OBJ")
         then Ada.Environment_Variables.Value ("RICEMATH_ADA_OBJ")
         else "target/ada");
   end Object_Root;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Output  : constant String := Object_Root & "/example.out";
      Success : Boolean;
      Code    : Integer;
   begin
      Same ("example source", "<!-- example source -->", Read_Lines ("ada/examples/example.adb"));
      GNAT.OS_Lib.Spawn
        (Object_Root & "/bin/example", GNAT.OS_Lib.Argument_List'(1 .. 0 => null), Output,
         Success, Code);
      Assert (Success and then Code = 0, "the example program did not run");
      Same ("example output", "<!-- example output -->", Read_Lines (Output));
   end Test_Example;

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read_Lines (Doc_Path);
      Specs  : constant array (1 .. 8) of String (1 .. 15) :=
        ["angles         ", "color          ", "ellipsometry   ", "film           ",
         "incoherent     ", "plane_interface", "quarterwave    ", "stack          "];
      Plane  : constant String :=
        " Normal_Index Fresnel_Reflection Fresnel_Transmission Interface_Reflectance"
        & " Interface_Transmittance Rough_Reflection Debye_Waller_Reflection"
        & " Rough_Transmission Rough_Interface_Reflectance ";
      Prefix : constant String := "   function ";
      Count  : Natural := 0;
   begin
      for S of Specs loop
         for L of Read_Lines
           ("ada/src/ricemath_thinfilm-" & Ada.Strings.Fixed.Trim (S, Ada.Strings.Both) & ".ads")
         loop
            if Starts (L, Prefix) and then L (L'First + Prefix'Length) in 'A' .. 'Z' then
               declare
                  Rest : constant String := L (L'First + Prefix'Length .. L'Last);
                  Stop : Natural := Rest'First;
               begin
                  while Stop <= Rest'Last and then Rest (Stop) not in ' ' | '(' loop
                     Stop := Stop + 1;
                  end loop;
                  if Ada.Strings.Fixed.Trim (S, Ada.Strings.Both) /= "plane_interface"
                    or else Ada.Strings.Fixed.Index
                      (Plane, " " & Rest (Rest'First .. Stop - 1) & " ") > 0
                  then
                     Count := Count + 1;
                     Assert
                       (Has_Line (Doc, "### " & Rest (Rest'First .. Stop - 1)),
                        Doc_Path & " has no section for " & Rest (Rest'First .. Stop - 1));
                  end if;
               end;
            end if;
         end loop;
      end loop;
      Assert (Count >= 58, "too few public functions found:" & Natural'Image (Count));
   end Test_Functions;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Toml : constant Lines := Read_Lines ("ada/alire.toml");
      Want : constant array (1 .. 8) of String (1 .. 20) :=
        ["description = ""    ", "long-description = ", "website = ""        ",
         "authors = [""Kevin J", "maintainers = [""Kev", "maintainers-logins =", "licenses = ""       ",
         "tags = [""           "];
   begin
      for W of Want loop
         declare
            Key : constant String := Ada.Strings.Fixed.Trim (W, Ada.Strings.Right);
         begin
            Assert (for some L of Toml => Starts (L, Key), "ada/alire.toml has no " & Key);
         end;
      end loop;
      for L of Toml loop
         if Starts (L, "description = """) then
            Assert (L'Length - 17 <= 72, "the description has more than 72 characters");
         end if;
      end loop;
      Assert (Has_Line (Toml, "maintainers-logins = [""justanyone""]"), "maintainers-logins");
      Assert
        (Has_Line (Toml, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]"), "maintainers");
      Assert (Has_Line (Toml, "authors = [""Kevin J. Rice""]"), "authors");
   end Test_Alire;

   overriding
   function Name (T : Docs_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Docs");
   end Name;

   overriding
   procedure Register_Tests (T : in out Docs_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Functions'Access, "Every public function is in docs/ada.md");
      Register_Routine (T, Test_Example'Access, "The example equals docs/ada.md");
      Register_Routine (T, Test_Alire'Access, "The Alire fields");
   end Register_Tests;

end Docs_Tests;
