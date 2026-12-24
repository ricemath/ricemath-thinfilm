Feature: Python values
  Scenario: value and std_dev match the reference
    Given a test uncertain object for each input
    Then value bits equal the plain result and std_dev matches tests/data/uncertain_reference.tsv (tests/uncertain_python.rs values)
