Feature: Ada uncertainty forms, second group of nine
  The second group is the nine names that the missing list printed on the start head:
  interface_transmittance, normal_index, pseudo_dielectric, rough_interface_reflectance,
  rough_reflection, rough_transmission, slab_reflectance, slab_transmittance and
  v_coat_thicknesses. This head has the first six forms. slab_reflectance, slab_transmittance
  and v_coat_thicknesses are not written yet and stay in ADA_PENDING (no technical reason).

  Scenario: The second group is not in the missing list
    Given the nine names of the second group
    When python3 tests/test_ada_uncertainty_coverage.py --list-missing runs
    Then it prints none of interface_transmittance, normal_index, pseudo_dielectric, rough_interface_reflectance, rough_reflection and rough_transmission

  Scenario: Second group agrees with the reference data
    Given the reference rows of the six new forms with correlation 0.0 and 0.4
    When the Ada overload is called with Measured inputs
    Then the value, the standard deviation and the gradient agree with the reference data (ada/tests/uncertain_tests.adb, Test_Rough_Reference, Test_Index_Reference and Test_Pseudo_Reference)

  Scenario: Second group values have the bits of the plain result
    Given the same input values
    When the plain call and the new overload run
    Then the two values have the same bits (ada/tests/uncertain_tests.adb, Check_Rough, Check_Index_Rows and Test_Pseudo_Reference)

  Scenario: Second group special cases agree with the core
    Given a correlated case, a near-limit case and a direction-dependent derivative case
    When the new overloads run
    Then the standard deviation uses the correlation matrix, the note is near_limit and the direction-dependent case gives No_Value (ada/tests/uncertain_tests.adb, Test_Rough_Special, Test_Index_Special and Test_Pseudo_Special)

  Scenario: Second group names are out of ADA_PENDING
    Given each of the six forms has an overload and a replay test
    When cargo test --test uncertain_coverage runs
    Then ADA_PENDING does not contain their names and no_function_in_scope_is_left_out passes (tests/uncertain_coverage.rs)
