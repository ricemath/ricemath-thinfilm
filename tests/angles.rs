//! Tests of the Brewster angle, the critical angle and the angle of refraction: the replay of
//! every fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_thinfilm::angles::{brewster_angle, critical_angle, refraction_angle};
use ricemath_thinfilm::interface::interface_reflectance;
use ricemath_thinfilm::{Complex, Error, Float, Polarization};

fn replay_counts<T: Float>() -> [(usize, usize); 3] {
    let brewster = common::replay::<T, _>("brewster_angle", |_, a| brewster_angle(a[0], a[1]));
    let critical = common::replay::<T, _>("critical_angle", |_, a| critical_angle(a[0], a[1]));
    let refraction = common::replay::<T, _>("refraction_angle", |_, a| {
        refraction_angle(a[0], a[1], a[2])
    });
    [
        (brewster.rows, brewster.error_rows),
        (critical.rows, critical.error_rows),
        (refraction.rows, refraction.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_counts::<f64>(), [(16, 8), (17, 12), (43, 21)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_counts::<f32>(), [(16, 8), (17, 13), (43, 21)]);
}

/// `|got - want| <= k * eps` (absolute, not scaled by the magnitude).
fn within_eps<T: Float>(got: T, want: T, k: f64) -> bool {
    common::within((got - want).abs().to_f64(), k * common::eps::<T>())
}

/// Route P: the two Brewster angles of an interface are complementary.
#[test]
fn brewster_angles_sum_to_a_right_angle() {
    let pairs = [
        (1.0_f64, 1.5_f64),
        (1.5, 1.0),
        (1.0, 1.0),
        (2.4, 1.38),
        (4.15, 1.0),
    ];
    for (n1, n2) in pairs {
        let sum = brewster_angle(n1, n2).unwrap() + brewster_angle(n2, n1).unwrap();
        assert!(
            within_eps(sum, core::f64::consts::FRAC_PI_2, 4.0),
            "{n1} {n2}: {sum}"
        );
    }
    let pairs32 = [
        (1.0_f32, 1.5_f32),
        (1.5, 1.0),
        (1.0, 1.0),
        (2.4, 1.38),
        (4.15, 1.0),
    ];
    for (n1, n2) in pairs32 {
        let sum = brewster_angle(n1, n2).unwrap() + brewster_angle(n2, n1).unwrap();
        assert!(
            within_eps(sum, core::f32::consts::FRAC_PI_2, 4.0),
            "{n1} {n2}: {sum}"
        );
    }
}

/// Route P: a ray at the critical angle is refracted along the interface.
#[test]
fn refraction_at_the_critical_angle_is_a_right_angle() {
    let critical = critical_angle(1.5_f64, 1.0).unwrap();
    let refracted = refraction_angle(1.5_f64, 1.0, critical).unwrap();
    assert!((refracted - f64::PI * 0.5).abs() < 1e-7);
}

/// Route P: the p reflectance of air to glass is 0 at the Brewster angle.
#[test]
fn p_reflectance_is_zero_at_the_brewster_angle() {
    let theta = brewster_angle(1.0_f64, 1.5).unwrap();
    let xi = Float::sin(theta);
    let r = interface_reflectance(
        Polarization::P,
        Complex::new(1.0, 0.0),
        Complex::new(1.5, 0.0),
        xi,
    )
    .unwrap();
    assert!(r < 1e-28);
}

/// Route P: no critical angle into a denser medium, total reflection past it, and a bad angle.
#[test]
fn no_value_and_a_bad_angle() {
    assert!(matches!(
        critical_angle(1.0_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        refraction_angle(1.5_f64, 1.0, 1.2),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        refraction_angle(1.0_f64, 1.5, 1.6),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
}

/// Route P: an f32 result agrees with the f64 result.
#[test]
fn f32_agrees_with_f64() {
    let brewster64 = brewster_angle(1.0_f64, 1.5).unwrap();
    let brewster32 = brewster_angle(1.0_f32, 1.5).unwrap();
    assert!(Float::abs(f64::from(brewster32) / brewster64 - 1.0) < 1e-5);
    let critical64 = critical_angle(1.5_f64, 1.0).unwrap();
    let critical32 = critical_angle(1.5_f32, 1.0).unwrap();
    assert!(Float::abs(f64::from(critical32) / critical64 - 1.0) < 1e-5);
    let refraction64 = refraction_angle(1.0_f64, 1.5, 0.3).unwrap();
    let refraction32 = refraction_angle(1.0_f32, 1.5, 0.3).unwrap();
    assert!(Float::abs(f64::from(refraction32) / refraction64 - 1.0) < 1e-5);
}
