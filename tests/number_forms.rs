//! Exact number forms preserve their plain functions and reject invalid inputs.

#[cfg(test)]
mod common;

use ricemath_thinfilm::{
    ExactNumber, Fraction, brewster_angle, brewster_angle_ratio, cascade_reflectance, cascade_reflectance_ratio,
    cascade_transmittance, cascade_transmittance_ratio, quarter_wave_ar_reflectance_ratio,
};

#[test]
fn integer_widths_and_fraction_inputs_agree() {
    // Given all supported integer types, their ratio forms preserve the plain result bits.
    let expected = brewster_angle(1.0_f64, 2.0).unwrap().to_bits();
    assert_eq!(
        brewster_angle_ratio(1_i32, 2_u32).unwrap().to_bits(),
        expected
    );
    assert_eq!(
        brewster_angle_ratio(1_i64, 2_u64).unwrap().to_bits(),
        expected
    );
    let one = Fraction::from_int(1);
    assert_eq!(
        brewster_angle_ratio(one, (2, 1)).unwrap().to_bits(),
        expected
    );
}

#[test]
fn exact_cascades_agree_away_from_zero_internal_transmittance() {
    // Given nonzero round trips, exact arithmetic agrees with the existing floating formulas.
    let reflection =
        cascade_reflectance_ratio((1, 4), (1, 2), (1, 4), (1, 2), (1, 4), (1, 2)).unwrap();
    let transmission = cascade_transmittance_ratio((1, 2), (1, 4), (1, 4), (1, 2), (1, 2)).unwrap();
    let expected_reflection = cascade_reflectance(0.25_f64, 0.5, 0.25, 0.5, 0.25, 0.5).unwrap();
    let expected_transmission = cascade_transmittance(0.5_f64, 0.25, 0.25, 0.5, 0.5).unwrap();
    assert!((reflection.to_float::<f64>().unwrap() - expected_reflection).abs() < 1e-14);
    assert!((transmission.to_float::<f64>().unwrap() - expected_transmission).abs() < 1e-14);
    // An antireflection match is exactly zero, rather than a rounded residual.
    assert_eq!(
        quarter_wave_ar_reflectance_ratio(1_i32, 2_i64, 4_u64).unwrap(),
        Fraction::from_int(0)
    );
}

#[test]
fn invalid_exact_inputs_and_plain_domain_errors_are_rejected() {
    // Given invalid ratios or optical domains, generated forms return an error.
    assert!(brewster_angle_ratio((1, 0), 2_i32).is_err());
    assert!(brewster_angle_ratio(9_007_199_254_740_993_i64, 2_i32).is_err());
    assert!(brewster_angle_ratio(-1_i32, 2_i32).is_err());
    assert!(cascade_transmittance_ratio(1_i32, 1_i32, 1_i32, 1_i32, 1_i32).is_err());
    assert!(quarter_wave_ar_reflectance_ratio(u64::MAX, u64::MAX, u64::MAX).is_err());
}
