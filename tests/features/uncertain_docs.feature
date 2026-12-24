Feature: User pages for uncertain numbers in Python and R
  The tests are Rust tests in tests/uncertain_docs.rs; this project has no pytest.

  Scenario: plain first
    Given python/README.md, docs/python.md and r/README.md
    When each is read from the top
    Then the plain call comes first with no word about uncertainty before a separate later section (tests/uncertain_docs.rs plain_first)

  Scenario: side by side example
    Given the uncertainty section of each of these three files
    When it is parsed
    Then it holds a plain call and an uncertain call side by side and the sentence that plain calls do not change (tests/uncertain_docs.rs side_by_side_example)

  Scenario: scope table complete
    Given docs/uncertainty-scope.md
    When each in-scope function is listed
    Then each has an uncertain-capable entry in Python and R (tests/uncertain_docs.rs scope_table_complete)

  Scenario: page check passes
    Given the changed pages
    When tools/check_pages.py runs
    Then it exits 0 (tests/uncertain_docs.rs page_check_passes)

  Scenario: changelog entry
    Given CHANGELOG.md
    When it is read
    Then it has an entry for uncertain-number support in Python with no build machine named (tests/uncertain_docs.rs changelog_entry)
