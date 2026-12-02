//! Film phase thickness, fringe wavelengths and thickness from two fringes.

use ricemath_thinfilm::film::{
    film_extremum_wavelength, film_phase_thickness, film_reflectance, film_thickness_from_fringes,
};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};

const F64: &str = include_str!("data/fringes.tsv");
const F32: &str = include_str!("data/fringes_f32.tsv");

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
            "film_extremum_wavelength" => film_extremum_wavelength(a[0], a[1], a[2], a[3], a[4]),
            "film_thickness_from_fringes" => {
                film_thickness_from_fringes(a[0], a[1], a[2], a[3], a[4])
            }
            "film_phase_thickness" => {
                let layer = Layer::new(Complex::new(a[1], a[2]), a[3]);
                film_phase_thickness(a[0], layer, a[4], a[5])
                    .map(|z| if c[1] == "im" { z.im } else { z.re })
            }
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
                if c[0] == "film_thickness_from_fringes" {
                    assert!((x - o).abs() <= 1e-9 * o.abs(), "fringe search {line}");
                }
            }
        } else if c[3] == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
        } else {
            match got {
                Err(Error::InvalidInput { .. }) => {}
                other => panic!("{line}: {other:?}"),
            }
        }
        count += 1;
    }
    count
}

#[test]
fn replay_f64() {
    assert!(replay::<f64>(F64, f64::EPSILON) >= 300);
}

#[test]
fn replay_f32() {
    assert!(replay::<f32>(F32, f64::from(f32::EPSILON)) >= 300);
}

#[test]
fn equal_wavelengths_name_the_second() {
    let e = film_thickness_from_fringes(1.0_f64, 1.5, 0.2, 500.0, 500.0).unwrap_err();
    assert!(
        matches!(
            e,
            Error::InvalidInput {
                name: "wavelength_2",
                ..
            }
        ),
        "{e:?}"
    );
}

#[test]
fn round_trip_zero_slope_and_phase() {
    let glass = Complex::real(1.5_f64);
    for (n, d, angle) in [
        (1.46_f64, 500.0_f64, 0.0_f64),
        (2.0, 2000.0, 0.5),
        (2.4, 100.0, 1.0),
    ] {
        for m in 1..=6 {
            let l1 = film_extremum_wavelength(1.0, n, d, angle, f64::from(m)).unwrap();
            let l2 = film_extremum_wavelength(1.0, n, d, angle, f64::from(m + 2)).unwrap();
            let back = film_thickness_from_fringes(1.0, n, angle, l1, l2).unwrap();
            assert!((back / d - 1.0).abs() < 1e-12, "{back} {d}");
            let film = Layer::new(Complex::real(n), d);
            let r = |l: f64| film_reflectance(Polarization::S, 1.0, film, glass, l, angle).unwrap();
            let h = 1e-4 * l1;
            let diff = r(l1 + h) - r(l1 - h);
            let curve = r(l1 + h) + r(l1 - h) - 2.0 * r(l1);
            assert!(diff.abs() <= 1e-2 * curve.abs() + 1e-14, "{diff} {curve}");
            let beta = film_phase_thickness(1.0, film, l1, angle).unwrap();
            let want = f64::from(m) * f64::PI / 2.0;
            assert!((beta.re - want).abs() < 1e-12 * want && beta.im.abs() < 1e-12);
        }
    }
}
