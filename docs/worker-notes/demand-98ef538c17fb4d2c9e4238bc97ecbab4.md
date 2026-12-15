Repair the Ada stack row after the author bloat check.
Read the plan and current stack implementation and tests first.
Reuse existing Ada helpers and reduce the row to at most 400 lines.
Run focused Ada validation and the project gate before handoff.
Baseline AUnit suite passes all 18 tests; the stack row adds 784 lines relative to its dependency. Repeated public wrappers and test calls are the main reduction targets.
- 2026-12-15T07:29:17Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: ada/src/ricemath_thinfilm-instances.ads, ada/src/ricemath_thinfilm-stack.adb, ada/src/ricemath_thinfilm-stack.ads, ada/tests/stack_tests.adb, ada/tests/stack_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-98ef538c17fb4d2c9e4238bc97ecbab4.md.
The generic-instance reduction failed Ada elaboration checks; replaced it with internal shared power and layer-state routines while preserving public signatures. Checking the replacement now.
Shared helper refactor is in place. Restored the full profile implementation after finding that the historical source retrieval contained a truncated excerpt. Running AUnit and the unchanged gate next.
Kept the public API and original layer arithmetic; consolidated only the three power functions. The total row remains above 400 lines, so the bloat finding is not resolved yet.
Focused validation has been rerun after the final shared-power refactor. Waiting for the full gate before recording the remaining budget work and handing off.
AUnit reports 18 successful tests and no failures; the Ada format check passes. The row remains 774 added Ada lines, including registration and instances. Further reduction to 400 is unfinished; gnatcheck remains unavailable.
The library build also passes with warnings as errors. Final status is partial: the requested 400-line reduction is not achieved, and the full gate has not reported completion.
Handoff: the full gate exited 1, so GATE GREEN was not achieved. All 18 AUnit tests and Ada formatting pass. Shared power handling reduces 784 Ada lines to 774; the 400-line budget finding still needs repair.
