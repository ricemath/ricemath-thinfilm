with Ada.Characters.Handling;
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
      Assert (Starts (Doc (Index + 1), "```"), Doc_Path & ": missing code fence");
      First := Index + 2;
      Index := First;
      while Index <= Natural (Doc.Length) and then Doc (Index) /= "```" loop
         Found.Append (Doc (Index));
         Index := Index + 1;
      end loop;
      Assert (Index <= Natural (Doc.Length), Doc_Path & ": unclosed code block");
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
      Assert
        (Natural (Found.Length) = Natural (Expected.Length),
         Doc_Path & " line" & Integer'Image (First + Natural (Expected.Length))
         & ": the " & What & " has a wrong length");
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

   Plane : constant String :=
     " Normal_Index Fresnel_Reflection Fresnel_Transmission Interface_Reflectance"
     & " Interface_Transmittance Rough_Reflection Debye_Waller_Reflection"
     & " Rough_Transmission Rough_Interface_Reflectance ";

   --  Helpers of the uncertain form; the page describes them in its own section.
   Helpers : constant String :=
     " Image Value Std_Dev Note_Of Make_Output Make_Unavailable Check_Std_Dev ";

   procedure Check_Section (Doc : Lines; Name : String) is
      Active : Boolean := False;
      Call, Types, Example, Units, Errors : Boolean := False;
   begin
      for L of Doc loop
         if L = "### " & Name then
            Active := True;
         elsif Active and then Starts (L, "##") then
            exit;
         elsif Active then
            Call := Call or else L = "**Ada call:**";
            Types := Types or else Starts (L, "**Ada types:**");
            Example := Example or else L = "**Example:**";
            Units := Units or else Ada.Strings.Fixed.Index
                (Ada.Characters.Handling.To_Lower (L), "unit") > 0
              or else Ada.Strings.Fixed.Index (L, "radian") > 0
              or else Ada.Strings.Fixed.Index
                (Ada.Characters.Handling.To_Lower (L), "dimensionless") > 0;
            Errors := Errors or else Starts (L, "**It fails when:**")
              or else Ada.Strings.Fixed.Index (L, "Errors") > 0;
         end if;
      end loop;
      Assert (Active, Doc_Path & " has no section for " & Name);
      Assert (Call and Types and Example, Doc_Path & ": incomplete section for " & Name);
      Assert (Units, Doc_Path & ": missing units for " & Name);
      Assert (Errors, Doc_Path & ": missing errors for " & Name);
   end Check_Section;

   --  Every public function of one spec has a section in the page. Returns how many it found.
   function Check_Spec (Doc : Lines; Unit : String) return Natural is
      Prefix : constant String := "   function ";
      Count  : Natural := 0;
   begin
      for L of Read_Lines ("ada/src/ricemath_thinfilm-" & Unit & ".ads") loop
         if Starts (L, Prefix) and then L (L'First + Prefix'Length) in 'A' .. 'Z' then
            declare
               Rest : constant String := L (L'First + Prefix'Length .. L'Last);
               Stop : Natural := Rest'First;
            begin
               while Stop <= Rest'Last and then Rest (Stop) not in ' ' | '(' loop
                  Stop := Stop + 1;
               end loop;
               if Ada.Strings.Fixed.Index (Helpers, " " & Rest (Rest'First .. Stop - 1) & " ")
                 > 0
               then
                  null;
               elsif Unit /= "plane_interface"
                 or else Ada.Strings.Fixed.Index (Plane, " " & Rest (Rest'First .. Stop - 1) & " ")
                         > 0
               then
                  Count := Count + 1;
                  Check_Section (Doc, Rest (Rest'First .. Stop - 1));
               end if;
            end;
         end if;
      end loop;
      return Count;
   end Check_Spec;

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Lines := Read_Lines (Doc_Path);
      Count : constant Natural :=
        Check_Spec (Doc, "angles") + Check_Spec (Doc, "color") + Check_Spec (Doc, "ellipsometry")
        + Check_Spec (Doc, "film") + Check_Spec (Doc, "incoherent")
        + Check_Spec (Doc, "plane_interface") + Check_Spec (Doc, "quarterwave")
        + Check_Spec (Doc, "stack");
   begin
      Assert (Count >= 58, "too few public functions found:" & Natural'Image (Count));
      Assert
        (Has_Line (Doc,
         "Answer : constant Ricemath_Thinfilm.Status := Stack.Stack_Layer_Absorptances"),
         "bulk layer absorptance returns the root Status type");
   end Test_Functions;

   function Has_Key (Toml : Lines; Key : String) return Boolean is
   begin
      return (for some L of Toml => Starts (L, Key));
   end Has_Key;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Toml : constant Lines := Read_Lines ("ada/alire.toml");
   begin
      Assert (Has_Key (Toml, "description = """), "ada/alire.toml has no description");
      Assert (Has_Key (Toml, "long-description = """), "ada/alire.toml has no long-description");
      Assert (Has_Key (Toml, "website = """), "ada/alire.toml has no website");
      Assert (Has_Key (Toml, "licenses = """), "ada/alire.toml has no licenses");
      Assert (Has_Key (Toml, "tags = ["), "ada/alire.toml has no tags");
      for L of Toml loop
         if Starts (L, "description = """) then
            Assert (L'Length - 16 <= 72, "the description has more than 72 characters");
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
