Feature: R values
  Scenario: value and std_dev match the reference
    Given a test uncertain object for each input in the order of the plain function
    Then the value has the same bits as the plain result and std_dev matches tests/data/uncertain_reference.tsv (r/tests/testthat/test-uncertain.R, test "value and std_dev match the reference"; run by tests/uncertain_r.rs)
