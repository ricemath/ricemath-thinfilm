# THINFILM-MUTANTS-9-INTERFACE worker notes

Plan: the one missed mutant is q_of line 44 `!=` to `==`. Complex::sqrt always gives Re >= 0 (or NaN),
so `q.re < 0` is never true and the mutant looks equivalent (same as docs/mutants/7-interface.md).
I will confirm with cargo mutants (or by hand), write docs/mutants/9-interface.md, and run tools/gate.sh.
- read src/interface.rs and Complex::sqrt; analysis: equivalent. Next: run cargo mutants.
- cargo mutants and tools/gate.sh calls needed approval (refused); used the hand fallback: `==` on line 44, full cargo test passed, line restored to `!=` (src/ equals base). Wrote docs/mutants/9-interface.md (equivalent). Last line: done, gate not run here.
