//! Tests for the mutants of `src/quarterwave.rs` (`v_coat_thicknesses`) listed in
//! `docs/mutants/6-quarterwave-color.md`: the equal-index shortcut must need all four indices equal.

use ricemath_thinfilm::Error;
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

#[test]
fn probe_f32_boundaries() {
    use ricemath_thinfilm::color::{cielab, xyz_from_cielab};
    let d3 = (216.0_f64 / 24_389.0) as f32;
    let cube = libm::cbrtf(d3);
    let lin = d3 * (841.0_f64 / 108.0) as f32 + (4.0_f64 / 29.0) as f32;
    println!("cielab f32: cbrt {:x} lin {:x}", cube.to_bits(), lin.to_bits());
    let e = (6.0_f64 / 29.0) as f32;
    let c1 = (3.0 * (6.0_f64 / 29.0) * (6.0 / 29.0)) as f32;
    println!("inv f32: cube {:x} lin {:x}", (e * e * e).to_bits(), (c1 * (e - (4.0_f64 / 29.0) as f32)).to_bits());
    let fy = (8.0_f32 + 16.0) / 116.0;
    println!("fy {:x} edge {:x}", fy.to_bits(), e.to_bits());
    println!("{:?}", cielab([d3, d3, d3], [1.0_f32, 1.0, 1.0]));
    println!("{:?}", xyz_from_cielab([8.0_f32, 0.0, 0.0], [1.0_f32, 1.0, 1.0]));
}
