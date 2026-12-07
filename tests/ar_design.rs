//! Tests of the antireflection design functions: the replay of every data row with the routes O
//! and X, and the route P properties of a quarter-wave AR film and a two-layer V-coat.

#[cfg(test)]
mod common;

use ricemath_thinfilm::film::film_reflectance;
use ricemath_thinfilm::quarterwave::{
    ideal_ar_index, quarter_wave_ar_reflectance, quarter_wave_thickness, v_coat_thicknesses,
};
use ricemath_thinfilm::stack::stack_reflectance;
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};

const F64_ROWS: &str = include_str!("data/ar_design.tsv");
const F32_ROWS: &str = include_str!("data/ar_design_f32.tsv");

/// Call the function of a row; `variant` picks the element of the V-coat result.
fn call<T: Float>(function: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "ideal_ar_index" => ideal_ar_index(a[0], a[1]),
        "quarter_wave_ar_reflectance" => quarter_wave_ar_reflectance(a[0], a[1], a[2]),
        "v_coat_thicknesses" => v_coat_thicknesses(a[0], a[1], a[2], a[3], a[4])
            .map(|d| d[usize::from(variant == "inner")]),
        other => panic!("unknown function {other}"),
    }
}

fn number(text: &str) -> f64 {
    text.parse().unwrap()
}

/// Replay each row; return the number of value rows and of error rows.
fn replay<T: Float>(data: &str, eps: f64) -> (usize, usize) {
    let (mut values, mut errors) = (0, 0);
    let rows = data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"));
    for line in rows {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "{line}");
        let a: Vec<T> = c[2].split(';').map(|t| T::from_f64(number(t))).collect();
        let got = call(c[0], c[1], &a);
        if c[3] == "-" {
            let y = got.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o = number(c[4]);
            let bound = number(c[7]) * eps * number(c[6]);
            assert!((y - o).abs() <= bound, "route O {line}: {y}");
            if c[8] != "-" {
                let x = number(c[8]);
                assert!(
                    (y - x).abs() <= bound + (x - o).abs(),
                    "route X {line}: {y}"
                );
            }
            values += 1;
        } else {
            match (got, c[3].strip_prefix("InvalidInput:")) {
                (Err(Error::InvalidInput { name, .. }), Some(want)) => {
                    assert_eq!(name, want, "{line}");
                }
                (Err(Error::NoValue { .. }), None) => assert_eq!(c[3], "NoValue", "{line}"),
                (other, _) => panic!("{line}: {:?}", other.map(Float::to_f64)),
            }
            errors += 1;
        }
    }
    (values, errors)
}

#[test]
fn replay_f64() {
    let (values, errors) = replay::<f64>(F64_ROWS, f64::EPSILON);
    assert!(values >= 50 && errors >= 20, "{values} {errors}");
}

#[test]
fn replay_f32() {
    let (values, errors) = replay::<f32>(F32_ROWS, f64::from(f32::EPSILON));
    assert!(values >= 50 && errors >= 20, "{values} {errors}");
}

fn layer(index: f64, thickness: f64) -> Layer<f64> {
    Layer::new(Complex::new(index, 0.0), thickness)
}

/// Route P: the V-coat has zero reflectance at its design wavelength.
#[test]
fn v_coat_stack_reflects_nothing() {
    let cases = [
        (1.0, 2.2, 1.38, 4.0),
        (1.0, 2.4, 1.46, 4.0),
        (1.0, 2.35, 1.7, 4.0),
        (1.0, 1.38, 1.2, 1.52),
        (1.0, 1.25, 2.5, 4.0), // both phases are pi / 2
    ];
    for (n0, n1, n2, ns) in cases {
        let [d1, d2] = v_coat_thicknesses(n0, n1, n2, ns, 550.0).unwrap();
        assert!(d1 > 0.0 && d1 <= 550.0 / (4.0 * n1) * (1.0 + 1e-12), "{d1}");
        assert!(d2 > 0.0 && d2 <= 550.0 / (4.0 * n2) * (1.0 + 1e-12), "{d2}");
        let layers = [layer(n1, d1), layer(n2, d2)];
        for p in [Polarization::S, Polarization::P] {
            let substrate = Complex::new(ns, 0.0);
            let r = stack_reflectance(p, n0, &layers, substrate, 550.0, 0.0).unwrap();
            assert!(r < 1e-12, "{n0} {n1} {n2} {ns}: {r}");
        }
    }
}

/// Route P: no zero with both phases in `(0, pi / 2]` is `Error::NoValue`.
#[test]
fn v_coat_without_a_solution_in_range() {
    // Low index outside, high inside on glass: the two tangents have opposite signs.
    // Equal ambient and substrate and an ideal single layer: one phase would be 0.
    for (n0, n1, n2, ns) in [
        (1.0, 1.38, 2.1, 1.52),
        (1.5, 2.0, 1.2, 1.5),
        (1.0, 2.0, 1.38, 4.0),
        (1.0, 2.2, 2.0, 4.0),
    ] {
        let got = v_coat_thicknesses(n0, n1, n2, ns, 550.0);
        assert!(matches!(got, Err(Error::NoValue { .. })), "{got:?}");
    }
}

/// Route P: with the ideal film index the AR reflectance is 0 within the bound, and the value
/// equals the reflectance of the quarter-wave film.
#[test]
fn quarter_wave_film_matches_film_reflectance() {
    for (n0, ns) in [(1.0_f64, 1.52), (1.0, 4.15), (1.333, 4.0)] {
        let ideal = ideal_ar_index(n0, ns).unwrap();
        let zero = quarter_wave_ar_reflectance(n0, ideal, ns).unwrap();
        assert!(zero <= 16.0 * f64::EPSILON * f64::EPSILON, "{zero}");
        for n1 in [ideal, 1.38, 2.0] {
            let d = quarter_wave_thickness(n1, 550.0, 0.0).unwrap();
            let want = quarter_wave_ar_reflectance(n0, n1, ns).unwrap();
            let substrate = Complex::new(ns, 0.0);
            let got =
                film_reflectance(Polarization::S, n0, layer(n1, d), substrate, 550.0, 0.0).unwrap();
            assert!((got - want).abs() < 1e-14, "{n0} {n1} {ns}: {got} {want}");
        }
    }
}

/// Route P: huge and tiny indices do not overflow.
#[test]
fn extreme_indices_stay_finite() {
    let r = quarter_wave_ar_reflectance(1e30_f32, 1.0, 1e30).unwrap();
    assert!((r - 1.0).abs() < 1e-6, "{r}");
    let n = ideal_ar_index(1e300_f64, 1e300).unwrap();
    assert!((n / 1e300 - 1.0).abs() < 1e-14, "{n}");
}
