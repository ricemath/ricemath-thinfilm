I will inspect the Ada stack port and the repository rules.
I will reduce the reported change to the 400-line budget by reusing existing helpers.
I will preserve the stack API, fixture replay, and error checks.
I will run the focused Ada tests and the project gate, then record the results.
The existing port is 767 lines across four files; all nine public functions and both replay precisions must remain. I will consolidate repeated declarations and test call setup.
Baseline AUnit passed all 18 tests in under a second. Shared amplitude handling and direct bulk input validation now remove duplicate work; compact signatures preserve API names and types.
