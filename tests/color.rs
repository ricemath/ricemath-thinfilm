//! Tests of the colour functions: replay of every fixture row (routes O and X) and the route P
//! properties of the tristimulus values, the chromaticity and CIELAB.

#[cfg(test)]
mod common;

use ricemath_thinfilm::color::{chromaticity, cielab, tristimulus};
use ricemath_thinfilm::{Error, Float};

fn replay_tristimulus<T: Float>() -> common::Report {
    common::replay::<T, _>("tristimulus", |v, a| {
        let [s, x, y, z] = common::quarters(a);
        tristimulus(s, x, y, z).map(|r| common::element(v, &r))
    })
}

fn replay_chromaticity<T: Float>() -> common::Report {
    common::replay::<T, _>("chromaticity", |v, a| {
        chromaticity([a[0], a[1], a[2]]).map(|r| common::element(v, &r))
    })
}

fn replay_cielab<T: Float>() -> common::Report {
    common::replay::<T, _>("cielab", |v, a| {
        cielab([a[0], a[1], a[2]], [a[3], a[4], a[5]]).map(|r| common::element(v, &r))
    })
}

#[test]
fn replay_f64() {
    let r = replay_tristimulus::<f64>();
    assert_eq!((r.rows, r.error_rows), (27, 6));
    let r = replay_chromaticity::<f64>();
    assert_eq!((r.rows, r.error_rows), (17, 5));
    let r = replay_cielab::<f64>();
    assert_eq!((r.rows, r.error_rows), (35, 8));
}

#[test]
fn replay_f32() {
    let r = replay_tristimulus::<f32>();
    assert_eq!((r.rows, r.error_rows), (27, 6));
    let r = replay_chromaticity::<f32>();
    assert_eq!((r.rows, r.error_rows), (17, 5));
    let r = replay_cielab::<f32>();
    assert_eq!((r.rows, r.error_rows), (35, 8));
}

fn reflector_y<T: Float>(y_weights: &[f64]) {
    let n = y_weights.len();
    let spectrum = vec![T::ONE; n];
    let y: Vec<T> = y_weights.iter().copied().map(T::from_f64).collect();
    let x: Vec<T> = y.iter().map(|&v| v + T::ONE).collect();
    let z: Vec<T> = y.iter().map(|&v| v * T::TWO + T::HALF).collect();
    let got = tristimulus(&spectrum, &x, &y, &z).unwrap();
    assert!(
        common::close(got[1], T::from_f64(100.0), 4.0),
        "Y={:?} weights={y_weights:?}",
        got[1]
    );
}

/// Route P: a spectrum of 1 gives `Y = 100` within 4 eps, for made-up weights.
#[test]
fn perfect_reflector_has_y_100() {
    let sets: &[&[f64]] = &[
        &[1.0],
        &[0.2, 1.5, 3.0, 0.01],
        &[1e-20, 4.0, 1e20],
        &[1.0, -0.25, 0.5],
        &[7.0, 7.0, 7.0, 7.0],
        &[0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1],
        &[3.0],
        &[1e-6, 2.0, 8.0, 0.5, 0.25],
    ];
    for weights in sets {
        reflector_y::<f64>(weights);
        reflector_y::<f32>(weights);
    }
}

fn scaled_by_seven(values: &[f64]) -> Vec<f64> {
    values.iter().map(|v| v * 7.0).collect()
}

fn relative_change(before: f64, after: f64) -> bool {
    let scale = before.abs().max(after.abs());
    (before - after).abs() <= 1e-14 * scale
}

/// Route P: scaling every weight by 7 changes the tristimulus values by at most a relative 1e-14.
#[test]
fn scaling_weights_by_seven_changes_tristimulus_by_at_most_1e_14() {
    let cases: &[(&[f64], &[f64], &[f64], &[f64])] = &[
        (&[0.5], &[1.5], &[2.5], &[0.5]),
        (
            &[0.5, 0.25, 1.0, 0.125],
            &[1.0, 2.0, 0.5, 4.0],
            &[0.5, 1.0, 2.0, 1.0],
            &[0.25, 0.5, 1.0, 2.0],
        ),
        (
            &[0.2, 0.9, 0.4, 1.0],
            &[0.1, 0.4, 1.1, 0.2],
            &[0.3, 0.8, 0.5, 0.1],
            &[0.7, 0.2, 0.9, 0.4],
        ),
        (&[1e30, 1e-30], &[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]),
    ];
    for (spectrum, x, y, z) in cases {
        let before = tristimulus(spectrum, x, y, z).unwrap();
        let after = tristimulus(
            spectrum,
            &scaled_by_seven(x),
            &scaled_by_seven(y),
            &scaled_by_seven(z),
        )
        .unwrap();
        for i in 0..3 {
            assert!(
                relative_change(before[i], after[i]),
                "component {i}: {} vs {}",
                before[i],
                after[i]
            );
        }
    }
}

