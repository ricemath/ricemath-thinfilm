with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Thinfilm;
with Ricemath_Thinfilm.Instances;

procedure Example is
   package Angles renames Ricemath_Thinfilm.Instances.Angles_Long_Float;
   package Plane renames Ricemath_Thinfilm.Instances.Plane_Long_Float;
   package Film renames Ricemath_Thinfilm.Instances.Film_Long_Float;
   package Design renames Ricemath_Thinfilm.Instances.Quarterwave_Long_Float;

   function Fmt (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fmt;

   procedure Show (Label : String; Answer : Angles.Result) is
   begin
      if Answer.Ok then
         Ada.Text_IO.Put_Line (Label & ": " & Fmt (Answer.Value));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Ricemath_Thinfilm.Display (Answer.Failure));
      end if;
   end Show;

   procedure Show (Label : String; Answer : Design.Result) is
   begin
      if Answer.Ok then
         Ada.Text_IO.Put_Line (Label & ": " & Fmt (Answer.Value));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Ricemath_Thinfilm.Display (Answer.Failure));
      end if;
   end Show;

   procedure Show (Label : String; Answer : Film.Result) is
   begin
      if Answer.Ok then
         Ada.Text_IO.Put_Line (Label & ": " & Fmt (Answer.Value));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Ricemath_Thinfilm.Display (Answer.Failure));
      end if;
   end Show;
begin
   Show ("Film reflectance at 550 nm",
         Film.Film_Reflectance
           (Plane.Ty.S, 1.0, (Index => (1.38, 0.0), Thickness => 99.6),
            (1.52, 0.0), 550.0, 0.0));
   Show ("Brewster angle, air to glass (radians)", Angles.Brewster_Angle (1.0, 1.5));
   Show ("Quarter-wave thickness of MgF2 at 550 nm (nm)",
         Design.Quarter_Wave_Thickness (1.38, 550.0, 0.0));
   Show ("Bragg mirror of 4 pairs, reflectance",
         Design.Bragg_Reflectance (2.35, 1.38, 4, 1.0, 1.52));
   Show ("Brewster angle with a zero index", Angles.Brewster_Angle (0.0, 1.5));
end Example;
