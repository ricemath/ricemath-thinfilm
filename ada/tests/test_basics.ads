with AUnit.Test_Cases;
with AUnit.Test_Suites;

package Test_Basics is
   type Basics_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Basics_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Basics_Case);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Basics;
