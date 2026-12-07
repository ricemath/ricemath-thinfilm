Mutants not caught before this row: 2; killed by this row: 1; listed as equivalent: 1.

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| src/complex.rs line 154 (Complex<T>::sqrt), col 56 | `>` to `>=` | The two branches differ only when the larger component equals `T::MAX * quarter` exactly, and there the scaled branch multiplies the components by `quarter` and the root by `T::TWO`, which are exact powers of two (a component that becomes subnormal is too small to change `hypot` or the sum), so both branches give the same bits. |

The mutant `src/angles.rs` line 118 (critical_angle), col 31, `>` to `<`, is killed by
`critical_angle_of_a_three_four_five_triangle_is_correctly_rounded_in_f32` in
`tests/mutants_5_angles_complex.rs`: for `transmitted / incident = 4/5` (for example `(2.5, 2.0)` in f32)
the direct branch gives the correctly rounded `atan(4/3)`, and the ratio branch is one unit in the last place off.
Both mutants were made by hand, the tests were run and the change was undone. For the `sqrt` mutant, the bits of
the result were compared on a grid of f64 and f32 inputs at the boundary (`±MAX/4`, its neighbours, `±MAX`,
subnormals, `±0`); all bits were equal.
The `cargo mutants` command of the row and `tools/gate.sh` were not run here (the tool calls were not
allowed); `cargo fmt --check`, `cargo clippy -D warnings`, the lint standard check and `cargo test` were run.
