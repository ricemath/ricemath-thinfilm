Feature: COBOL -U entries, note field and example
  The tests are in tests/cobol_uncertain.rs, which runs tools/cobol_uncertain.sh (cobol/tests/check_uncertain.cob); this project has no pytest.

  Scenario: Old COBOL examples do not change
    Given the old replay program cobol/tests/replay.cob
    When it is compiled with the new copybooks in place
    Then it compiles without a change (tools/cobol_uncertain.sh compares the generated program with the file)

  Scenario: COBOL agrees with the reference table
    Given each row of tests/data/uncertain_reference.tsv
    When the -U entry of its function runs
    Then std_dev and gradient agree with the row (cobol/tests/check_uncertain.cob, 7000 rows are not needed: at least 40 table rows)

  Scenario: COBOL near limit gives a note
    Given critical_angle with transmitted 1.499 and incident 1.5
    When the -U call runs
    Then the status is 0 and the note field shows near_limit and the input (cobol/tests/check_uncertain.cob NEAR-LIMIT-TEST)

  Scenario: COBOL errors name the reason
    Given a nominal value outside its range, or a std_dev that is negative, infinite or NaN
    When the -U call runs
    Then the status names the reason, and for a bad std_dev DETAIL-FIELD names std_dev (cobol/tests/check_uncertain.cob ERROR-TESTS)

  Scenario: COBOL example shows both calls and the note
    Given cobol/example/brewster_u.cob
    When it is compiled and run
    Then it shows a plain result, an uncertain result with std_dev, and the note text (tools/cobol_uncertain.sh)

  Scenario: COBOL page puts the plain call first
    Given cobol/README.md
    When it is read
    Then the plain call comes before the section on uncertainty, which has both calls, the note field and the sentence on plain calls
