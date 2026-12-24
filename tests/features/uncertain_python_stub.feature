Feature: Python stub
  Scenario: plain first, overload second
    Given the .pyi stub
    Then the plain signature is first and unchanged and an overload follows (tests/uncertain_python.rs stub)
