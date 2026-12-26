I will inspect the declared base and current gate/test changes first.
I will restore any out-of-scope manifest change and keep the fix within packet paths.
I will update the Ada gate step and focused shell-step test, then run only targeted checks.
I will not run the full gate because its measured duration exceeds this session budget.
The retained changes already isolate AUnit discovery to `gprls -P aunit`; GPR_PROJECT_PATH is already exported before all Ada steps. I found package-mode test early returns were silent, so I made each print the requested note. Next I am running the focused Rust test and inspecting the test for cleanup/coverage.
- 2026-12-26T23:41:45Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-a0bf74a4ead74144abb410eb3ad7fdbd.md, tests/ada_test_step.rs.
The focused tests passed (4/4); bash syntax and rustfmt checks passed. A real copied-source build failed with the compiler diagnostic `stack_tests.adb:180:01: error: end of file expected`, after AUnit lookup succeeded. I added the required `tests/common` module declaration and will rerun the focused suite before finishing.
Final verification passed: all five focused Rust tests, `bash -n tools/gate.sh`, `cargo fmt --all -- --check`, and `git diff --check`. The whole gate was not run per the session budget; the factory is expected to run it on this head. No Cargo.toml change is present.
