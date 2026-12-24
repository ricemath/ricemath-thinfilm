Feature: Python seam
  Scenario: corner and jump
    Given a seam within 2 std_dev
    Then a corner gives std_dev = u + s; a jump gives None, unavailable and an error for one output (tests/uncertain_python.rs seam)
