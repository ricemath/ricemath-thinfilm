# Worker notes: THINFILM-MUTANTS-6 (continuation after merge of refactory-7)

Plan: an earlier run wrote tests/mutants_6_quarterwave_color.rs and docs/mutants/6-quarterwave-color.md.
Check that the line numbers still match after the merge of refactory-7 (stack.rs, incoherent.rs changed),
run the new tests and tools/gate.sh, try once more to kill color.rs xyz_from_cielab `>` to `>=`.
- start: docs file present; checking test file, line numbers, and cargo-mutants.
