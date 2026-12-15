--  Test code: a reader for the tab-separated fixture files of tests/fixtures/. It follows the
--  Rust reader in tests/common/ and the Go reader: lines that start with # are comments,
--  the first other line holds the column names, each row must have as many fields.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Interfaces;
with Ricemath_Thinfilm;

package Fixture_Reader is

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   subtype Row is String_Vectors.Vector;

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Row, String_Vectors."=");

   type Table is record
      Columns  : Row;
      Rows     : Row_Vectors.Vector;
      Declared : Natural := 0;
   end record;

   --  Declared is the count that the header comment gives before " rows".
   --  A bad row gives an error that names the line.
   procedure Read
     (Path    : String;
      Result  : out Table;
      Outcome : out Ricemath_Thinfilm.Status);

   --  The index of a column, or 0 when it is absent.
   function Col (T : Table; Name : String) return Natural;

   --  A number field: nan, inf, -inf or a decimal text. Absent is the field "-".
   procedure Parse_Number
     (Field  : String;
      Value  : out Long_Float;
      Absent : out Boolean;
      Ok     : out Boolean);

   --  The bits of a Long_Float, to compare results by bits.
   function Bits (X : Long_Float) return Interfaces.Unsigned_64;

   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float;

end Fixture_Reader;
