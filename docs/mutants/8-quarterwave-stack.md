Mutants not caught before this row: 11; killed by this row: 2; listed as equivalent: 9.

Killed by `tests/mutants_8_quarterwave_stack.rs` (each mutant was made by hand, its test failed, and the change was undone):

- src/color.rs line 57 (add), `+` to `-`: `tristimulus_of_zero_is_positive_zero`. A sum that is zero stays `+0`
  while `k = 100 / w` changes sign, so the mutant returns `-0`. Earlier mutant documents list this mutant as
  equivalent; that is wrong for a zero sum.
- src/color.rs line 281 (xyz_from_cielab), `>` to `>=`:
  `lightness_at_the_segment_limit_survives_the_round_trip`. The two branches differ in `f32` at `f = 6/29`.
  Earlier mutant documents list this mutant as equivalent or as not killed.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/complex.rs line 154 (Complex<T>::sqrt), col 56 | `>` to `>=` | The branches differ only when the larger part equals `T::MAX * quarter`, where scaling by the exact powers of two `quarter` and `T::TWO` gives the same bits (a part that becomes subnormal is too small to change `hypot` or the sum). |
| src/film.rs line 401 (film_extremum_wavelength), col 20 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/incoherent.rs line 88 (internal_of), col 31 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 82 (quarter_wave_thickness), col 37 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 26 | `a > zero` to `a >= zero` | The condition changes only at `a == 0`, where `a.abs() <= zero` on the next line returns the same error. |
| src/quarterwave.rs line 283 (v_coat_thicknesses), col 52 | `a < zero` to `a <= zero` | The condition changes only at `a == 0`, where `a.abs() <= zero` on the next line returns the same error. |
| src/stack.rs line 460 (stack_layer_absorptance), col 25 | `<` to `<=` | `j == layer` is tested first, so in the `else if` the conditions `j < layer` and `j <= layer` agree. |
| src/stack.rs line 557 (profile), col 25 | `<` to `<=` | `j == layer` is tested first, so in the `else if` the conditions `j < layer` and `j <= layer` agree. |
| src/stack.rs line 585 (profile), col 32 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
