Mutants not caught before this row: 37; killed by this row: 27; listed as equivalent: 10 (cargo-mutants was not run again here; the counts come from reading the code and from the tests in `tests/mutants_1_color_quarterwave.rs`).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/color.rs `add` (tristimulus) | `+` to `-` | Every sum (X, Y, Z and the y-weight sum) changes sign together, and `k = 100 / w` changes sign too, so each product `sx * k` is bit-equal. |
| src/color.rs `cielab` line 220 | `t > d3` to `t >= d3` | At `t = 216/24389` the cube root and the linear form give the same bits (checked), and for any other `t` the two comparisons agree. |
| src/color.rs `xyz_from_cielab` line 281 | `f > edge` to `f >= edge` | At `f = 6/29` the cube and `3 (6/29)^2 (f - 4/29)` give the same bits (checked), and for any other `f` the two comparisons agree. |
| src/color.rs `delta_e2000` line 400 | `dh > PI` to `dh >= PI` | A float `dh` equal to `PI` needs `h1 = 0` and `h2 = PI`, where the mean hue is `PI/2`; there `dtheta` is about 1e-24, so the sign flip of `dH` changes only a cross term far below one ulp of the radicand. |
| src/color.rs `delta_e2000` line 402 | `dh < -PI` to `dh <= -PI` | Same case with `h1 = PI` and `h2 = 0`: the mean hue is `PI/2` and the changed sign of `dH` multiplies a cross term of about 1e-24. |
| src/color.rs `delta_e2000` line 417 | `hs < two_pi` to `hs <= two_pi` | `hs == 2 PI` with `\|h1 - h2\| > PI` and unequal chroma cannot be built from finite inputs (`h1 + h2` is not exactly `2 PI` when `C1 != C2`); with equal chroma `dC = 0` and the changed `hm` only moves `T` by one ulp. |
| src/film.rs `film_extremum_wavelength` line 401 | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
| src/quarterwave.rs `quarter_wave_thickness` line 82 | `*` to `+` in `T::TWO * T::TWO` | `2 + 2` and `2 * 2` are both exactly 4. |
| src/quarterwave.rs `v_coat_thicknesses` line 269 | `a > zero` to `a >= zero` (first clause) | `a == 0` is already an error through `a.abs() <= zero` on the next line of the condition. |
| src/quarterwave.rs `v_coat_thicknesses` line 269 | `a < zero` to `a <= zero` | `a == 0` is already an error through `a.abs() <= zero`. |

The other 27 mutants (`check_angle`, the `cielab` operators of lines 219, 220 and 222, `delta_e2000` lines 401, 403 and 420, `v_coat_thicknesses` lines 268 and 269 other than those above) are killed by the tests of this row, by reasoning from the code and not by a new cargo-mutants run.
