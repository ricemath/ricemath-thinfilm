//! Tests for the mutants of `src/quarterwave.rs` (`v_coat_thicknesses`) and `src/color.rs` listed in
//! `docs/mutants/6-quarterwave-color.md`: the equal-index shortcut must need all four indices
//! equal, and the `cielab` branch limit must keep `f` strictly growing in f32.

use ricemath_thinfilm::{Error, Float};
use ricemath_thinfilm::color::cielab;
use ricemath_thinfilm::quarterwave::v_coat_thicknesses;

fn no_value(r: Result<[f64; 2], Error>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

/// Ambient equal to the outer index, the other indices not equal: the shortcut must not run.
/// With `n0 = n1 = 1`, `ns = 4`: `m = 2`, `b = 1.38 - 2 < 0` and `c = 2 - 1 > 0` have
/// opposite signs, so there is no V-coat.
#[test]
fn v_coat_with_only_ambient_equal_to_outer_has_no_solution() {
    no_value(v_coat_thicknesses(1.0, 1.0, 1.38, 4.0, 550.0));
}

/// Outer, inner and substrate equal, ambient different: the shortcut must not run.
/// With `n0 = 1`, `n1 = n2 = ns = 2`: `m = sqrt 2`, `b = 2 - sqrt 2 > 0` and
/// `c = sqrt 2 - 2 < 0` have opposite signs, so there is no V-coat.
#[test]
fn v_coat_with_only_the_three_inner_indices_equal_has_no_solution() {
    no_value(v_coat_thicknesses(1.0, 2.0, 2.0, 2.0, 550.0));
}

/// Ambient equal to outer and inner equal to substrate, but the pairs differ: no shortcut.
/// With `n0 = n1 = 1`, `n2 = ns = 4`: `m = 2`, `b = 2 > 0`, `c = 1 > 0`, `a = 3 > 0` and
/// `e = 2 - 4 < 0` (opposite to `a`), so there is no V-coat.
#[test]
fn v_coat_with_two_equal_pairs_has_no_solution() {
    no_value(v_coat_thicknesses(1.0, 1.0, 4.0, 4.0, 550.0));
}

/// In f32, `X/Xn` exactly at the limit `(6/29)^3` and `Y/Yn` one step above it. `f` grows
/// strictly, so `a* = 500 (f(X/Xn) - f(Y/Yn))` must be negative. At the limit the module doc
/// selects the linear segment; the cube root there rounds to the same f32 as `f` one step above,
/// which would give `a* = 0`.
#[test]
fn cielab_a_star_is_negative_just_above_the_f32_limit() {
    let limit = <f32 as Float>::from_f64(216.0 / 24_389.0);
    let above = f32::from_bits(limit.to_bits() + 1);
    let lab = match cielab([limit, above, above], [1.0_f32, 1.0, 1.0]) {
        Ok(v) => v,
        Err(e) => panic!("cielab failed: {e:?}"),
    };
    assert!(lab[1] < 0.0, "a* = {}", lab[1]);
    assert_eq!(lab[2].to_bits(), 0.0_f32.to_bits(), "b* = {}", lab[2]);
}
