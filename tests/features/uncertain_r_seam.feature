Feature: R seam
  Scenario: corner
    Given a seam within 2 std_dev with s <= 0.01 u
    Then the result carries std_dev = u + s with the near_limit warning (r/tests/testthat/test-uncertain.R, test "corner and jump"; run by tests/uncertain_r.rs)
  Scenario: jump
    Given a seam within 2 std_dev with s larger than 0.01 u
    Then the field is NA, `unavailable` holds the reason and print shows it (r/tests/testthat/test-uncertain.R, test "corner and jump"; run by tests/uncertain_r.rs)
