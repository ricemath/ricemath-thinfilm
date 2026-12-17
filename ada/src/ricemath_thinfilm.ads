--  Thin-film optics, Ada port of the Rust crate. An error is a value, not an exception.

package Ricemath_Thinfilm
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 96;

   --  A short text of at most Max_Text characters, held by value.
   type Text is private;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;
   function Image (T : Text) return String
   with
     Post => Image'Result'First = 1 and then Image'Result'Length <= Max_Text;

   --  The variants of the Rust Error enum.
   type Error_Kind is (Invalid_Input, No_Value);

   --  Why a function gave no value. Name is the argument of an invalid input.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when No_Value =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Display (E : Error) return String;

   --  The outcome of a check: either Ok or an error.
   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The shared input types of the function modules: complex number, polarization, layer.
   generic
      type Real is digits <>;
   package Types with SPARK_Mode => On is

      type Complex is record
         Re : Real := 0.0;
         Im : Real := 0.0;
      end record;

      type Polarization is (S, P);

      type Layer is record
         Index     : Complex;
         Thickness : Real := 0.0;
      end record;

   end Types;

   package Float_Types is new Types (Float);
   package Long_Float_Types is new Types (Long_Float);

private

   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

end Ricemath_Thinfilm;
