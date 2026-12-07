//! Bit tests for the branch choice of `critical_angle` (src/angles.rs) and the scale boundary
//! of `Complex::sqrt` (src/complex.rs).
use ricemath_thinfilm::{Complex, critical_angle};

/// A 3-4-5 triangle: `transmitted / incident = 4/5`, so the exact critical angle is
/// `asin(4/5) = atan(4/3)`, and the gap `sqrt(incident^2 - transmitted^2)` is exact
/// (`3/5 * incident`). The direct branch gives the correctly rounded f32 angle; the
/// ratio branch rounds `4/5` first and is one unit in the last place off for these inputs.
#[test]
fn critical_angle_of_a_three_four_five_triangle_is_correctly_rounded_in_f32() {
    // f64 atan2 of exact small integers, rounded once to f32, is the reference.
    let expected = 4.0_f64.atan2(3.0) as f32;
    for (incident, transmitted) in [(2.5_f32, 2.0_f32), (3.75, 3.0), (5.0, 4.0), (7.5, 6.0), (10.0, 8.0)] {
        let theta = critical_angle(incident, transmitted).unwrap();
        assert_eq!(
            theta.to_bits(),
            expected.to_bits(),
            "critical_angle({incident}, {transmitted}) = {theta}, expected {expected}"
        );
    }
}

/// The same triangle in f64: the result is the f64 value of `atan(4/3)`.
#[test]
fn critical_angle_of_a_three_four_five_triangle_in_f64() {
    let expected = 4.0_f64.atan2(3.0);
    let theta = critical_angle(5.0_f64, 4.0).unwrap();
    assert_eq!(theta.to_bits(), expected.to_bits());
}

/// At the scale boundary `|re| = MAX / 4` the result is exact powers of two away from the
/// unscaled one; the root of `MAX / 4` (a component exactly at the limit) is finite and its
/// square is `MAX / 4` within rounding.
#[test]
fn sqrt_at_the_scale_boundary_is_finite_and_principal() {
    let q = f64::MAX * 0.25;
    for (x, y) in [(q, 0.0), (-q, 0.0), (q, q), (-q, -q), (0.0, q)] {
        let z = Complex::new(x, y).sqrt();
        assert!(z.re.is_finite() && z.im.is_finite(), "sqrt({x}, {y}) = {z:?}");
        assert!(z.re >= 0.0);
        let sq = z * z;
        assert!((sq.re - x).abs() <= 4.0 * f64::EPSILON * q, "re of square of sqrt({x}, {y})");
        assert!((sq.im - y).abs() <= 4.0 * f64::EPSILON * q, "im of square of sqrt({x}, {y})");
    }
}
