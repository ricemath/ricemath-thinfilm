--  AUnit tests of the incoherent and quarter-wave packages: fixture replay and ports of the
--  Rust tests of tests/incoherent.rs and tests/quarterwave.rs.

with AUnit;
with AUnit.Test_Cases;

package Incoherent_Quarter_Tests is

   type Incoherent_Quarter_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Incoherent_Quarter_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Incoherent_Quarter_Case);

end Incoherent_Quarter_Tests;
