//! Boundary tests for the complex square root at the scaling limit.

use ricemath_thinfilm::Complex;

#[test]
fn sqrt_at_the_scaling_limit_is_exact() {
    let edge = f64::MAX * 0.25;
    let z = Complex::new(edge, 0.0).sqrt();
    assert_eq!(z.re.to_bits(), libm::sqrt(edge).to_bits());
    assert_eq!(z.im, 0.0);
    let w = Complex::new(-edge, 0.0).sqrt();
    assert_eq!(w.re, 0.0);
    assert_eq!(w.im.to_bits(), libm::sqrt(edge).to_bits());
    let v = Complex::new(0.0, edge).sqrt();
    assert_eq!(v.re.to_bits(), v.im.to_bits());
    assert!(v.re.is_finite() && v.re > 0.0);
}
