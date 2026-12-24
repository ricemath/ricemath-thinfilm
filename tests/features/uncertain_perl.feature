Feature: Perl functions accept { value, std_dev } hash records
  The tests are Perl tests in perl/t/30-uncertain.t, run by tools/gate.sh with prove; this project has no pytest.

  Scenario: Plain calls do not change
    Given plain numbers
    When each in-scope Perl function runs
    Then the return type, result bits and error messages are the same (perl/t/30-uncertain.t "Plain calls do not change", perl/t/10-replay.t)

  Scenario: Uncertain calls agree with the reference
    Given each independent row of tests/data/uncertain_reference.tsv for an in-scope function
    When the function runs with { value, std_dev } records
    Then value, std_dev and gradient agree with the row and value has the bits of the plain result (perl/t/30-uncertain.t "Uncertain calls agree with the reference")

  Scenario: Records mix with plain numbers
    Given a call that mixes plain numbers and records
    When the function runs
    Then the result equals the result with std_dev 0 for each plain number, and all std_dev 0 gives std_dev 0 (perl/t/30-uncertain.t "Records mix with plain numbers")

  Scenario Outline: Invalid uncertain input gives an error
    Given an Uncertain object, a std_dev that is negative, infinite or NaN, or a nominal value outside the range
    When the function runs
    Then it dies with an error that names the reason (perl/t/30-uncertain.t "Invalid uncertain input gives an error")

  Scenario Outline: Near a limit or corner gives a warning
    Given an input within 2 standard deviations of its limit, or a point near a corner
    When the function runs
    Then the result is complete, warnings has a near_limit entry that names the input, and carp is called (perl/t/30-uncertain.t "Near a limit or corner gives a warning")

  Scenario Outline: A jump makes an output unavailable
    Given a point near a jump of ellipsometric_angles
    When the function runs
    Then that output is undef with its reason in unavailable and the other output is normal (perl/t/30-uncertain.t "A jump makes an output unavailable"); a call with no output left dies with the core error (capi/tests/propagate.rs)

  Scenario: The page shows the plain call first
    Given docs/perl.md
    When the documentation test reads it
    Then the plain example comes before the uncertainty section, which has both calls, the independence statement, the gradient example and the sentence that plain calls do not change (tools/check_pages.py)
