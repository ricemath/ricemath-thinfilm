Will reduce the existing documentation change below the 400-line budget.
Keep the five examples, document checks, API coverage, and README paragraph.
Run focused Go tests, check mutation detection, then run the project gate.
Reflowed document paragraphs; preserved all text, tables, examples, and commands. Next simplify the checker and run the gate.
Reused the existing must helper for file reads and parsing; all five examples and both document tests pass with race detection. Starting the full project gate.
Gate passed Rust and C checks but staticcheck could not write its default cache. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
