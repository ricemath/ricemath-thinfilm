I will reduce the reported line budget excess without changing the task plan or public behavior.
I will inspect the example, documentation checks, and gate configuration, then remove redundant content.
I will run the focused Excel checks and full project gate, keeping edits within the authorized paths.
The five focused documentation tests passed, including output mutation diagnostics; removed repeated prose to leave budget margin for the required notes.
The document is now 240 lines; TypeScript remains 144 lines with behavior unchanged. The full gate has passed initial lint checks and is running language tests.
The gate stopped at Go staticcheck because its default cache is read-only; rerunning with caches under /tmp avoids changing repository configuration.
With the temporary cache, Go static analysis passed with zero issues; waiting for the rest of the unchanged gate to finish.
Rust, Go, Python and Perl checks passed; wasm target rebuild was explicitly skipped because the target is absent, while the existing wasm supports the focused tests.
Finished: the full gate exited 0 with last line GATE GREEN; all 76 Excel tests passed. The final task content plus notes and README bullet remains below 400 lines.
