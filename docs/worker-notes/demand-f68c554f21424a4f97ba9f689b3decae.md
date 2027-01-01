I will inspect the twelve named stack functions and the existing uncertainty forms.
I will retain existing forms and record permitted reasons for list inputs where propagation is unsuitable.
I will add focused validation for the resulting number-form entries and run the relevant checks.
The full gate is reserved for factory testing, as required by the session instructions.
Inspected all twelve signatures: each has an arbitrary-length layer slice and no existing uncertain form; the task permits the caller Monte Carlo reason. Added a regression test and started it before editing the reasons.
The new regression test failed on the original placeholder as expected. mw-test selected an unrelated Python file and passed an invalid argument to cargo; direct focused cargo testing works. Replaced only the twelve authorized uncertainty placeholders and retained all other number-form reasons.
Focused Rust tests passed: uncertainty coverage, number forms, number-form index, and unchanged plain signatures/result bits. Number-form completeness, bibliography and spec checks passed; checking the lint results and final diff next.
Finished: all twelve requested functions have the exact permitted list-input reason, with a regression that checks every row and its layer-slice signature. All four focused Rust test files, cargo fmt, focused clippy, number-form completeness, bibliography, specs and lint-standard checks passed. No plain source, public API, fixture, language binding or gate change; full gate awaits the factory.
