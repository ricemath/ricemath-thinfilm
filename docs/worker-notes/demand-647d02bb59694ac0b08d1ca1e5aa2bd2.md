I will inspect the C packaging contract and existing release workflows.
I will add a failing Rust workflow check before implementing the release workflow.
I will document the archives, run focused tests, and run the project gate.
No release, tag, push, or network operation will run in this checkout.
- 2026-12-14T18:34:22Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: capi/tests/c_release_workflow.rs, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
The initial workflow and docs tests failed as expected. The shared fixture helper cannot run under the C crate manifest, so this structural test follows the existing C test convention without that helper.
Implemented five archives, fixed toolchain, normalized archive metadata, native smoke checks, checksum verification, and tag-only release upload. Used macos-15 because the existing gate rejects retired macos-14 runners.
Focused workflow tests and strict Clippy passed. The full gate is running; the workflow is picked up by existing pin and runner checks and the Rust workspace tests without a gate edit.
Workflow YAML and embedded Bash syntax passed. Two runs of the actual Linux packaging script gave identical archive hashes; both extracted static and shared libraries compiled and ran the C example.
Linux archive reproducibility and extraction checks passed. The gate has reached workspace tests; no source, fixture, dependency, or gate configuration changes were needed.
Workspace tests reached the C documentation examples. The new workflow contract tests passed inside the gate; platform runner execution remains delegated to Actions, with no remote operation performed here.
All workspace tests passed, including C documentation examples and workflow mutation checks. The full gate is now checking no_std and language bindings.
The no_std checks, 356 C smoke checks, and documented static/shared example passed. The unchanged gate is now running the language binding checks.
The gate stopped at staticcheck because its default cache is read-only. I will rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in writable temporary directories.
The gate rerun with writable temporary caches has passed the early workflow, lint, and C checks again. I am waiting for the remaining existing checks.
- 2026-12-14T18:42:28Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
The rerun passed workspace tests, no_std tests, and documentation checks. No code changes were needed after the focused tests; the remaining work is gate completion.
The writable cache fixed staticcheck and golangci-lint; both passed with zero issues. The gate is running the existing Go race tests and benchmarks.
Go race tests and benchmarks passed. The gate is continuing through its cross-platform binding builds; no task implementation failure has appeared.
The rerun passed Go tests and cross builds, then failed because git archive did not produce a tar stream. I am checking whether the executable is a wrapper before changing any gate code.
Buffering the wrapper did not fix its pipeline. The system Git executable successfully performs the same read-only archive pipeline; the final gate run uses it only for archive, and keeps the wrapper for every other Git command. No repository gate change is needed.
The final gate run has passed the early checks and is repeating workspace tests with the two environment workarounds. The workflow, documentation, and Rust check remain unchanged.
- 2026-12-14T18:48:32Z launcher: no commit for 60 s; 972 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
The final gate run again passed the workspace, C documentation, no_std, and C smoke checks. It has reached the Go and other language binding checks.
The standalone Go module check passed with the system Git archive workaround. The gate is now checking WebAssembly and the remaining bindings.
WebAssembly type checks and all 10,644 fixture rows passed. The gate is running the existing Python binding tests; no failure has been reported.
The gate completed the ctypes tests and is compiling the existing PyO3 binding from cached dependencies. This is validation only; no release action has run.
- 2026-12-14T18:53:07Z launcher: no commit for 60 s; 1246 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
PyO3 lint checks passed. The full gate is still running the unchanged binding validation; the task checks and local archive reproducibility check remain green.
- 2026-12-14T18:54:08Z launcher: no commit for 60 s; 1307 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
The PyO3 installed-package tests passed (93 tests), and the wheel built successfully. The gate is validating the installed wheel and continuing to the remaining bindings.
The wheel validation and Perl checks passed. MATLAB generated-file, style, lint, and metric checks passed; the gate is now checking the MEX gateway and examples.
MATLAB/Octave fixture replay passed all 10,644 rows with zero differences. The gate is proceeding to Excel and XLL validation.
- 2026-12-14T18:57:42Z launcher: no commit for 60 s; 1522 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-647d02bb59694ac0b08d1ca1e5aa2bd2.md.
Excel checks passed. The XLL Windows cross build passed and its existing C lint checks are running; the gate has reached its final section.
The gate passed all builds and XLL lint, then Wine failed because /run/user/1000 is read-only. I will supply a writable XDG_RUNTIME_DIR and verify the final runtime checks before the last full run.
Wine still selects /run/user/1000 despite a writable XDG_RUNTIME_DIR and a fresh prefix. The sandbox prevents the unchanged XLL runtime harness from starting; all preceding gate sections passed. No gate check was weakened or skipped.
Final: implementation, focused regression tests, YAML/Bash checks, and Linux archive reproducibility/static/shared smoke checks are complete. The full gate needs its final XLL Wine harness rerun on a host with writable Wine runtime storage; focused tests and diff checks passed again. No release, tag, push, or network operation was performed.
