Feature: R errors
  Scenario: bad std_dev and batch input
    Given a negative, infinite or NaN std_dev, or an uncertain number in a batch array
    Then the error names std_dev, or a type error is raised (r/tests/testthat/test-uncertain.R, test "bad std_dev and batch input"; run by tests/uncertain_r.rs)
