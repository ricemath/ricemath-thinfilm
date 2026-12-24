Feature: R correlation
  Scenario: x minus x
    Given one uncertain input used in two calls
    Then the difference has the std_dev of the combined derivative (r/tests/testthat/test-uncertain.R, test "x minus x"; run by tests/uncertain_r.rs)
