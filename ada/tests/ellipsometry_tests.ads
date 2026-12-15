--  Fixture replay and Rust property tests for ellipsometry.
with AUnit, AUnit.Test_Cases;
package Ellipsometry_Tests is
   type Ellipsometry_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Ellipsometry_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Ellipsometry_Case);
end Ellipsometry_Tests;
