Feature: R plain
  Scenario: plain call unchanged
    Given plain numbers for each in-scope R function
    Then type and result bits are the same and DESCRIPTION Imports is unchanged (r/tests/testthat/test-uncertain.R, test "plain call unchanged"; run by tests/uncertain_r.rs)
