//! Film replay checks (routes O and X) and physical properties (route P).

#[cfg(test)]
mod common;

use ricemath_thinfilm::film::{
    film_reflectance, film_reflection, film_transmission, film_transmittance,
};
use ricemath_thinfilm::{
    Complex, Error, Float, Layer, Polarization, interface_reflectance, interface_transmittance,
};

fn replay<T: Float>(transmittance_rows: usize) {
    let r = common::replay::<T, _>("film_reflection", |v, a| {
        film_reflection(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            common::complex(&a[4..6]),
            a[6],
            a[7],
        )
        .map(|z| common::part(v, z))
    });
    assert_eq!((r.rows, r.error_rows), (473, 29));
    let r = common::replay::<T, _>("film_transmission", |v, a| {
        film_transmission(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            common::complex(&a[4..6]),
            a[6],
            a[7],
        )
        .map(|z| common::part(v, z))
    });
    assert_eq!((r.rows, r.error_rows), (425, 29));
    let r = common::replay::<T, _>("film_reflectance", |v, a| {
        film_reflectance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            common::complex(&a[4..6]),
            a[6],
            a[7],
        )
    });
    assert_eq!((r.rows, r.error_rows), (251, 29));
    let r = common::replay::<T, _>("film_transmittance", |v, a| {
        film_transmittance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            common::complex(&a[4..6]),
            a[6],
            a[7],
        )
    });
    assert_eq!((r.rows, r.error_rows), (transmittance_rows, 29));
}

#[test]
fn replay_f64() {
    replay::<f64>(227);
}

#[test]
fn replay_f32() {
    replay::<f32>(203);
}

#[test]
fn zero_thickness_is_bare_substrate() {
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0_f64, 0.3, 0.8, 1.3] {
            for substrate in [Complex::real(1.5), Complex::new(0.97, 1.87)] {
                let film = Layer::new(Complex::new(2.0, 0.2), 0.0);
                let xi = angle.sin();
                let r = film_reflectance(p, 1.0, film, substrate, 550.0, angle).unwrap();
                let t = film_transmittance(p, 1.0, film, substrate, 550.0, angle).unwrap();
                let bare_r = interface_reflectance(p, Complex::real(1.0), substrate, xi).unwrap();
                let bare_t = interface_transmittance(p, Complex::real(1.0), substrate, xi).unwrap();
                assert!((r / bare_r - 1.0).abs() < 1e-14);
                assert!((t / bare_t - 1.0).abs() < 1e-14);
            }
        }
    }
}

#[test]
fn lossless_film_conserves_energy() {
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0_f64, 0.3, 0.8, 1.3] {
            let film = Layer::new(Complex::real(2.0), 123.0);
            let r = film_reflectance(p, 1.0, film, Complex::real(1.5), 550.0, angle).unwrap();
            let t = film_transmittance(p, 1.0, film, Complex::real(1.5), 550.0, angle).unwrap();
            assert!((r + t - 1.0).abs() < 1e-14);
        }
    }
}

#[test]
fn quarter_and_half_wave_limits() {
    let n = libm::sqrt(1.5);
    for p in [Polarization::S, Polarization::P] {
        let quarter = Layer::new(Complex::real(n), 550.0 / (4.0 * n));
        let r = film_reflectance(p, 1.0, quarter, Complex::real(1.5), 550.0, 0.0).unwrap();
        assert!(r < 1e-28);
        let half = Layer::new(quarter.index, quarter.thickness * 2.0);
        let r = film_reflectance(p, 1.0, half, Complex::real(1.5), 550.0, 0.0).unwrap();
        let bare = interface_reflectance(p, Complex::real(1.0), Complex::real(1.5), 0.0).unwrap();
        assert!((r / bare - 1.0).abs() < 1e-14);
    }
}

#[test]
fn thick_gold_is_bulk_and_finite() {
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0_f64, 0.8, 1.3] {
            let gold = Complex::new(0.97, 1.87);
            let film = Layer::new(gold, 1e5);
            let r = film_reflectance(p, 1.0, film, Complex::real(1.5), 550.0, angle).unwrap();
            let bare = interface_reflectance(p, Complex::real(1.0), gold, angle.sin()).unwrap();
            assert!(r.is_finite() && (r / bare - 1.0).abs() < 1e-14);
            let t = film_transmittance(p, 1.0, film, Complex::real(1.5), 550.0, angle).unwrap();
            assert!(t.is_finite() && t.abs() < f64::MIN_POSITIVE);
        }
    }
}

#[test]
fn invalid_thickness_and_angle() {
    for (thickness, angle, name) in [(-1.0, 0.0, "film"), (1.0, 1.6, "angle")] {
        let film = Layer::new(Complex::real(1.5), thickness);
        let result = film_reflectance(Polarization::S, 1.0, film, Complex::real(1.5), 550.0, angle);
        assert!(matches!(result, Err(Error::InvalidInput { name: found, .. }) if found == name));
    }
}

#[test]
fn f32_agrees_with_f64() {
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0_f32, 0.5, 1.0] {
            let f32_film = Layer::new(Complex::new(2.0_f32, 0.25), 100.0);
            let f64_film = Layer::new(Complex::new(2.0_f64, 0.25), 100.0);
            let r32 = film_reflection(p, 1.0, f32_film, Complex::real(1.5), 550.0, angle).unwrap();
            let r64 = film_reflection(
                p,
                1.0,
                f64_film,
                Complex::real(1.5),
                550.0,
                f64::from(angle),
            )
            .unwrap();
            let t32 =
                film_transmission(p, 1.0, f32_film, Complex::real(1.5), 550.0, angle).unwrap();
            let t64 = film_transmission(
                p,
                1.0,
                f64_film,
                Complex::real(1.5),
                550.0,
                f64::from(angle),
            )
            .unwrap();
            for (small, large) in [
                (r32.re, r64.re),
                (r32.im, r64.im),
                (t32.re, t64.re),
                (t32.im, t64.im),
            ] {
                assert!((f64::from(small) / large - 1.0).abs() < 1e-5);
            }
            let r32 = film_reflectance(p, 1.0, f32_film, Complex::real(1.5), 550.0, angle).unwrap();
            let r64 = film_reflectance(
                p,
                1.0,
                f64_film,
                Complex::real(1.5),
                550.0,
                f64::from(angle),
            )
            .unwrap();
            let t32 =
                film_transmittance(p, 1.0, f32_film, Complex::real(1.5), 550.0, angle).unwrap();
            let t64 = film_transmittance(
                p,
                1.0,
                f64_film,
                Complex::real(1.5),
                550.0,
                f64::from(angle),
            )
            .unwrap();
            assert!((f64::from(r32) / r64 - 1.0).abs() < 1e-5);
            assert!((f64::from(t32) / t64 - 1.0).abs() < 1e-5);
        }
    }
}
