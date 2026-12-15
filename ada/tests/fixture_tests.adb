with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Thinfilm;

package body Fixture_Tests is

   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   use type Fixture_Reader.Row_Vectors.Vector;

   Ours : constant String := "tests/fixtures/";
   Go_Copy : constant String := "go/testdata/fixtures/";

   --  The row counts of the Go reader are the row counts of its own copy of each file. A file
   --  gives the same count as the header says and as the Go copy.
   procedure Check_File (Name : String) is
      A, B    : Fixture_Reader.Table;
      Outcome : Ricemath_Thinfilm.Status;
   begin
      Fixture_Reader.Read (Ours & Name, A, Outcome);
      Assert (Outcome.Ok, "read " & Name);
      Fixture_Reader.Read (Go_Copy & Name, B, Outcome);
      Assert (Outcome.Ok, "read Go copy " & Name);
      Assert (A.Declared > 0, "header count of " & Name);
      Assert (Natural (A.Rows.Length) = A.Declared, "rows equal header of " & Name);
      Assert (A.Rows.Length = B.Rows.Length, "rows equal Go copy of " & Name);
      Assert (A.Columns.Length = B.Columns.Length, "columns equal Go copy of " & Name);
   end Check_File;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_File ("values.tsv");
      Check_File ("values_f32.tsv");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path    : constant String := "target/ada/bad_row.tsv";
      File    : Ada.Text_IO.File_Type;
      Table   : Fixture_Reader.Table;
      Outcome : Ricemath_Thinfilm.Status;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      Fixture_Reader.Read (Path, Table, Outcome);
      Assert (not Outcome.Ok, "a bad row is an error");
      Assert
        (Ricemath_Thinfilm.Display (Outcome.Failure)
         = "invalid input fixture: line 4: got 1 fields, want 2",
         "the error names the line: " & Ricemath_Thinfilm.Display (Outcome.Failure));
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V          : Long_Float;
      Absent, Ok : Boolean;
   begin
      Fixture_Reader.Parse_Number ("-", V, Absent, Ok);
      Assert (Absent and Ok, "dash is absent");
      Fixture_Reader.Parse_Number ("inf", V, Absent, Ok);
      Assert (Ok and then V > Long_Float'Last, "inf");
      Fixture_Reader.Parse_Number ("-inf", V, Absent, Ok);
      Assert (Ok and then V < -Long_Float'Last, "-inf");
      Fixture_Reader.Parse_Number ("nan", V, Absent, Ok);
      Assert (Ok and then not Replay.Within (V, 0.0), "nan");
      Fixture_Reader.Parse_Number ("1e-09", V, Absent, Ok);
      Assert (Ok and then V > 0.0, "exponent form");
      Fixture_Reader.Parse_Number ("x", V, Absent, Ok);
      Assert (not Ok, "bad text");
   end Test_Numbers;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replay.Route_O_Ok (1.0, 1.0, 1.0E-16, 0.0, 16.0), "zero scale, exact");
      Assert (not Replay.Route_O_Ok (1.0, 1.5, 1.0E-16, 0.0, 16.0), "zero scale, not exact");
      Assert (Replay.Route_O_Ok (1.0, 1.0, 1.0E-16, 1.0, 16.0), "inside");
      Assert (Replay.Same_Bits (0.0, 0.0), "same bits");
      Assert (not Replay.Same_Bits (0.0, -0.0), "zero signs differ");
      Assert (Replay.Same_Bits_32 (1.0, 1.0), "same bits, Float");
   end Test_Replay;

   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader");
   end Name;

   overriding
   procedure Register_Tests (T : in out Fixture_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay'Access, "Replay rules");
   end Register_Tests;

end Fixture_Tests;
