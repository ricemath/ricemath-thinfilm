Not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

# Mutants of `src/interface.rs`: equivalent mutants

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/interface.rs line 44 (q_of), col 32 | `==` to `!=` | `Complex::sqrt` (`src/complex.rs`, the two branches after `if x >= T::ZERO`) gives a real part `t = sqrt(...) >= 0` or `|y| / (2 t) >= 0` (or NaN), and the zero input gives `+0`, so `q.re < T::ZERO` is always false and the term `(q.im != 0 && q.re < 0)` (mutant: `q.im == 0`) is false for both `==` and `!=`. |

Check: the mutation was applied by hand to line 44 and `cargo test --offline` passed in full,
as the analysis predicts. No test can kill it while `Complex::sqrt` keeps a non-negative real part.
