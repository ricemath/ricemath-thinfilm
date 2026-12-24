Feature: R limits
  Scenario: near limit warns, outside errors
    Given an input with nominal +/- 2 std_dev outside its range
    Then the full result returns with a condition-class warning that names the input; a nominal outside the range is an error (r/tests/testthat/test-uncertain.R, test "near limit warns, outside errors"; run by tests/uncertain_r.rs)
