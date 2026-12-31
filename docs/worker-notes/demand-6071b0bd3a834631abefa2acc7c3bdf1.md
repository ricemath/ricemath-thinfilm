I read PLAN.md and the named Ada gate-step test. The test uses Unix permission APIs and invokes /bin/bash.
I will verify the base contents and nearby test patterns, then add platform guards where required.
I will run the focused test target and record its result.
The whole Ada gate-step harness needs Unix (/bin/bash and chmod), so I added a file-level Unix cfg; this prevents Windows compilation without disabling other tests.
Focused command `cargo test --offline --locked --test ada_test_step -j 2` passed all 5 tests; next I checked the diff and recorded the final state.
Final: the requested platform guard is in place; the full gate was intentionally not run under the session limit instruction.
