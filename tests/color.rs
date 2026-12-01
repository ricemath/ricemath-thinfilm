//! Replay of the colour fixtures (routes O and X) and the route P properties.

#[cfg(test)]
mod common;

use ricemath_thinfilm::color::{chromaticity, cielab, tristimulus};
use ricemath_thinfilm::{Error, Float};

fn counts<T: Float>() -> [(usize, usize); 3] {
    let tri = common::replay::<T, _>("tristimulus", |v, a| {
        let [s, x, y, z] = common::quarters(a);
        tristimulus(s, x, y, z).map(|r| common::element(v, &r))
    });
    let chr = common::replay::<T, _>("chromaticity", |v, a| {
        chromaticity([a[0], a[1], a[2]]).map(|r| common::element(v, &r))
    });
    let lab = common::replay::<T, _>("cielab", |v, a| {
        cielab([a[0], a[1], a[2]], [a[3], a[4], a[5]]).map(|r| common::element(v, &r))
    });
    [
        (tri.rows, tri.error_rows),
        (chr.rows, chr.error_rows),
        (lab.rows, lab.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(counts::<f64>(), [(27, 6), (17, 5), (35, 8)]);
}

#[test]
fn replay_f32() {
    assert_eq!(counts::<f32>(), [(27, 6), (17, 5), (35, 8)]);
}

fn reflector_y<T: Float>(y_weights: &[f64]) {
    let y: Vec<T> = y_weights.iter().copied().map(T::from_f64).collect();
    let x: Vec<T> = y.iter().map(|&v| v + T::ONE).collect();
    let z: Vec<T> = y.iter().map(|&v| v * T::TWO).collect();
    let spectrum = vec![T::ONE; y.len()];
    let got = tristimulus(&spectrum, &x, &y, &z).unwrap();
    assert!(
        common::close(got[1], T::from_f64(100.0), 4.0),
        "Y={}",
        got[1].to_f64()
    );
}

/// Route P: a spectrum of 1 gives `Y = 100` within 4 eps, for made-up weights.
#[test]
fn spectrum_of_one_has_y_100() {
    for weights in [
        &[1.0_f64][..],
        &[0.2, 1.5, 3.0, 0.01],
        &[1e-20, 4.0, 1e20],
        &[1.0, -0.25, 0.5],
    ] {
        reflector_y::<f64>(weights);
        reflector_y::<f32>(weights);
    }
}

fn times_seven(values: &[f64]) -> Vec<f64> {
    values.iter().map(|v| v * 7.0).collect()
}

fn relative(before: f64, after: f64, tol: f64) -> bool {
    (before - after).abs() <= tol * before.abs().max(after.abs())
}

/// Route P: scaling every weight by 7 changes the tristimulus values by at most a relative 1e-14.
#[test]
fn scaling_weights_by_seven() {
    let cases: [(&[f64], &[f64], &[f64], &[f64]); 3] = [
        (&[0.5], &[1.5], &[2.5], &[0.5]),
        (
            &[0.5, 0.25, 1.0, 0.125],
            &[1.0, 2.0, 0.5, 4.0],
            &[0.5, 1.0, 2.0, 1.0],
            &[0.25, 0.5, 1.0, 2.0],
        ),
        (&[1e30, 1e-30], &[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]),
    ];
    for (spectrum, x, y, z) in cases {
        let before = tristimulus(spectrum, x, y, z).unwrap();
        let after =
            tristimulus(spectrum, &times_seven(x), &times_seven(y), &times_seven(z)).unwrap();
        for i in 0..3 {
            assert!(relative(before[i], after[i], 1e-14), "{i}");
        }
    }
}

fn x_plus_y<T: Float>(xyz: [T; 3]) {
    let [x, y] = chromaticity(xyz).unwrap();
    let (xf, yf) = (x.to_f64(), y.to_f64());
    assert!(xf >= 0.0 && yf >= 0.0, "{xf} {yf}");
    assert!(
        common::within(xf + yf - 1.0, 4.0 * common::eps::<T>()),
        "{xf}+{yf}"
    );
}

/// Route P: the white point is `[100, 0, 0]` within 1e-12, and `x + y <= 1` for 20 triples.
#[test]
fn white_point_and_chromaticity_bound() {
    for white in [
        [1.0_f64, 1.0, 1.0],
        [95.047, 100.0, 108.883],
        [96.42, 100.0, 82.51],
    ] {
        let lab = cielab(white, white).unwrap();
        assert!((lab[0] - 100.0).abs() <= 1e-12, "L={}", lab[0]);
        assert!(lab[1].abs() <= 1e-12 && lab[2].abs() <= 1e-12, "{lab:?}");
    }
    let black = cielab([0.0_f64, 0.0, 0.0], [95.047, 100.0, 108.883]).unwrap();
    assert!(common::close(black[0], 0.0, 0.0) && common::close(black[1], 0.0, 0.0));
    assert!(common::close(black[2], 0.0, 0.0));
    let dark = cielab([1e-30_f64, 1e-30, 1e-30], [95.047, 100.0, 108.883]).unwrap();
    assert!(dark[0] > 1e-30 && dark[0] < 1e-28, "L={}", dark[0]);
    let base: [[f64; 3]; 10] = [
        [0.0, 1.0, 0.0],
        [5.0, 0.0, 0.0],
        [0.0, 0.0, 5.0],
        [1e-30, 2e-30, 3e-30],
        [1e30, 1e30, 1e30],
        [2.0, 3.0, 0.0],
        [1e-8, 1e-8, 1e8],
        [1e8, 1e-8, 1e-8],
        [100.0, 0.0, 1e-6],
        [0.2, 0.3, 0.5],
    ];
    let mut n = 0_usize;
    for xyz in base {
        x_plus_y(xyz);
        x_plus_y::<f32>(xyz.map(Float::from_f64));
        let more = [xyz[0] + 1.0, xyz[1] + 2.0, xyz[2] + 0.5];
        x_plus_y(more);
        x_plus_y::<f32>(more.map(Float::from_f64));
        n += 2;
    }
    assert_eq!(n, 20);
}

fn input_name(err: Error) -> &'static str {
    match err {
        Error::InvalidInput { name, .. } => name,
        Error::NoValue { .. } => "NoValue",
        // `Error` is `non_exhaustive` outside this crate.
        _ => "other",
    }
}

/// Route P: unequal slices name the first difference; an empty spectrum names `spectrum`.
#[test]
fn invalid_slices_name_the_first_difference() {
    assert_eq!(
        input_name(tristimulus::<f64>(&[], &[1.0], &[1.0], &[1.0]).unwrap_err()),
        "spectrum"
    );
    assert_eq!(
        input_name(tristimulus::<f32>(&[], &[], &[], &[]).unwrap_err()),
        "spectrum"
    );
    assert_eq!(
        input_name(tristimulus(&[1.0_f64, 0.2], &[1.0], &[1.0, 1.0], &[1.0, 1.0]).unwrap_err()),
        "x_weights"
    );
    assert_eq!(
        input_name(tristimulus(&[1.0_f64, 0.2], &[1.0, 2.0], &[9.0], &[1.0, 1.0]).unwrap_err()),
        "y_weights"
    );
    assert_eq!(
        input_name(tristimulus(&[1.0_f64], &[1.0], &[1.0], &[1.0, 2.0]).unwrap_err()),
        "z_weights"
    );
    // `x_weights` is shorter, so it fails before the NaN in `y_weights`.
    assert_eq!(
        input_name(tristimulus(&[1.0_f64, 0.2], &[1.0], &[f64::NAN], &[]).unwrap_err()),
        "x_weights"
    );
    assert_eq!(
        input_name(tristimulus(&[1.0_f64], &[1.0], &[0.0], &[1.0]).unwrap_err()),
        "NoValue"
    );
    assert_eq!(
        input_name(chromaticity([0.0_f64, 0.0, 0.0]).unwrap_err()),
        "NoValue"
    );
    assert_eq!(
        input_name(cielab([-1.0_f64, 1.0, 1.0], [1.0, 1.0, 1.0]).unwrap_err()),
        "xyz"
    );
    assert_eq!(
        input_name(cielab([1.0_f64, 1.0, 1.0], [1.0, 0.0, 1.0]).unwrap_err()),
        "white"
    );
}

fn agrees(got: f32, expected: f64) {
    let g = f64::from(got);
    assert!(relative(g, expected, 1e-5), "{g:e} vs {expected:e}");
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5`.
#[test]
fn f32_agrees_with_f64() {
    let spectrum = [0.25_f64, 0.5, 0.75, 1.0];
    let x = [0.1_f64, 0.4, 0.2, 0.8];
    let y = [0.3_f64, 0.9, 0.2, 0.5];
    let z = [0.6_f64, 0.1, 0.4, 0.2];
    let xyz64 = tristimulus(&spectrum, &x, &y, &z).unwrap();
    let xyz32 = tristimulus::<f32>(
        &spectrum.map(Float::from_f64),
        &x.map(Float::from_f64),
        &y.map(Float::from_f64),
        &z.map(Float::from_f64),
    )
    .unwrap();
    for i in 0..3 {
        agrees(xyz32[i], xyz64[i]);
    }
    for xyz in [
        [41.24_f64, 21.26, 1.93],
        [0.0, 1.0, 0.0],
        [1e-20, 2e-20, 3e-20],
    ] {
        let c64 = chromaticity(xyz).unwrap();
        let c32 = chromaticity::<f32>(xyz.map(Float::from_f64)).unwrap();
        agrees(c32[0], c64[0]);
        agrees(c32[1], c64[1]);
    }
    let white = [95.047_f64, 100.0, 108.883];
    for xyz in [[20.0_f64, 30.0, 40.0], [0.5, 0.3, 0.1], white] {
        let lab64 = cielab(xyz, white).unwrap();
        let lab32 = cielab::<f32>(xyz.map(Float::from_f64), white.map(Float::from_f64)).unwrap();
        for i in 0..3 {
            agrees(lab32[i], lab64[i]);
        }
    }
}
