Plan: find tests that read outside the package or start programs; exclude them in Cargo.toml include; add gate step to test the unpacked package; update release-ci.yml, check test, docs, CHANGELOG.
- Found candidates by grep: ada_*, cobol_uncertain, go_uncertain_coverage, uncertain_{coverage,docs,guide,python,r}, doc_examples, fn_docs, lint_standard, plain_api_unchanged. Next: build package and run its tests to find the rest.
- Edited Cargo.toml include, release-ci.yml (+template), cross.toml, docs, CHANGELOG. Next: i8/u8 fix (point 5), gate.sh step, capi test (point 4).
- Done: gate step runs (370 tests pass unpacked), capi/tests/release_ci_package.rs passes, point 5 already green on base. Final commit.
