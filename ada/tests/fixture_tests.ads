--  AUnit tests of the fixture reader and of the replay rules.

with AUnit;
with AUnit.Test_Cases;

package Fixture_Tests is

   type Fixture_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Fixture_Case);

end Fixture_Tests;
