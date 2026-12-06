//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and edge
//! tests of the statements of docs/sverif/dod.md. Expected values are closed forms or the
//! generated file; no reference value is typed here.

#[cfg(test)]
mod common;

use ricemath_thinfilm::angles::{brewster_angle, critical_angle, refraction_angle};
use ricemath_thinfilm::film::{film_reflectance, film_transmittance};
use ricemath_thinfilm::interface::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
};
use ricemath_thinfilm::quarterwave::bragg_bandwidth;
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};
use std::fs;

fn fresh<T: Float>() -> usize {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).unwrap();
    let mut n = 0;
    let mut bad = Vec::new();
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 5, "malformed fresh row: {l}");
        if f[4]
            != if T::MANTISSA_DIGITS == 53 {
                "f64"
            } else {
                "f32"
            }
        {
            continue;
        }
        let a = common::args::<T>(f[2]);
        let c = common::complex::<T>;
        let lay = common::layer::<T>;
        let r = match f[0] {
            "fresnel_reflection" => {
                fresnel_reflection(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
                    .map(|z| common::part(f[1], z))
            }
            "fresnel_transmission" => {
                fresnel_transmission(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
                    .map(|z| common::part(f[1], z))
            }
            "interface_reflectance" => {
                interface_reflectance(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
            }
            "interface_transmittance" => {
                interface_transmittance(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
            }
            "film_reflectance" => film_reflectance(
                common::pol(f[1]),
                a[0],
                lay(&a[1..4]),
                c(&a[4..6]),
                a[6],
                a[7],
            ),
            "film_transmittance" => film_transmittance(
                common::pol(f[1]),
                a[0],
                lay(&a[1..4]),
                c(&a[4..6]),
                a[6],
                a[7],
            ),
            "brewster_angle" => brewster_angle(a[0], a[1]),
            "critical_angle" => critical_angle(a[0], a[1]),
            "refraction_angle" => refraction_angle(a[0], a[1], a[2]),
            "bragg_bandwidth" => bragg_bandwidth(a[0], a[1]),
            name => panic!("unhandled fresh-point function: {name}"),
        };
        if f[3] == "NoValue" {
            assert!(matches!(r, Err(Error::NoValue { .. })), "{l}: {r:?}");
            n += 1;
            continue;
        }
        let o = common::num(f[3]);
        let y = r.map_or(f64::NAN, Float::to_f64);
        // Route tolerance of the fixtures at a small k: 256 eps of the larger of |o| and 1.
        if !common::within((y - o).abs(), 256.0 * common::eps::<T>() * o.abs().max(1.0)) {
            bad.push(format!("{} {} {}: {y} vs {o}", f[0], f[1], f[2]));
        }
        n += 1;
    }
    assert!(bad.is_empty(), "failed rows: {bad:?}");
    n
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() > 0);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() > 0);
}

#[test]
fn brewster_equal_media_is_quarter_pi() {
    let a = brewster_angle(1.3_f64, 1.3).unwrap();
    assert!((a - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
}

#[test]
fn critical_angle_no_value_when_not_denser_to_rarer() {
    assert!(matches!(
        critical_angle(1.0_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        critical_angle(1.5_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    let a = critical_angle(1.5_f64, 1.0).unwrap();
    assert!((a - (1.0_f64 / 1.5).asin()).abs() < 1e-15);
}

#[test]
fn refraction_beyond_critical_is_no_value_and_right_angle_is_invalid() {
    assert!(matches!(
        refraction_angle(1.5_f64, 1.0, 0.8),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        refraction_angle(1.0_f64, 1.5, core::f64::consts::FRAC_PI_2),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(
        refraction_angle(1.0_f64, 1.5, 0.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn normal_incidence_reflectance_closed_form() {
    let (n1, n2) = (1.0_f64, 1.52_f64);
    let want = ((n1 - n2) / (n1 + n2)).powi(2);
    for p in [Polarization::S, Polarization::P] {
        let r =
            interface_reflectance(p, Complex::new(n1, 0.0), Complex::new(n2, 0.0), 0.0).unwrap();
        assert!((r - want).abs() < 1e-15, "{p:?}");
    }
}

#[test]
fn lossless_interface_conserves_energy() {
    for p in [Polarization::S, Polarization::P] {
        let (a, b) = (Complex::new(1.0_f64, 0.0), Complex::new(1.7, 0.0));
        let r = interface_reflectance(p, a, b, 0.9).unwrap();
        let t = interface_transmittance(p, a, b, 0.9).unwrap();
        assert!((r + t - 1.0).abs() < 1e-14);
    }
}

#[test]
fn zero_thickness_film_is_the_bare_interface() {
    let film = Layer::new(Complex::new(1.38_f64, 0.0), 0.0);
    let sub = Complex::new(1.52, 0.0);
    for p in [Polarization::S, Polarization::P] {
        let f = film_reflectance(p, 1.0, film, sub, 550.0, 0.5).unwrap();
        let i = interface_reflectance(p, Complex::new(1.0, 0.0), sub, 0.5_f64.sin()).unwrap();
        assert!((f - i).abs() < 1e-14, "{p:?} film {f} interface {i}");
    }
}

#[test]
fn film_rejects_negative_thickness_and_zero_wavelength() {
    let sub = Complex::new(1.52_f64, 0.0);
    let neg = Layer::new(Complex::new(1.38, 0.0), -1.0);
    let ok = Layer::new(Complex::new(1.38, 0.0), 100.0);
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, neg, sub, 550.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, ok, sub, 0.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, ok, sub, f64::NAN, 0.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn bragg_bandwidth_equal_indices_is_zero() {
    assert_eq!(
        bragg_bandwidth(1.7_f64, 1.7).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}
