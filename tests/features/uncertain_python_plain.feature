Feature: Python plain
  Scenario: plain call unchanged
    Given plain numbers for each in-scope Python function
    Then type and result bits are the same and pyrmathuncertain is not in sys.modules (tests/uncertain_python.rs plain)
