//! Tests of the ellipsometric angles and the pseudo dielectric function: the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_thinfilm::ellipsometry::{ellipsometric_angles, pseudo_dielectric};
use ricemath_thinfilm::interface::fresnel_reflection;
use ricemath_thinfilm::{Complex, Error, Float, Polarization};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("ellipsometric_angles", |v, a| {
        ellipsometric_angles(common::complex(&a[0..2]), common::complex(&a[2..4]))
            .map(|r| common::element(v, &r))
    });
    assert_eq!((r.rows, r.error_rows), (30, 6));
    let r = common::replay::<f64, _>("pseudo_dielectric", |v, a| {
        pseudo_dielectric(
            common::complex(&a[0..2]),
            common::complex(&a[2..4]),
            a[4],
            a[5],
        )
        .map(|z| common::part(v, z))
    });
    assert_eq!((r.rows, r.error_rows), (55, 7));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("ellipsometric_angles", |v, a| {
        ellipsometric_angles(common::complex(&a[0..2]), common::complex(&a[2..4]))
            .map(|r| common::element(v, &r))
    });
    assert_eq!((r.rows, r.error_rows), (30, 8));
    let r = common::replay::<f32, _>("pseudo_dielectric", |v, a| {
        pseudo_dielectric(
            common::complex(&a[0..2]),
            common::complex(&a[2..4]),
            a[4],
            a[5],
        )
        .map(|z| common::part(v, z))
    });
    assert_eq!((r.rows, r.error_rows), (55, 7));
}

/// Route P: `r_p = r_s` gives `psi = pi/4` and `delta = 0`.
#[test]
fn equal_coefficients_give_psi_of_pi_over_4_and_delta_0() {
    let samples = [
        Complex::new(0.5_f64, -0.25),
        Complex::new(-0.5, 0.25),
        Complex::new(0.0, 0.75),
        Complex::new(-1.0, 0.0),
        Complex::new(2.0, -1.0),
    ];
    for coefficient in samples {
        let [psi, delta] = ellipsometric_angles(coefficient, coefficient).unwrap();
        assert!(
            (psi - core::f64::consts::FRAC_PI_4).abs() <= 1e-15,
            "{coefficient:?} psi {psi}"
        );
        assert!(delta.abs() <= 1e-15, "{coefficient:?} delta {delta}");
    }
}

/// Route P: one complex factor on both coefficients changes `psi` and `delta` by at most `1e-14`.
#[test]
fn a_common_complex_factor_leaves_the_angles_unchanged() {
    let r_p = Complex::new(0.25_f64, -0.5);
    let r_s = Complex::new(-0.75, 0.25);
    let [psi, delta] = ellipsometric_angles(r_p, r_s).unwrap();
    for factor in [
        Complex::new(2.0_f64, 0.0),
        Complex::new(0.5, -0.5),
        Complex::new(-1.25, 0.75),
        Complex::new(0.0, 3.0),
    ] {
        let [scaled_psi, scaled_delta] = ellipsometric_angles(r_p * factor, r_s * factor).unwrap();
        assert!((scaled_psi - psi).abs() <= 1e-14, "{factor:?} psi");
        assert!((scaled_delta - delta).abs() <= 1e-14, "{factor:?} delta");
    }
}

/// `|got - want| / |want|` for a complex value.
fn relative_difference(got: Complex<f64>, want: Complex<f64>) -> f64 {
    (got.re - want.re).hypot(got.im - want.im) / want.re.hypot(want.im)
}

/// Route P: the coefficients of a bare substrate give `pseudo_dielectric` = `N^2`.
#[test]
fn bare_substrate_pseudo_dielectric_is_n_squared() {
    let air = Complex::new(1.0_f64, 0.0);
    // Silicon, glass and gold, each at three angles of incidence.
    let substrates = [
        Complex::new(4.15_f64, 0.044),
        Complex::new(1.5, 0.0),
        Complex::new(0.97, 1.87),
    ];
    let angles = [
        core::f64::consts::FRAC_PI_6,
        core::f64::consts::FRAC_PI_4,
        core::f64::consts::FRAC_PI_3,
    ];
    for substrate in substrates {
        let want = substrate * substrate;
        for angle in angles {
            let xi = angle.sin();
            let r_s = fresnel_reflection(Polarization::S, air, substrate, xi).unwrap();
            let r_p = fresnel_reflection(Polarization::P, air, substrate, xi).unwrap();
            let eps = pseudo_dielectric(r_p, r_s, air.re, angle).unwrap();
            let relative = relative_difference(eps, want);
            assert!(
                relative <= 1e-12,
                "{substrate:?} angle {angle}: relative {relative:e}, eps {eps:?}, N^2 {want:?}"
            );
        }
    }
}

/// Route P: `r_p = 0` has no angles, and `angle = 0` is not a valid incidence angle.
#[test]
fn zero_reflection_and_a_zero_angle() {
    assert!(matches!(
        ellipsometric_angles(Complex::new(0.0_f64, 0.0), Complex::new(0.5, 0.25)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pseudo_dielectric(
            Complex::new(0.25_f64, 0.0),
            Complex::new(-0.5, 0.25),
            1.0,
            0.0,
        ),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
}

/// Route P: an `f32` result agrees with the `f64` result within a relative `1e-5`.
#[test]
fn f32_agrees_with_f64() {
    let angles64 =
        ellipsometric_angles(Complex::new(0.25_f64, 0.5), Complex::new(-0.75, 0.25)).unwrap();
    let angles32 =
        ellipsometric_angles(Complex::new(0.25_f32, 0.5), Complex::new(-0.75, 0.25)).unwrap();
    for (got, want) in angles32.into_iter().zip(angles64) {
        assert!(Float::abs(f64::from(got) / want - 1.0) < 1e-5);
    }
    let eps64 = pseudo_dielectric(
        Complex::new(0.25_f64, 0.5),
        Complex::new(-0.75, 0.25),
        1.5,
        0.5,
    )
    .unwrap();
    let eps32 = pseudo_dielectric(
        Complex::new(0.25_f32, 0.5),
        Complex::new(-0.75, 0.25),
        1.5,
        0.5,
    )
    .unwrap();
    assert!(Float::abs(f64::from(eps32.re) / eps64.re - 1.0) < 1e-5);
    assert!(Float::abs(f64::from(eps32.im) / eps64.im - 1.0) < 1e-5);
}
