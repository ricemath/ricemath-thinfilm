--  Tests of docs/ada.md: every public function, the checked example and the Alire fields.
with AUnit, AUnit.Test_Cases;
package Docs_Tests is
   type Docs_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Docs_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Docs_Case);
end Docs_Tests;
