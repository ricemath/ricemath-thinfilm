Feature: MATLAB functions accept value and std_dev structs under the same name
  The tests are Octave tests in matlab/tests/test_uncertain.m, run by tools/gate.sh; this project has no pytest.

  Scenario: Plain calls do not change
    Given plain numbers
    When each in-scope MATLAB function runs
    Then the return type, result bits and error messages are the same (matlab/tests/test_uncertain.m "Plain calls do not change", matlab/tests/test_replay.m)

  Scenario: Uncertain calls agree with the reference
    Given each independent row of tests/data/uncertain_reference.tsv for an in-scope function
    When the function runs with scalar structs
    Then value, std_dev and gradient agree with the row and value has the bits of the plain result (matlab/tests/test_uncertain.m "Uncertain calls agree with the reference")

  Scenario: Structs mix with plain numbers
    Given a call that mixes plain numbers and scalar structs
    When the function runs
    Then the result equals the result with std_dev 0 for each plain number, and all std_dev 0 gives std_dev 0 (matlab/tests/test_uncertain.m "Structs mix with plain numbers")

  Scenario Outline: Invalid uncertain input gives an error
    Given an array of structs, a std_dev that is negative, infinite or NaN, or a nominal value outside the range
    When the function runs
    Then it gives an error that names the reason (matlab/tests/test_uncertain.m "Invalid uncertain input gives an error")

  Scenario Outline: Near a limit or corner gives a warning
    Given an input within 2 standard deviations of its limit, or a point near a corner
    When the function runs
    Then the result is complete and warning is called with the identifier ricemath:thinfilm:near_limit (matlab/tests/test_uncertain.m "Near a limit or corner gives a warning")

  Scenario Outline: A jump makes an output unavailable
    Given a point near a jump of ellipsometric_angles
    When the function runs
    Then that output is NaN with its reason in unavailable and the other output is normal (matlab/tests/test_uncertain.m "A jump makes an output unavailable"); a call with no output left gives the core error (capi/tests/propagate.rs)

  Scenario: The page shows the plain call first
    Given docs/matlab.md
    When the documentation test reads it
    Then the plain example comes before the uncertainty section, which has both calls, the independence statement, the gradient example, the Uncertain handle statement and the sentence that plain calls do not change (matlab/tests/test_uncertain.m "The page shows the plain call first", tools/check_pages.py)
