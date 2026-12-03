Mutants not caught before this row: 17; killed by this row: 12; listed as equivalent: 5.

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| src/interface.rs line 44 (q_of), col 32 | `==` to `!=` | `Complex::sqrt` always returns `re >= 0`, so `q.re < 0` is never true and the `(q.im ? 0) && q.re < 0` term is always false. |
| src/incoherent.rs line 88 (internal_of), col 31 | `*` to `+` | The mutated term is `T::TWO * T::TWO`, and `2 + 2` is the same value `4` in every float type. |
| src/stack.rs line 460 (stack_layer_absorptance), col 25 | `<` to `<=` | The branch `j == layer` is tested first, so in the `else if` branch `j < layer` and `j <= layer` are the same. |
| src/stack.rs line 557 (profile), col 25 | `<` to `<=` | The branch `j == layer` is tested first, so in the `else if` branch `j < layer` and `j <= layer` are the same. |
| src/stack.rs line 585 (profile), col 32 | `*` to `+` | The mutated term is `T::TWO * T::TWO`, and `2 + 2` is the same value `4` in every float type. |

The other 12 mutants are killed by `tests/mutants_2_interface_incoherent.rs` and by the `branch_rule_sign_and_zero_bits` test in `src/interface.rs`.
The `cargo mutants` command of the row was not run on this machine (the tool call was not allowed); the kills are argued from the code and the new tests were run against the real code only.
