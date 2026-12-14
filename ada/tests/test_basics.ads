with AUnit.Test_Cases;

package Test_Basics is
   type Basics_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Basics_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Basics_Case);
end Test_Basics;
