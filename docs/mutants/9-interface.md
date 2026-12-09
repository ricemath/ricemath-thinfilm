Not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

# Mutants of `src/interface.rs`: equivalent mutants

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/interface.rs line 44 (q_of), col 32 | `!=` to `==` | `Complex::sqrt` (`src/complex.rs`) returns a real part that is `+0` for the zero input, `t = sqrt((m + x) / 2) >= 0` when `x >= 0`, or `|y| / (2 t) >= 0` when `x < 0` (NaN only for a NaN input), so `q.re < T::ZERO` is always false and the term `(q.im != 0 && q.re < 0)` is false for both `!=` and `==`. |

Check: the tool `cargo mutants` could not be run in this session, so the mutation was applied by
hand to line 44 and `cargo test --offline -p ricemath-thinfilm` passed in full (every unit,
integration and doc test), as the analysis predicts. The change was then undone. No test can kill
this mutant while `Complex::sqrt` keeps a real part that is not negative.
