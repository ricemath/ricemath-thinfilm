Feature: Python errors
  Scenario: bad std_dev and batch input
    Given a bad std_dev or an uncertain number in a batch array
    Then the error names std_dev, or a type error is raised (tests/uncertain_python.rs errors)
