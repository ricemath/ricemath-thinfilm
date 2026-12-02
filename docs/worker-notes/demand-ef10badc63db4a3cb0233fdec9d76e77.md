Implement the assigned C header generator, generated header, and C smoke test.
Read the repository plan and API before changing the four task paths.
Preserve all existing gate steps and add the requested offline C library checks.
Verify stale-header detection, layout mismatch detection, and the project gate.
Initial check failed on the first export: the existing generator used the output regex group as the input list. Corrected group indexes, generated the missing header, and appended the four gate steps without changing existing steps.
Focused release build passed; initial smoke failed because pseudo-dielectric used normal-incidence coefficients. Oblique coefficients now give 174 passing checks. Split the generator into small mapping helpers to pass ruff without suppressions; next run the full gate and negative checks.
Verified 63 unique header names against the compiled archive symbols and trailing detail on all 60 fallible declarations. Stale-header detection passed; unknown ABI kinds and missing trailing detail are rejected with source line. First gate stopped at C lint for FLT_EPSILON promotion; added the explicit double cast required by the C lint flags.
C compiler and sanitizer checks passed; clang-tidy rejected combined declarations and counted each do/while check macro toward cognitive complexity. Replaced those macros with comma expressions and separated declarations, preserving every check and both precision expansions.
