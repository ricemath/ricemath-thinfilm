Feature: JavaScript functions accept { value, stdDev } records
  The tests are Node tests in wasm/tests/uncertain.mjs; this project has no pytest.

  Scenario: Plain calls do not change
    Given plain numbers and results recorded before the change
    When each in-scope JavaScript function runs
    Then the return type, result bits and error messages are the same (wasm/tests/uncertain.mjs "Plain calls do not change", wasm/tests/replay.mjs)

  Scenario: Uncertain calls agree with the reference
    Given each independent row of tests/data/uncertain_reference.tsv for an in-scope function
    When the function runs with { value, stdDev } records
    Then value, stdDev and gradient agree with the row and value has the bits of the plain result (wasm/tests/uncertain.mjs "Uncertain calls agree with the reference")

  Scenario: Records mix with plain numbers
    Given a call that mixes plain numbers and records
    When the function runs
    Then the result equals the result with stdDev 0 for each plain number, and all stdDev 0 gives stdDev 0 (wasm/tests/uncertain.mjs "Records mix with plain numbers")

  Scenario Outline: Invalid uncertain input gives an error
    Given an Uncertain object, a stdDev that is negative, infinite or NaN, or a nominal value outside the range
    When the function runs
    Then it throws an error that names the reason (wasm/tests/uncertain.mjs "Invalid uncertain input gives an error")

  Scenario Outline: Near a limit or corner gives a warning
    Given an input within 2 standard deviations of its limit, or a point near a corner
    When the function runs
    Then the result is complete, warnings has a near_limit entry that names the input, and console.warn is called (wasm/tests/uncertain.mjs "Near a limit or corner gives a warning")

  Scenario Outline: A jump makes an output unavailable
    Given a point near a jump of ellipsometricAngles
    When the function runs
    Then that output is null with its reason in unavailable and the other output is normal (wasm/tests/uncertain.mjs "A jump makes an output unavailable"); a call with no output left throws the core error (capi/tests/propagate.rs)

  Scenario: Types and pages show the plain call first
    Given thinfilm.d.ts, wasm/js/README.md and docs/wasm.md
    When the documentation test reads them
    Then the plain overload is first and the uncertainty section comes later with the independence statement and the gradient example (wasm/tests/uncertain.mjs "Types and pages show the plain call first", tools/check_pages.py)
