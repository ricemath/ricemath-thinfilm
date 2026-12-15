--  AUnit tests of the Ada angles and color packages: the replay of every fixture row of
--  their functions in f64 and f32, and ports of the Rust tests of src/angles.rs, src/color.rs.

with AUnit;
with AUnit.Test_Cases;

package Angles_Color_Tests is

   type Angles_Color_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Angles_Color_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Angles_Color_Case);

end Angles_Color_Tests;
