Plan: rewrite README.md for crates.io users, add tests/readme_for_users.rs, run focused tests, then the gate.
Why: crates.io shows README.md; it holds publish-state text that is now false.
Risk seen: other tests in tests/doc_examples.rs pin the old headings; the task allows only the example block there.
- read README, doc_examples, gate; next: language status sections.
- wrote README.md and tests/readme_for_users.rs; next: focused tests.
- 2 old tests fail on old headings (expected); next: gate with temporary heading edit, then revert.
- 2026-12-08T15:59:03Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:00:03Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:01:06Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:02:06Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:03:06Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:04:07Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:05:08Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:06:10Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-b7bdb006b1ea48f6be5a65175c4dd890.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- gate GREEN with the temporary heading edit; edit reverted. Without it 2 tests in doc_examples fail. Stopped: asked in NEEDS_OWNER.json; next attempt applies option 1.
