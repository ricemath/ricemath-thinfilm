Feature: C uncertainty integration
  Scenario: Release includes optional uncertainty API
    Then the archive recipe stages and checks the optional header and a consumer links it (capi/tests/integration.rs release_ships_uncertain_header)
  Scenario: Header and export inventories agree
    Then every uncertain declaration is exported by the static library (capi/tests/integration.rs declarations_are_exported)
  Scenario: Plain-first uncertainty documentation
    Then the plain part is first and the uncertainty section order is fixed (capi/tests/integration.rs documentation_order)
  Scenario: Documented example handles notes
    Then the documented C99 example compiles and runs (capi/tests/page_examples.rs page_examples_print_what_the_page_shows)
  Scenario: Generated artifacts and pages conform
    Then tools/gen_capi.py --check and tools/check_pages.py pass (tools/gate.sh)
  Scenario: Complete gate is green
    Then tools/gate.sh ends with GATE GREEN
  Scenario: Aggregate scope and fixed guardrails
    Then the plain header and numbers do not change (tests/plain_api_unchanged.rs)
