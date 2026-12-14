Resolve the merge conflict in go/README.md while preserving both branches' documentation intent.
Read the repository plan and conflict context before editing the affected documentation.
Run focused Go checks and the required repository gate after resolution.
Leave git metadata untouched so the launcher can commit the resolved tree.
Resolved the conflict by keeping the base's earlier accuracy section and the branch's Rust-only batch API note; removed duplicate accuracy text and all conflict markers.
The first Go test command ran at the repository root and found no module; reran it in go/ and started the required gate.
All Go tests passed in 4.186 seconds, including README example validation; whitespace and conflict-marker checks passed. The repository gate has passed documentation checks and Rust clippy and is continuing through C checks.
The gate has passed C, JavaScript, Python, and shell lint checks and is compiling the Rust workspace tests; no further documentation changes are needed.
Rust core tests, including all three batch API tests, passed; the gate is continuing through binding tests. The resolved README remains the only task document changed.
