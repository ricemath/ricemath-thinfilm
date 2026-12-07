KEY_TAIL: SVERIF-FIX-R2-1-NUMERIC-EDGE-CASES
TITLE: Thinfilm SVERIF fix R2-1: fix large-value overflow and extreme-ratio defects
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2, F3, F4 and F12 of docs/sverif/report.md. They turn on the ignored tests finding_complex_sqrt_large_finite, finding_critical_angle_large_indices, finding_zero_pairs_extreme_ratio and finding_matched_index_v_coat in tests/sverif.rs. Files it may change: src/complex.rs, src/angles.rs, src/quarterwave.rs, src/ar_design.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given Complex::new(f64::MAX, 0.0), when sqrt runs, then the root is finite and close to f64::MAX.sqrt().
2. Given critical_angle(f64::MAX, f64::MAX / 2.0), when it runs, then the result is within 8 ulp of asin(0.5).
3. Given zero pairs with high=MAX and low=MIN_POSITIVE, when bragg_reflectance runs, then it returns the bare interface reflectance.
4. Given four indices equal to 1, when v_coat_thicknesses runs, then it returns a zero-reflection solution and not NoValue.
5. Given the four tests, when `cargo test --offline --test sverif` runs, then they pass without `#[ignore]`.

KEY_TAIL: SVERIF-FIX-R2-2-DOCS-AND-TEST-HELPERS
TITLE: Thinfilm SVERIF fix R2-2: close the documentation and test-helper findings
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5, F7, F8, F9 and F10 of docs/sverif/report.md. They turn on the ignored tests finding_missing_f32_documentation, finding_version_example, finding_current_public_inventory_documentation, finding_per_item_provenance and finding_every_spec_test_uses_common_helpers. Files it may change: src/lib.rs, src/interface.rs, tests/tir.rs, tests/ar_design.rs, tests/color2.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the normal_index rustdoc, when read, then it states the f32 computation rule, the citation and the read status.
2. Given VERSION in src/lib.rs, when its doc is read, then it holds a compiling example.
3. Given src/lib.rs, when read, then it no longer says all 30 functions.
4. Given tir, ar_design and color2 tests, when read, then each has `mod common;`.
5. Given the four tests of these findings, when `cargo test --offline --test sverif` runs, then they pass without `#[ignore]`.

KEY_TAIL: SVERIF-FIX-R2-3-FRESH-POINTS-COVERAGE
TITLE: Thinfilm SVERIF fix R2-3: extend fresh oracle points to all specs and a second route
SIZE: m
DEPENDS_ON: none
TEXT: Findings F6 and F11 of docs/sverif/report.md. They turn on the ignored tests finding_fresh_inventory_covers_specs and finding_fresh_second_route. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator run with `~/.venvs/sverif/bin/python -I`, when it finishes, then the TSV has a row for each of the 58 spec functions.
2. Given the TSV header, when read, then it has an independent S column.
3. Given the TSV, when `cargo test --offline --test sverif` runs, then the fresh tests pass and the two findings pass without `#[ignore]`.
