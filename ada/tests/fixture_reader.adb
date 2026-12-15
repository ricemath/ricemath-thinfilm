with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Ada.Containers;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_64;

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function Bits (X : Long_Float) return Interfaces.Unsigned_64 is
   begin
      return To_Bits (X);
   end Bits;

   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float is
   begin
      return To_Float (B);
   end From_Bits;

   Tab : constant Character := Character'Val (9);

   procedure Split (Line : String; Fields : in out Row) is
      Start : Positive := Line'First;
   begin
      Fields.Clear;
      for I in Line'Range loop
         if Line (I) = Tab then
            Fields.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Fields.Append (Line (Start .. Line'Last));
   end Split;

   --  The count in a header comment of the form "...; 3523 rows".
   function Declared_Count (Line : String) return Natural is
      Last  : constant Natural :=
        Ada.Strings.Fixed.Index
          (Line, " rows", Going => Ada.Strings.Backward);
      First : Natural;
   begin
      if Last = 0 then
         return 0;
      end if;
      First :=
        Ada.Strings.Fixed.Index
          (Line (Line'First .. Last - 1), " ", Going => Ada.Strings.Backward);
      if First = 0 or else First + 1 > Last - 1 then
         return 0;
      end if;
      return Natural'Value (Line (First + 1 .. Last - 1));
   exception
      when Constraint_Error =>
         return 0;
   end Declared_Count;

   procedure Fail (Outcome : out Ricemath_Thinfilm.Status; Reason : String) is
   begin
      Outcome :=
        (Ok      => False,
         Failure => Ricemath_Thinfilm.Invalid ("fixture", Reason));
   end Fail;

   procedure Read
     (Path    : String;
      Result  : out Table;
      Outcome : out Ricemath_Thinfilm.Status)
   is
      File    : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
      Fields  : Row;
   begin
      Result := (others => <>);
      Outcome := (Ok => True);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               if Result.Declared = 0 then
                  Result.Declared := Declared_Count (Line);
               end if;
            else
               Split (Line, Fields);
               if Result.Columns.Is_Empty then
                  Result.Columns := Fields;
               elsif Fields.Length /= Result.Columns.Length then
                  Fail
                    (Outcome,
                     "line" & Natural'Image (Line_No) & ": got"
                     & Ada.Containers.Count_Type'Image (Fields.Length)
                     & " fields, want"
                     & Ada.Containers.Count_Type'Image
                         (Result.Columns.Length));
                  Ada.Text_IO.Close (File);
                  return;
               else
                  Result.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         Fail (Outcome, "no column line in " & Path);
      end if;
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         Fail (Outcome, "cannot open " & Path);
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   procedure Parse_Number
     (Field  : String;
      Value  : out Long_Float;
      Absent : out Boolean;
      Ok     : out Boolean) is
   begin
      Value := 0.0;
      Absent := Field = "-";
      Ok := True;
      if Absent then
         return;
      elsif Field = "nan" then
         Value := To_Float (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         Value := To_Float (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         Value := To_Float (16#FFF0_0000_0000_0000#);
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         Ok := False;
   end Parse_Number;

end Fixture_Reader;
