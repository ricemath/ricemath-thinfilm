Will update the crates.io release workflow to use the organisation token only in the publish step.
Will preserve all other workflow checks and add a negative test for misplaced token configuration.
Will first demonstrate the updated check rejects the existing OIDC workflow, then run the focused tests and project gate.
No publishing, tagging, network fetching, or git writes are planned.
Updated release assertions first; the focused tests failed against the original OIDC workflow as expected. Replaced OIDC with the organisation secret in the publish step; next run the complete prerequisite tests and gate.
The job-level negative mutation initially failed an unrelated needs-position assertion; moved the injected env below needs so the token-location assertion is exercised. All 104 prerequisite tests now pass; running the full offline gate again.
