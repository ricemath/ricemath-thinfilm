Feature: Ada uncertainty forms, first group of nine
  The first nine names of the missing list, in byte order, are debye_waller_reflection,
  film_phase_thickness, film_reflectance, film_reflection, film_transmission,
  film_transmittance, fresnel_reflection, fresnel_transmission and interface_reflectance.
  This task adds the complex Measured type and the forms of interface_reflectance,
  fresnel_reflection and fresnel_transmission (ada/tests/uncertain_tests.adb, Test_Amplitude_Reference
  and Test_Amplitude_Special; Check_Amplitude compares the value bits with the plain call).

  Scenario: The complex Measured type accepts valid inputs and refuses invalid inputs
    Given complex inputs with a zero standard deviation, a zero imaginary part, correlated real and imaginary parts, and an invalid standard deviation
    When the complex Measured type is made and used
    Then the valid inputs keep their values and uncertainty and the invalid input gives Invalid_Input std_dev (ada/tests/uncertain_tests.adb, Test_Interface_Special)

  Scenario: The first group is not in the missing list
    Given the first nine names in byte order
    When python3 tests/test_ada_uncertainty_coverage.py --list-missing runs
    Then it prints none of interface_reflectance, fresnel_reflection and fresnel_transmission (the other six names remain, see the commit message)

  Scenario: First group agrees with the reference data
    Given the reference rows of interface_reflectance with correlation 0.0 and 0.4, polarizations S and P
    When the Ada overload is called with Measured inputs
    Then the value, the standard deviation and the gradient agree with the reference data (ada/tests/uncertain_tests.adb, Test_Interface_Reference)

  Scenario: First group values have the bits of the plain result
    Given the same input values
    When the plain call and the new overload run
    Then the two values have the same bits (ada/tests/uncertain_tests.adb, Check_Interface)

  Scenario: First group special cases agree with the core
    Given a correlated case, a near-limit case and the direction-dependent derivative case
    When the new overload runs
    Then the standard deviation uses the correlation matrix, the note is near_limit and the direction-dependent case gives No_Value (ada/tests/uncertain_tests.adb, Test_Interface_Special)

  Scenario: First group names are out of ADA_PENDING
    Given interface_reflectance has an overload and a replay test
    When cargo test --test uncertain_coverage runs
    Then ADA_PENDING does not contain it and no_function_in_scope_is_left_out passes (tests/uncertain_coverage.rs)

  Scenario: Debye-Waller reflection form agrees with the reference data and the core
    Given the reference rows of debye_waller_reflection (correlation 0.0 and 0.4, S and P), a correlated, a near-limit and a no-value case
    When the Ada overload is called with Measured inputs
    Then the value has the plain bits, the std_dev and the gradient agree with the reference data and the special cases agree with the core (ada/tests/uncertain_tests.adb, Test_Debye_Reference and Test_Debye_Special)

  Scenario: Film phase thickness form agrees with the reference data and the core
    Given the reference rows of film_phase_thickness (correlation 0.0 and 0.4), an exact case, a correlated case, invalid inputs and a near-limit angle
    When the Ada overload is called with Measured inputs
    Then the value has the plain bits, the std_dev and the gradient agree with the reference data and the special cases agree with the core (ada/tests/uncertain_tests.adb, Test_Phase_Reference and Test_Phase_Special)

  Scenario: Film reflection, transmission, reflectance and transmittance forms agree with the reference data and the core
    Given the reference rows of the four film forms (correlation 0.0 and 0.4, S and P), exact, correlated, invalid and near-limit cases
    When the Ada overload is called with Measured and Measured_Complex inputs
    Then the value has the plain bits, the std_dev and the gradient agree with the reference data and the special cases agree with the core (ada/tests/uncertain_tests.adb, Test_Film8_Reference and Test_Film8_Special)
