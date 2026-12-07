//! Total internal reflection phases and evanescent depth.

#[cfg(test)]
mod common;

use ricemath_thinfilm::angles::{penetration_depth, tir_phase_difference, tir_phase_shifts};
use ricemath_thinfilm::interface::fresnel_reflection;
use ricemath_thinfilm::{Complex, Error, Float, Polarization};

const F64: &str = include_str!("data/tir.tsv");
const F32: &str = include_str!("data/tir_f32.tsv");

fn number(s: &str) -> f64 {
    s.parse().unwrap()
}
fn replay<T: Float>(data: &str, eps: f64) -> usize {
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "{line}");
        let a: Vec<T> = c[2].split(';').map(|v| T::from_f64(number(v))).collect();
        let got: Result<T, Error> = match c[0] {
            "tir_phase_shifts" => {
                tir_phase_shifts(a[0], a[1], a[2]).map(|v| if c[1] == "p" { v[1] } else { v[0] })
            }
            "tir_phase_difference" => tir_phase_difference(a[0], a[1], a[2]),
            "penetration_depth" => penetration_depth(a[0], a[1], a[2], a[3]),
            _ => panic!("unknown function {}", c[0]),
        };
        if c[3] == "-" {
            let y = got.unwrap().to_f64();
            let o = number(c[4]);
            let bound = number(c[7]) * eps * number(c[6]);
            assert!((y - o).abs() <= bound, "route O {line}: {y}");
            if c[8] != "-" {
                let x = number(c[8]);
                assert!((y - x).abs() <= bound + (x - o).abs(), "route X {line}");
            }
        } else if c[3] == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { .. })),
                "{line}: {got:?}"
            );
        }
        count += 1;
    }
    count
}
#[test]
fn replay_f64() {
    assert!(replay::<f64>(F64, f64::EPSILON) >= 20);
}
#[test]
fn replay_f32() {
    assert!(replay::<f32>(F32, f64::from(f32::EPSILON)) >= 20);
}
#[test]
fn phases_match_fresnel_and_rhomb_case() {
    for (n1, n2, a) in [(1.5_f64, 1.0, 1.0), (2.4, 1.46, 1.1), (4.0, 1.5, 0.8)] {
        let got = tir_phase_shifts(n1, n2, a).unwrap();
        let xi = n1 * Float::sin(a);
        for (i, p) in [Polarization::S, Polarization::P].into_iter().enumerate() {
            let r =
                fresnel_reflection(p, Complex::new(n1, 0.0), Complex::new(n2, 0.0), xi).unwrap();
            let phase = Float::atan2(r.im, r.re);
            let diff = (got[i] - phase).abs();
            assert!(diff < 1e-12, "{diff}");
        }
    }
    let [s, p] = tir_phase_shifts(1.51_f64, 1.0, 54.6_f64.to_radians()).unwrap();
    assert!(((p - s).abs() - f64::PI / 4.0).abs() < 0.03, "{}", p - s);
}
#[test]
fn difference_limits_and_f32_agrees() {
    let n1 = 1.5_f64;
    let n2 = 1.0_f64;
    let critical = Float::asin(n2 / n1);
    let low = tir_phase_difference(n1, n2, critical + 1e-7).unwrap();
    let high = tir_phase_difference(n1, n2, core::f64::consts::FRAC_PI_2 - 1e-7).unwrap();
    assert!(low.abs() < 0.01 && high.abs() < 0.01, "{low} {high}");
    let a = 1.0_f64;
    let d64 = penetration_depth(n1, n2, a, 550.0).unwrap();
    let d32 = penetration_depth(1.5_f32, 1.0, 1.0, 550.0).unwrap();
    assert!((f64::from(d32) / d64 - 1.0).abs() < 1e-5);
}
