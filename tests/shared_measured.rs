//! The measured-value types are shared with ricemath-core: no conversion is needed.

use num_core::measured::Measured;
use ricemath_thinfilm::uncertain::{UncertainError, brewster_angle_u};

#[test]
fn shared_measured_goes_into_u_function() {
    let n1 = Measured::new(1.0_f64, 0.001).unwrap();
    let n2 = Measured::new(1.5_f64, 0.001).unwrap();
    let out = brewster_angle_u(n1, n2).unwrap();
    assert!(out.value > 0.9 && out.value < 1.0);
    assert!(out.std_dev > 0.0);
}

#[test]
fn shared_error_text_is_unchanged() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}

#[test]
fn from_fraction_has_no_uncertainty() {
    use ricemath_thinfilm::uncertain::Fraction;
    let f = Fraction::new(3, 2).unwrap();
    let m = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value().to_bits(), 1.5_f64.to_bits());
    assert_eq!(m.std_dev().to_bits(), 0.0_f64.to_bits());
}
