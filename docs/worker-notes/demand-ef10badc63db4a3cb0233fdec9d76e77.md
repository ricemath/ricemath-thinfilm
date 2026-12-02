Implement the assigned C header generator, generated header, and C smoke test.
Read the repository plan and API before changing the four task paths.
Preserve all existing gate steps and add the requested offline C library checks.
Verify stale-header detection, layout mismatch detection, and the project gate.
Initial check failed on the first export: the existing generator used the output regex group as the input list. Corrected group indexes, generated the missing header, and appended the four gate steps without changing existing steps.
