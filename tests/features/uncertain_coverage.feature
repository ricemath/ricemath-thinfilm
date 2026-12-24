Feature: Each function in scope has an uncertain call in Ada, Fortran and COBOL
  The test is tests/uncertain_coverage.rs; this project has no pytest.

  Scenario: No function in scope is left out
    Given docs/uncertainty-scope.md
    When the coverage test compares it with the Ada, Fortran and COBOL bindings
    Then Fortran and COBOL have a call for each function in scope, and the Ada functions that still have none are the list ADA_PENDING of the test, which names each one
