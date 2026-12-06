Mutants not caught before this row: 17; killed by this row: 0; listed as equivalent: 15 (cargo and cargo-mutants were not available on this machine, so no run was made; the other 2 mutants are argued as killed by an earlier row).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/color.rs line 57 (add) | `+` to `-` | Every sum and the factor `k = 100 / w` change sign together, so each product is bit-equal. |
| src/color.rs line 220 (cielab) | `>` to `>=` | At `t = 216/24389` the cube root and the linear form give the same bits. |
| src/color.rs line 281 (xyz_from_cielab) | `>` to `>=` | At `f = 6/29` the cube and the linear form give the same bits. |
| src/color.rs line 400 (delta_e2000) | `>` to `>=` | `dh == PI` needs `h1 = 0`, `h2 = PI`, and the sign flip then moves only a cross term near 1e-24. |
| src/color.rs line 402 (delta_e2000) | `<` to `<=` | Same case with `dh == -PI`. |
| src/color.rs line 417 (delta_e2000) | `<` to `<=` | `hs == 2 PI` with unequal chroma cannot be built from finite inputs. |
| src/film.rs line 401 (film_extremum_wavelength) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/incoherent.rs line 88 (internal_of) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/interface.rs line 44 (q_of) | `==` to `!=` | `Complex::sqrt` returns `re >= 0`, so `q.re < 0` is never true. |
| src/quarterwave.rs line 82 (quarter_wave_thickness) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/quarterwave.rs line 269 (v_coat_thicknesses), col 26 | `>` to `>=` | `a == 0` is already an error through `a.abs() <= zero`. |
| src/quarterwave.rs line 269 (v_coat_thicknesses), col 52 | `<` to `<=` | `a == 0` is already an error through `a.abs() <= zero`. |
| src/stack.rs line 460 (stack_layer_absorptance) | `<` to `<=` | The `j == layer` branch comes first, so `j < layer` and `j <= layer` agree in the `else if`. |
| src/stack.rs line 557 (profile) | `<` to `<=` | Same reason: `j == layer` is tested first. |
| src/stack.rs line 585 (profile) | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |

The mutants at src/color.rs lines 401 and 403 are argued as killed by `delta_e2000_hue_wraps_in_both_directions` in `tests/mutants_1_color_quarterwave.rs`; this row did not re-run it.
