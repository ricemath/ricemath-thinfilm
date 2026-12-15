Repair the Ada stack row after the author bloat check.
Read the plan and current stack implementation and tests first.
Reuse existing Ada helpers and reduce the row to at most 400 lines.
Run focused Ada validation and the project gate before handoff.
Baseline AUnit suite passes all 18 tests; the stack row adds 784 lines relative to its dependency. Repeated public wrappers and test calls are the main reduction targets.
