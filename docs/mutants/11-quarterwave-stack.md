Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10 (cargo-mutants was not run again here; the counts come from reading the code).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/complex.rs line 154 (`sqrt`) | `>` to `>=` | At `max(\|x\|,\|y\|) == MAX/4` the scaling factor is the exact power of two 0.25, so the scaled and unscaled paths give the same bits. |
| src/film.rs line 401 (`film_extremum_wavelength`) | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
| src/incoherent.rs line 88 (`internal_of`) | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
| src/interface.rs line 44 (`q_of`) | `!=` to `==` | `q` is a principal square root, so `q.im == 0` implies `q.re >= 0`; the branch `q.re < 0` is never true there. |
| src/quarterwave.rs line 82 (`quarter_wave_thickness`) | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
| src/quarterwave.rs line 283 (`v_coat_thicknesses`) col 26 | `a > zero` to `a >= zero` | The case `a == 0` is rejected right after by `a.abs() <= zero`, so the result is the same error. |
| src/quarterwave.rs line 283 (`v_coat_thicknesses`) col 52 | `a < zero` to `a <= zero` | Same: `a == 0` returns the same `NoValue` error on the next test. |
| src/stack.rs line 460 (`stack_layer_absorptance`) | `j < layer` to `j <= layer` | The branch `j == layer` is taken first in the `if` chain, so the `else if` never sees `j == layer`. |
| src/stack.rs line 557 (`profile`) | `j < layer` to `j <= layer` | Same `if` chain: `j == layer` is handled by the first branch. |
| src/stack.rs line 585 (`profile`) | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
