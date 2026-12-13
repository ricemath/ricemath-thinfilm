//! Boundary checks for the complex square root next to the scaling limit.

use ricemath_thinfilm::Complex;

#[test]
fn sqrt_next_to_the_scaling_limit_squares_back() {
    let edge = f64::MAX * 0.25;
    for y in [0.0, 1.0, edge * 0.5] {
        let z = Complex::new(edge, y).sqrt();
        assert!(z.re.is_finite() && z.im.is_finite() && z.re > 0.0);
        let back = z * z;
        assert!(((back.re - edge) / edge).abs() < 1e-15);
    }
}
