//! Checked uncertainty types, covariance propagation and the scalar optical API.
#[cfg(test)]
mod common;

use ricemath_thinfilm::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn measured_contract_and_display() -> Result<(), UncertainError> {
    let m = Measured::new(f64::NAN, 0.2)?;
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev().to_bits(), 0.2_f64.to_bits());
    for u in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, u),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    let exact = Measured::exact(2.0_f32);
    assert_eq!(exact.std_dev().to_bits(), 0.0_f32.to_bits());
    let result = Uncertain {
        value: 1.0,
        std_dev: 0.2,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "incident",
        }),
    };
    assert_eq!(
        result.to_string(),
        "1 +/- 0.2 (warning: near_limit: incident)"
    );
    Ok(())
}
