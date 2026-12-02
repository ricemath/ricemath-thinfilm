Will reduce the existing documentation change below the 400-line budget.
Keep the five examples, document checks, API coverage, and README paragraph.
Run focused Go tests, check mutation detection, then run the project gate.
Reflowed document paragraphs; preserved all text, tables, examples, and commands. Next simplify the checker and run the gate.
Reused the existing must helper for file reads and parsing; all five examples and both document tests pass with race detection. Starting the full project gate.
Gate passed Rust and C checks but staticcheck could not write its default cache. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
Verified document words are unchanged and total scope is 390 lines including notes and README. Gate rerun has reached Go static analysis with writable caches.
Finished: focused race tests pass; full gate exits 0 with GATE GREEN using /tmp caches. Final scope is 392 lines including README and these notes; no documentation content or test coverage removed.
