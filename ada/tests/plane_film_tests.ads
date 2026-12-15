--  AUnit tests of the plane interface and film packages: fixture replay and ports of the Rust
--  tests of src/interface.rs, src/film.rs.

with AUnit;
with AUnit.Test_Cases;

package Plane_Film_Tests is

   type Plane_Film_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Plane_Film_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Plane_Film_Case);

end Plane_Film_Tests;
