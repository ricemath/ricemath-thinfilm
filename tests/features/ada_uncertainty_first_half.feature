Feature: Ada uncertainty forms, first half
  Scenario: The comparison finds a missing form
    Given a temporary C header with _u, _propagate and _f32 forms and an Ada directory without one of them
    When the comparison function runs
    Then it returns only the missing base name and counts each _f32 form with its f64 form
