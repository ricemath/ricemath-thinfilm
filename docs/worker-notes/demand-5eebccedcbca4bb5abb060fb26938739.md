Implement the Perl documentation row within its named paths.
Read the plan, public Perl API, and existing binding documents before writing the example.
Add executable documentation and isolated distribution checks, then run focused tests and the gate.
Keep generated distribution artifacts outside the checkout and leave git writes to the launcher.

Focused tests written first: distribution test fails on the missing example and manifest entries; documentation test currently cannot load the absent FFI::Platypus dependency. Next add the example and document, then inspect available local test tools.
Located already installed Perl dependencies and lint tools in a local temporary dependency prefix; no network needed. Confirmed the documentation test fails because docs/perl.md is absent; distribution checks now pass after adding the example and manifest entries.
Added the full 116-export API table and copied example output from an actual Perl run. New sources pass perlcritic; documentation checks pass. Fixing a Config import in the isolated distribution test before running the full gate.
Both focused tests pass (136 assertions, under one second). A temporary output-line mutation failed and named Example output line 1; restored the document immediately. The full project gate is running with local Perl lint tools enabled.
Reviewed the final scope: README differs by exactly the one requested Perl line; all new Perl code totals 165 lines. No whitespace errors. Full gate has passed Rust tests and lint checks and is continuing through no_std and language binding checks.
The full gate stopped at Go staticcheck because its default cache is read-only. Retrying the unchanged gate with XDG_CACHE_HOME, GOCACHE and GOLANGCI_LINT_CACHE under ignored target/; no protected project files changed.
Verified the missing-make edge case emits a reasoned SKIP with success. The gate retry uses writable caches and has passed the repeated Rust, C and no_std checks; waiting on the existing Go and remaining binding checks.
Writable-cache retry passed Go static analysis with zero issues and the Go race tests. No further implementation changes are needed; the remaining gate checks are still running.
Gate retry passed Go cross builds, WebAssembly equal-bit replay and the existing Python suite. All Perl sources pass syntax and perlcritic; the gate has reached perltidy and the complete Perl prove step.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including all six Perl tests (301 assertions), perlcritic and perltidy. Output mutation and missing-make checks passed; final status confirms no distribution artifacts in the tree. Local FFI teardown warnings also appear in existing Perl tests but do not fail the gate. No git writes performed; launcher handles the commit.
