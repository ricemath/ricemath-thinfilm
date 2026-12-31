Continue the existing number-form implementation and resolve retained review findings.
Inspect documentation and binding readers that accidentally include generated forms.
Preserve plain APIs and generated code; run focused checks and lint steps.
Leave the full gate to factory validation as required by this session.
Reproduced PHP README generator failure; existing page and number-form checks pass. Added a Rust regression for generated-only inventory filtering; running it before fixing the reader.
Regression failed on the old PHP reader as expected. Filtered only declarations under src/generated; PHP generation check now passes without changing PHP output files. Running compatibility, citation and documentation tests.
Documentation, bibliography (18 tests), API inventory, ratio forms and plain-bit compatibility tests pass. Workspace clippy found unnecessary raw-string hashes in the new regression; removed them and will rerun lint.
All 64 library tests and eight module fixture suites pass. Workspace clippy, formatting, lint-standard self-tests, full tools/tests ruff scan, fixture hashes and number-form generation checks pass. Running PHP package tests and no_std library tests as final focused validation.
Finished: PHP package coverage, replay, errors, loader and page tests pass; final bibliography and user-page checks pass. All requested implementation work is written, plain APIs and fixtures remain unchanged. Full repository gate remains for factory execution under the session rule.
