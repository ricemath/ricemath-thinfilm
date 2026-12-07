Mutants not caught before this row: 17; killed by this row: 5; listed as equivalent: 12.

Killed by `tests/mutants_4_color_quarterwave.rs` (each checked by a hand mutation that makes the test fail):
src/color.rs lines 400 and 402 (`delta_e2000_keeps_a_hue_difference_of_exactly_pi`), lines 401 and 403
(`delta_e2000_is_bit_symmetric_across_the_hue_wrap`) and line 417
(`delta_e2000_mean_hue_at_a_hue_sum_of_exactly_two_pi`).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/color.rs line 57 (add) | `+` to `-` | Each running sum, the sum `w` and so `k = 100 / w` change only in sign (negation is exact), so each product `s * k` has the same bits and `w.abs()` is the same. |
| src/color.rs line 220 (cielab) | `>` to `>=` | At `t = 216/24389` (f64 and its `from_f64` value) `cbrt(t)` and `t * 841/108 + 4/29` have the same bits, checked with libm. |
| src/color.rs line 281 (xyz_from_cielab) | `>` to `>=` | At `f = 6/29` the cube `f * f * f` and `3 (6/29)^2 (f - 4/29)` have the same bits, checked in f64. |
| src/film.rs line 401 (film_extremum_wavelength) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/incoherent.rs line 88 (internal_of) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/interface.rs line 44 (q_of) | `==` to `!=` | `Complex::sqrt` returns `re >= 0`, so `q.re < 0` is never true and the second disjunct is false for both forms. |
| src/quarterwave.rs line 82 (quarter_wave_thickness) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 26 | `a > zero` to `>=` | The changed value only matters at `a == 0`, which returns the same error through `a.abs() <= zero` on the next line. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 52 | `a < zero` to `<=` | The changed value only matters at `a == 0`, which returns the same error through `a.abs() <= zero` on the next line. |
| src/stack.rs line 460 (stack_layer_absorptance) | `<` to `<=` | The `j == layer` branch comes first, so `j < layer` and `j <= layer` agree in the `else if`. |
| src/stack.rs line 557 (profile) | `<` to `<=` | The `j == layer` branch comes first, so `j < layer` and `j <= layer` agree in the `else if`. |
| src/stack.rs line 585 (profile) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |

The task list gives the `v_coat_thicknesses` mutants at line 269; the code has moved, and the two
comparisons of `a` are now at line 283.
