Feature: Ada uncertainty forms, remaining functions
  Scenario: Each exception has a reason
    Given the list of functions that cannot have an uncertainty form
    When the test reads it
    Then each entry has a reason that is not empty and is not "Not written yet" (the list is empty so far)

  Scenario: Remaining forms agree with the reference data
    Given the reference rows of rho_from_angles and pseudo_dielectric_from_angles, with correlation 0.0 and 0.4
    When the Ada overload is called with Measured inputs
    Then the value, the standard deviation and the gradient agree with the reference data (ada/tests/uncertain_tests.adb, Test_Ellipsometry_Reference)

  Scenario: The value has the bits of the plain result
    Given the same input values
    When the plain call and the new overload run
    Then the two values have the same bits (ada/tests/uncertain_tests.adb, Check_Ellipsometry)

  Scenario: Special cases agree with the core
    Given a correlated case and a near-limit case
    When the new overloads run
    Then the standard deviation uses the correlation matrix (rows with correlation 0.4 in Test_Ellipsometry_Reference)

  Scenario: The user page describes the Ada uncertainty forms
    Given the finished user page
    When the test reads docs/ada.md
    Then the page names the Measured type, the complex Measured type, the correlations, the note and the unavailable output, and says the exception list is empty (tests/ada_uncertainty_remaining.rs, user_page_describes_the_forms)