/// Route P: CIELAB of the white point is `[100, 0, 0]` within `1e-12`. Black is exact 0.
/// A colour of `1e-30` stays on the linear segment (it does not cancel to 0).
#[test]
fn cielab_white_point_black_and_dark_linear_segment() {
    let whites = [
        [1.0_f64, 1.0, 1.0],
        [95.047, 100.0, 108.883],
        [96.42, 100.0, 82.51],
    ];
    for white in whites {
        let lab = cielab(white, white).unwrap();
        assert!(
            (lab[0] - 100.0).abs() <= 1e-12,
            "L={} white={white:?}",
            lab[0]
        );
        assert!(lab[1].abs() <= 1e-12 && lab[2].abs() <= 1e-12, "{lab:?}");
    }
    let black = cielab([0.0_f64, 0.0, 0.0], [95.047, 100.0, 108.883]).unwrap();
    assert!(common::close(black[0], 0.0, 0.0));
    assert!(common::close(black[1], 0.0, 0.0));
    assert!(common::close(black[2], 0.0, 0.0));
    let dark = cielab([1e-30_f64, 1e-30, 1e-30], [95.047, 100.0, 108.883]).unwrap();
    assert!(dark[0] > 1e-30 && dark[0] < 1e-28, "L={}", dark[0]);
}

/// `x >= 0`, `y >= 0`, and `x + y <= 1` aside from rounding of the two quotients.
///
/// Real arithmetic gives `x + y = 1 - Z / (X + Y + Z)`. `f32` of `[2, 3, 0]` sums to
/// about `1 + 3e-8`, under 4 eps of that type.
fn chromaticity_xy_at_most_one<T: Float>(xyz: [T; 3]) {
    let [x, y] = chromaticity(xyz).unwrap();
    let (xf, yf) = (x.to_f64(), y.to_f64());
    assert!(xf >= 0.0 && yf >= 0.0, "{xf} {yf}");
    assert!(
        common::within(xf + yf - 1.0, 4.0 * common::eps::<T>()),
        "{xf} + {yf}"
    );
}

/// Route P: `x + y <= 1` for 20 non-negative XYZ triples.
#[test]
fn chromaticity_of_non_negative_xyz_has_x_plus_y_at_most_one() {
    let samples: [[f64; 3]; 20] = [
        [1.0, 1.0, 1.0],
        [0.0, 1.0, 0.0],
        [5.0, 0.0, 0.0],
        [0.0, 0.0, 5.0],
        [1e-30, 2e-30, 3e-30],
        [1e30, 1e30, 1e30],
        [41.24, 21.26, 1.93],
        [95.047, 100.0, 108.883],
        [0.0, 0.0, 1e-20],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [2.0, 3.0, 0.0],
        [100.0, 0.0, 1e-6],
        [1e-6, 100.0, 1e-6],
        [3.0, 3.0, 3.0],
        [1e-8, 1e-8, 1e8],
        [1e8, 1e-8, 1e-8],
        [50.0, 50.0, 0.0],
        [0.2, 0.3, 0.5],
        [8.0, 1.0, 1.0],
    ];
    assert_eq!(samples.len(), 20);
    for xyz in samples {
        chromaticity_xy_at_most_one(xyz);
        chromaticity_xy_at_most_one::<f32>(xyz.map(Float::from_f64));
    }
}

/// The `InvalidInput` argument name, or `None` when the error is `NoValue`.
fn invalid_input_name(err: Error) -> Option<&'static str> {
    match err {
        Error::InvalidInput { name, .. } => Some(name),
        Error::NoValue { .. } => None,
        // `Error` is `non_exhaustive` outside its module.
        _ => panic!("unexpected error {err}"),
    }
}

