Feature: Python limits
  Scenario: near limit warns, outside raises
    Given an input with nominal +/- 2 std_dev outside its range
    Then NearLimitWarning names the input and a nominal outside the range raises the plain error (tests/uncertain_python.rs limits)
