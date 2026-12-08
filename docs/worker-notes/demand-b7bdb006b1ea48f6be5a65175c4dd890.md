Plan: rewrite README.md for crates.io users, add tests/readme_for_users.rs, run focused tests, then the gate.
Why: crates.io shows README.md; it holds publish-state text that is now false.
Risk seen: other tests in tests/doc_examples.rs pin the old headings; the task allows only the example block there.
- read README, doc_examples, gate; next: language status sections.
- wrote README.md and tests/readme_for_users.rs; next: focused tests.