/// Route P: unequal weight slices name the first slice that differs; an empty spectrum names
/// `spectrum`. A zero y-sum and a zero `X + Y + Z` give [`Error::NoValue`].
#[test]
fn invalid_slices_and_no_value() {
    assert_eq!(
        invalid_input_name(tristimulus::<f64>(&[], &[1.0], &[1.0], &[1.0]).unwrap_err()),
        Some("spectrum")
    );
    assert_eq!(
        invalid_input_name(tristimulus::<f32>(&[], &[], &[], &[]).unwrap_err()),
        Some("spectrum")
    );

    assert_eq!(
        invalid_input_name(
            tristimulus(&[1.0_f64, 0.2], &[1.0], &[1.0, 1.0], &[1.0, 1.0]).unwrap_err()
        ),
        Some("x_weights")
    );
    assert_eq!(
        invalid_input_name(
            tristimulus(&[1.0_f64, 0.2], &[1.0, 2.0], &[9.0], &[1.0, 1.0]).unwrap_err()
        ),
        Some("y_weights")
    );
    assert_eq!(
        invalid_input_name(tristimulus(&[1.0_f64], &[1.0], &[1.0], &[1.0, 2.0]).unwrap_err()),
        Some("z_weights")
    );
    // `x_weights` is shorter, so it fails before the NaN in `y_weights`.
    assert_eq!(
        invalid_input_name(tristimulus(&[1.0_f64, 0.2], &[1.0], &[f64::NAN], &[]).unwrap_err()),
        Some("x_weights")
    );

    assert_eq!(
        invalid_input_name(
            tristimulus(&[1.0_f64, 1.0], &[1.0, 1.0], &[1.0, -1.0], &[0.5, 0.5]).unwrap_err()
        ),
        None
    );
    assert_eq!(
        invalid_input_name(tristimulus(&[1e300_f64], &[1e300], &[1.0], &[1.0]).unwrap_err()),
        None
    );
    assert_eq!(
        invalid_input_name(chromaticity([0.0_f64, 0.0, 0.0]).unwrap_err()),
        None
    );
    assert_eq!(
        invalid_input_name(chromaticity([1.0_f64, -1.0, 0.0]).unwrap_err()),
        None
    );
    assert_eq!(
        invalid_input_name(cielab([-1.0_f64, 1.0, 1.0], [1.0, 1.0, 1.0]).unwrap_err()),
        Some("xyz")
    );
    assert_eq!(
        invalid_input_name(cielab([1.0_f64, 1.0, 1.0], [1.0, 0.0, 1.0]).unwrap_err()),
        Some("white")
    );
}

fn as_f32(values: &[f64]) -> Vec<f32> {
    values.iter().copied().map(Float::from_f64).collect()
}

fn f32_agrees(got: f32, expected: f64) {
    let g = f64::from(got);
    let scale = g.abs().max(expected.abs());
    assert!(
        (g - expected).abs() <= 1e-5 * scale,
        "{g:e} vs {expected:e}"
    );
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5`.
#[test]
fn f32_agrees_with_f64() {
    let spectrum = [0.25_f64, 0.5, 0.75, 1.0];
    let x = [0.1_f64, 0.4, 0.2, 0.8];
    let y = [0.3_f64, 0.9, 0.2, 0.5];
    let z = [0.6_f64, 0.1, 0.4, 0.2];
    let xyz64 = tristimulus(&spectrum, &x, &y, &z).unwrap();
    let xyz32 = tristimulus(&as_f32(&spectrum), &as_f32(&x), &as_f32(&y), &as_f32(&z)).unwrap();
    for i in 0..3 {
        f32_agrees(xyz32[i], xyz64[i]);
    }

    let triples = [
        [41.24_f64, 21.26, 1.93],
        [0.0, 1.0, 0.0],
        [1e-20, 2e-20, 3e-20],
    ];
    for xyz in triples {
        let c64 = chromaticity(xyz).unwrap();
        let c32 = chromaticity(xyz.map(Float::from_f64)).unwrap();
        f32_agrees(c32[0], c64[0]);
        f32_agrees(c32[1], c64[1]);
    }

    let white = [95.047_f64, 100.0, 108.883];
    for xyz in [[20.0_f64, 30.0, 40.0], [0.5, 0.3, 0.1], white] {
        let lab64 = cielab(xyz, white).unwrap();
        let lab32 = cielab::<f32>(xyz.map(Float::from_f64), white.map(Float::from_f64)).unwrap();
        for i in 0..3 {
            f32_agrees(lab32[i], lab64[i]);
        }
    }
}
