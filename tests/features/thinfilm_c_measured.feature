Feature: C measured calls
  Scenario: Complete measured API
    Given the in-scope C function inventory
    Then every function has _u and _f32_u forms (capi/tests/measured.rs complete_measured_api)
  Scenario: Both forms replay the reference
    Given rows of tests/data/uncertain_reference.tsv
    Then standard deviations agree in both precisions (capi/tests/measured.rs both_forms_replay_the_reference)
    And nominal bits match the plain result (capi/tests/measured.rs nominal_bits_match_plain)
  Scenario: Measured errors are atomic
    Then bad input leaves every output buffer unchanged (capi/tests/measured.rs measured_errors_are_atomic)
  Scenario: Measured notes preserve availability
    Then near_limit and unavailable notes come with status 0 (capi/tests/measured.rs measured_notes_preserve_availability)
  Scenario: Shared types and frozen ABI
    Then sizes and offsets match, and C99 and C++ compile in both orders (capi/tests/measured.rs frozen_layouts, c99_and_cpp_consumers_share_guarded_types)
  Scenario: Four-thread uncertainty calls
    Then four threads get stable independent results (capi/tests/measured.rs four_threads_get_independent_results)
  Scenario: Wrapper compatibility and fixed guardrails
    Then the plain header, numbers and bits do not change (tests/plain_api_unchanged.rs, tests/data/plain_api.txt)
