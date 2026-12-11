Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10.

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs line 154 (Complex::sqrt) | `>` to `>=` | At exactly `MAX/4` both paths scale by powers of two only, so the bits of the result are the same. |
| src/film.rs line 401 (film_extremum_wavelength) | `*` to `+` | The mutated term is `TWO * TWO`, and `TWO + TWO` is also exactly 4. |
| src/incoherent.rs line 88 (internal_of) | `*` to `+` | The mutated term is `TWO * TWO`, and `TWO + TWO` is also exactly 4. |
| src/interface.rs line 44 (q_of) | `!=` to `==` | `Complex::sqrt` returns a real part that is never below zero, so the test `q.re < 0` is never true and the second clause never acts. |
| src/quarterwave.rs line 82 (quarter_wave_thickness) | `*` to `+` | The mutated term is `TWO * TWO`, and `TWO + TWO` is also exactly 4. |
| src/quarterwave.rs line 283 (v_coat_thicknesses) col 26 | `>` to `>=` | A zero `a` returns the no-value error on the next line (`a.abs() <= zero`) whatever `opposite_ae` is. |
| src/quarterwave.rs line 283 (v_coat_thicknesses) col 52 | `<` to `<=` | A zero `a` returns the no-value error on the next line (`a.abs() <= zero`) whatever `opposite_ae` is. |
| src/stack.rs line 460 (stack_layer_absorptance) | `<` to `<=` | The case `j == layer` is taken by the first `if`, so the `else if` never sees equal values. |
| src/stack.rs line 557 (profile) | `<` to `<=` | The case `j == layer` is taken by the first `if`, so the `else if` never sees equal values. |
| src/stack.rs line 585 (profile) | `*` to `+` | The mutated term is `TWO * TWO`, and `TWO + TWO` is also exactly 4. |
