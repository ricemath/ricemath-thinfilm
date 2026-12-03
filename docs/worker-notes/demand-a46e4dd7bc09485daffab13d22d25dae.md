Fix the two reported static typing errors in python/tests/test_replay.py.
Preserve the fixture replay behavior and restrict implementation edits to that test.
Read the repository plan and provenance, then run focused checks and the declared gate.
Record validation results here for the launcher; do not write git metadata.
Unpacked the function table before selecting precision and typed results as scalar or iterable; pyright reports zero errors and Python ruff checks pass. The Python test suite and complete project gate are running; results pending.
Initial pytest: 10651 passed, 1 failed in 15.89s; replay found 162 status mismatches using the pre-existing 10644-row results file. Gate rebuilds native artifacts and regenerates that file; waiting for fresh results before diagnosing further.
