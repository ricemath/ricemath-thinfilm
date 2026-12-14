Resolve the go/README.md merge conflict while retaining both branches' documented behavior.
Read the repository plan and provenance before changing the conflicted documentation.
Investigate the reported gate timeout, run focused checks, then run tools/gate.sh.
Leave git metadata untouched; the launcher commits the resolved working tree.
Verified the resolved README against origin/dev-001; only the intended Rust-only batch API paragraph differs. Focused Go documentation tests passed in 2.345 seconds. Corrected an unsuccessful notes append caused by a working-directory mismatch; no product files changed.
