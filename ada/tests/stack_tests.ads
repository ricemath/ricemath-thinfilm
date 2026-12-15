--  Stack fixture replay and conservation tests.

with AUnit;
with AUnit.Test_Cases;

package Stack_Tests is

   type Stack_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Stack_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Stack_Case);

end Stack_Tests;
