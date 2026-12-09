Mutants not caught before this row: 13; killed by this row: 2; listed as equivalent: 10 (1 more is not killed and not equivalent; see the last section).

Killed by `tests/mutants_6_quarterwave_color.rs`. Each mutant was made by hand, the tests were run and failed, and the change was undone:

- src/color.rs line 220 (cielab), col 25, `>` to `>=`: `cielab_a_star_is_negative_just_above_the_f32_limit`.
  In f32 the cube root of `(6/29)^3` rounds one step above the linear segment. With the mutant, `a*` is 0
  where `f` strictly increasing makes it negative.
- src/quarterwave.rs line 269 (v_coat_thicknesses), col 25, `&&` to `||`:
  `v_coat_with_only_ambient_equal_to_outer_has_no_solution` and the two other `v_coat_*` tests. They also kill
  the same mutation of the second `&&` on that line.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/color.rs line 57 (add) | `+` to `-` | Each sum begins at 0, so `0 - a - b ...` is the exact negation of `a + b ...` (negation is exact and rounding is symmetric). `k = 100 / w` also changes only in sign, so each product `s * k` and `w.abs()` have the same bits. |
| src/complex.rs line 154 (Complex<T>::sqrt), col 56 | `>` to `>=` | The two branches differ only when the larger part equals `T::MAX * quarter`. There, the scaled branch multiplies by `quarter` and by `T::TWO`, both exact powers of two, so the two branches give the same bits. |
| src/film.rs line 401 (film_extremum_wavelength), col 20 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/incoherent.rs line 88 (internal_of), col 31 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 82 (quarter_wave_thickness), col 37 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 26 | `a > zero` to `a >= zero` | The result changes only at `a == 0`, and line 284 returns the same error there through `a.abs() <= zero`. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 52 | `a < zero` to `a <= zero` | The result changes only at `a == 0`, and line 284 returns the same error there through `a.abs() <= zero`. |
| src/stack.rs line 460 (stack_layer_absorptance), col 25 | `<` to `<=` | The `j == layer` branch is tested first, so in the `else if` the conditions `j < layer` and `j <= layer` agree. |
| src/stack.rs line 557 (profile), col 25 | `<` to `<=` | The `j == layer` branch is tested first, so in the `else if` the conditions `j < layer` and `j <= layer` agree. |
| src/stack.rs line 585 (profile), col 32 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |

## Not killed and not equivalent

| Location | Mutation | Why no test kills it |
|---|---|---|
| src/color.rs line 281 (xyz_from_cielab), col 27 | `>` to `>=` | In f64 the two branches give the same bits at `f = 6/29`, but in f32 they do not. For `lab = [8, 0, 0]` and a white of 1, the real code gives `Y` one f32 step above the f32 nearest to `216/24389`, and the mutant gives that nearest value. A test based on exact mathematics therefore prefers the mutant. A test that pins the real bits would only copy the code. |

Earlier rows listed the line 220 and line 281 mutants as equivalent from f64 checks. This row finds
that both differ in f32.
