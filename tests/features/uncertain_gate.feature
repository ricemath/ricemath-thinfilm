Feature: Gate runs the Python and R uncertain tests
  Scenario: gate green
    Given the head
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN (tools/gate.sh runs cargo test --workspace, which runs tests/uncertain_python.rs, tests/uncertain_r.rs and tests/uncertain_docs.rs)
