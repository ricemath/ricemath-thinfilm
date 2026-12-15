Will update the crates.io release workflow to use the organisation token only in the publish step.
Will preserve all other workflow checks and add a negative test for misplaced token configuration.
Will first demonstrate the updated check rejects the existing OIDC workflow, then run the focused tests and project gate.
No publishing, tagging, network fetching, or git writes are planned.
Updated release assertions first; the focused tests failed against the original OIDC workflow as expected. Replaced OIDC with the organisation secret in the publish step; next run the complete prerequisite tests and gate.
The job-level negative mutation initially failed an unrelated needs-position assertion; moved the injected env below needs so the token-location assertion is exercised. All 104 prerequisite tests now pass; running the full offline gate again.
- 2026-12-15T01:41:30Z launcher: no commit for 60 s; 218 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
The offline gate passed workflow validation, package checks, clippy and lint checks. It is now building and running the Rust suites; no further implementation changes are needed.
The gate remains in the cargo test compilation stage with no new output or failures this minute. Continuing to wait for the required complete gate result.
Standard Rust tests and all 73 doctests passed. The gate is compiling the SIMD configuration next; continuing the required gate without changing code.
- 2026-12-15T01:45:15Z launcher: no commit for 60 s; 443 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
SIMD test compilation continues with no failures or new output this minute. Waiting for the gate to advance to its remaining configurations and bindings.
The gate is still compiling SIMD tests without new output. No test failure has appeared; the workflow implementation and prerequisite tests remain complete.
SIMD tests and all 74 SIMD doctests passed. The gate is finishing SIMD clippy before the remaining build configurations and language checks.
SIMD clippy and validation-report comparison passed. The gate is now compiling the no-default-features host tests; continuing to await the final gate line.
The no_std test build continues without new output or failures. Keeping the implementation unchanged while the required full gate completes.
- 2026-12-15T01:51:15Z launcher: no commit for 61 s; 802 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
The no_std build completed and its tests are passing. Waiting for the remainder of that suite and the cross-target and binding gate checks.
- 2026-12-15T01:52:22Z launcher: no commit for 62 s; 870 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
The gate passed Rust/no_std, docs, embedded builds and C checks, then staticcheck failed because its default cache is read-only. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE pointing under /tmp; no repository configuration changes.
The full gate rerun with temporary cache locations is progressing through cached Rust checks; workflow regression tests passed again. Waiting for the Go lint stage that previously hit filesystem permissions.
Temporary cache directories resolved the filesystem issue: Go staticcheck and golangci-lint passed with zero issues. The gate is now running Go race tests and the remaining language bindings.
- 2026-12-15T01:56:01Z launcher: no commit for 60 s; 1089 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
Go race tests, benchmark checks and cross builds passed. The gate is checking the isolated Go module before the remaining bindings.
Isolated Go checks and Ada tests passed; Ada proved all 25 checks. The gate skipped unavailable gnatcheck according to its existing behavior and is now checking WebAssembly types and fixtures.
WebAssembly matched 10644 fixture rows bit for bit. Python ctypes passed 10686 tests with three existing skips; the gate is compiling PyO3 next.
PyO3 release build passed and its clippy check is running. Cargo reported a nonfatal cache database warning but continued; no repository changes were required.
PyO3 clippy, its Rust test and all 93 Python binding tests passed. The gate built the distributable wheel locally and is checking installation and fixture replay; nothing was published.
- 2026-12-15T02:01:46Z launcher: no commit for 60 s; 1434 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
Wheel validation passed. Perl passed 444 repository tests and its standalone smoke test; MATLAB style/lint/metric checks passed and Octave tests are running.
MATLAB replay passed 10644 rows with zero differences, and all 78 Excel tests passed. The gate is building the Windows XLL static library next.
The Windows XLL release library and cross build passed. The gate is running XLL clang-tidy/cppcheck before the final checks.
XLL lint passed, but Wine could not create its server directory under read-only /run/user/1000. Rerunning the full gate with XDG_RUNTIME_DIR under /tmp as well as the temporary cache locations; no source or gate changes.
- 2026-12-15T02:05:23Z launcher: no commit for 60 s; 1651 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
The final gate rerun is passing cached Rust checks with temporary cache/runtime paths. Only the release workflow, its regression tests and this required worker record were changed.
The gate rerun passed Rust, C, Go, Ada and WebAssembly checks again and reached Python. Temporary runtime/cache settings remain shell-only; no additional files were changed.
Python ctypes passed again with 10686 tests and three skips; PyO3 build and clippy also passed. Continuing through package checks toward the Wine harness with the temporary runtime directory.
All 93 PyO3 tests and 23 wheel validation tests passed again. The gate is now in Perl checks; continuing toward MATLAB, Excel and XLL.
Perl and MATLAB checks passed again, including MATLAB replay with zero differences. The final rerun reached Excel; XLL and Wine follow.
- 2026-12-15T02:11:11Z launcher: no commit for 60 s; 1999 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-8f90e7a1acbf4829a28d6dc6f562ab58.md.
Excel tests and the XLL cross build passed again. XLL static analysis is finishing; Wine will use the writable runtime directory on this run.
Wine still uses /run/user/1000 despite XDG_RUNTIME_DIR, so the gate remains blocked at its UDF harness. Inspecting the generated Wine runtime paths only to determine whether a temporary environment workaround is possible; release tests are complete.
About five minutes remain in the session budget. All requested implementation and tests are complete; every gate stage before the final Wine harness passed, but Wine still requires read-only /run/user/1000 despite temporary environment overrides.
Final result: organisation-token release workflow and misplaced-token regression tests are complete; 104 prerequisite tests pass. Full gate cannot reach GATE GREEN in this sandbox because the final XLL UDF harness cannot initialize Wine. No publishing, tags, git writes, or gate changes were performed.
