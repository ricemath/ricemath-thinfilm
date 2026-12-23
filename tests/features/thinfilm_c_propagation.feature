Feature: C propagation exports
  Scenario: Complete propagation API
    Given the uncertainty scope and the C API
    Then every in-scope function has a _propagate export (capi/tests/propagate.rs)
  Scenario: Reference propagation
    Given rows of tests/data/uncertain_reference.tsv
    Then values, std_dev and gradients agree (capi/tests/propagate.rs reference_propagation)
  Scenario: Ellipsometric angles propagation proof
    Given mpmath rows of tools/oracle/uncertain_reference.py for ellipsometric_angles
    Then the hand-written propagation agrees (capi/tests/propagate.rs ellipsometric_angles_reference)
  Scenario: Atomic propagation errors
    Then bad input leaves every output buffer unchanged (capi/tests/propagate.rs atomic_errors)
  Scenario: Limits and complete seam gradients
    Then seams and corners follow the complete-side rules (capi/tests/propagate.rs)
  Scenario: Jump availability
    Then partial availability returns status 0 (capi/tests/propagate.rs jump_gives_partial_result)
  Scenario: Plain API and fixed guardrails
    Then the plain header, numbers and bits do not change (tests/data/plain_api.txt)
