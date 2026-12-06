KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-AND-SKIPPED
TITLE: Thinfilm SVERIF fix 1: run the fresh oracle points and check the SKIPPED statements of the SVERIF-2 report
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B, all SKIPPED statements). With mpmath and numpy available, run tools/sverif/fresh_points.py to make tests/sverif/generated/fresh_points.tsv, run the fresh-point tests of tests/sverif.rs, then check each SKIPPED statement of the report (signatures, edge values, error variants, python error variants of python/tests/test_replay.py) and turn it into yes or a finding with a failing ignored test. The files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given mpmath is installed, when `python3 -I tools/sverif/fresh_points.py --date <date>` runs, then tests/sverif/generated/fresh_points.tsv exists and its first line names the script, the date and the mpmath version.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then the fresh_points_f64 and fresh_points_f32 tests count more than 0 rows and pass.
3. Given the report, when it is read, then every statement of docs/sverif/dod.md is yes, no or SKIPPED with a reason that names a missing tool.
