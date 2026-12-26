Feature: Ada uncertainty coverage in the gate
  Scenario: The real tree is covered
    Given the real capi/include and ada
    When the coverage test runs with --check
    Then it passes (tests/ada_uncertainty_gate.rs, real_tree_is_covered)

  Scenario: A removed form makes the test fail
    Given a temporary copy of ada with one uncertainty overload removed
    When the coverage comparison runs on the copy
    Then it fails and the message gives the name of the removed function (tests/ada_uncertainty_gate.rs, removed_form_is_found)

  Scenario: An old exception makes the test fail
    Given an exception for a function that is not in the C header or that has a form in ada
    When the coverage comparison runs
    Then it fails and gives the name of that function (tests/ada_uncertainty_gate.rs, old_exception_is_found, the self-test)

  Scenario: The gate runs the coverage test
    Given tools/gate.sh
    When its steps are examined
    Then it runs tests/test_ada_uncertainty_coverage.py under set -e, so a failure stops the gate (tests/ada_uncertainty_gate.rs, gate_runs_the_coverage_test)

  Scenario: The user page shows the forms
    Given the user page docs/ada.md
    When the documentation test reads it
    Then it shows a plain call and a call with an uncertainty (tests/ada_uncertainty_gate.rs, user_page_shows_the_forms)

  Scenario: Generated pages are current
    Given the finished change
    When the documentation generators run again
    Then no generated file changes (docs/ada.md has no generator; tools/check_pages.py checks the pages)
