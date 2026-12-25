Feature: Ada uncertainty forms, first half
  Scenario: The comparison finds a missing form
    Given a temporary C header with _u, _propagate and _f32 forms and an Ada directory without one of them
    When the comparison function runs
    Then it returns only the missing base name and counts each _f32 form with its f64 form

  Scenario: New forms agree with the reference data
    Given the reference rows of cascade_reflectance and cascade_transmittance
    When the Ada overload is called with Measured inputs
    Then the value, the standard deviation and the gradient agree with the reference data

  Scenario: The value has the bits of the plain result
    Given the same input values
    When the plain call and the new overload run
    Then the two values have the same bits

  Scenario: Special cases agree with the core
    Given a correlated case and a near-limit case of the cascade functions
    When the new overloads run
    Then the standard deviation uses the correlation matrix and the note is the note of the Rust core

  Scenario: Film forms agree with the reference data
    Given the reference rows of film_extremum_wavelength and film_thickness_from_fringes, with correlation 0.0 and 0.4
    When the Ada overload is called with Measured inputs
    Then the value has the bits of the plain result and the standard deviation and gradient agree with the reference data (ada/tests/uncertain_tests.adb, Test_Film_Reference)

  Scenario: Film special cases
    Given a gap near 0, an angle near 0, a bad correlation and equal wavelengths
    When the film overloads run
    Then the note is near_limit for film_index or angle, and the bad inputs are errors (ada/tests/uncertain_tests.adb, Test_Film_Special)
