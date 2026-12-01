//! Tests of the quarter-wave functions: the replay of every fixture row with the routes O
//! and X, and the route P properties of a quarter-wave layer and a Bragg mirror.

#[cfg(test)]
mod common;

use ricemath_thinfilm::quarterwave::{bragg_bandwidth, bragg_reflectance, quarter_wave_thickness};
use ricemath_thinfilm::{Error, Float};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("quarter_wave_thickness", |_, a| {
        quarter_wave_thickness(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (32, 13));
    let r = common::replay::<f64, _>("bragg_reflectance", |_, a| {
        bragg_reflectance(a[0], a[1], common::count(a[2]), a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (27, 16));
    let r = common::replay::<f64, _>("bragg_bandwidth", |_, a| bragg_bandwidth(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (14, 8));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("quarter_wave_thickness", |_, a| {
        quarter_wave_thickness(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (32, 14));
    let r = common::replay::<f32, _>("bragg_reflectance", |_, a| {
        bragg_reflectance(a[0], a[1], common::count(a[2]), a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (27, 16));
    let r = common::replay::<f32, _>("bragg_bandwidth", |_, a| bragg_bandwidth(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (14, 8));
}

/// Route P: at normal incidence the thickness is the wavelength over `4 n`, within 4 eps.
#[test]
fn normal_incidence_thickness_is_wavelength_over_four_n() {
    for n in [1.0_f64, 1.38, 1.5, 2.4, 4.0] {
        let d = quarter_wave_thickness(n, 550.0, 0.0).unwrap();
        let want = 550.0 / (4.0 * n);
        assert!(common::close(d, want, 4.0), "{n}: {d} {want}");
    }
    for n in [1.0_f32, 1.5, 2.5, 4.0] {
        let d = quarter_wave_thickness(n, 550.0, 0.0).unwrap();
        let want = 550.0 / (4.0 * n);
        assert!(common::close(d, want, 4.0), "{n}: {d} {want}");
    }
}

/// Route P: the reflectance rises with the number of pairs, stays at most 1, is the bare
/// substrate for 0 pairs, and stays finite for 2000 pairs.
#[test]
fn reflectance_rises_with_pairs_and_zero_pairs_is_the_substrate() {
    let (high, low, ambient, substrate) = (2.4_f64, 1.46, 1.0, 1.52);
    let mut previous = 0.0;
    for pairs in 0..=40 {
        let r = bragg_reflectance(high, low, pairs, ambient, substrate).unwrap();
        assert!(r <= 1.0, "{pairs} {r}");
        if pairs > 0 {
            assert!(r >= previous, "{pairs}: {previous} then {r}");
        }
        previous = r;
    }
    assert!(previous > bragg_reflectance(high, low, 0, ambient, substrate).unwrap());
    let ratio = (ambient - substrate) / (ambient + substrate);
    let bare = bragg_reflectance(high, low, 0, ambient, substrate).unwrap();
    assert!((bare - ratio * ratio).abs() < 1e-14);
    let many = bragg_reflectance(high, low, 2000, ambient, substrate).unwrap();
    assert!(many.is_finite() && many <= 1.0);
    let many32 = bragg_reflectance(2.5_f32, 1.5, 2000, 1.0, 1.25).unwrap();
    assert!(many32.is_finite() && many32 <= 1.0);
}

/// Route P: the band width does not depend on the order of the two indices, and equal indices
/// give width 0.
#[test]
fn bandwidth_is_symmetric_and_zero_when_indices_match() {
    for (high, low) in [(2.4_f64, 1.46), (3.5, 1.45), (1000.0, 0.001), (2.0, 2.0)] {
        let forward = bragg_bandwidth(high, low).unwrap();
        let swapped = bragg_bandwidth(low, high).unwrap();
        assert!(common::close(forward, swapped, 0.0), "{high} {low}");
    }
    assert!(common::close(
        bragg_bandwidth(2.0_f64, 2.0).unwrap(),
        0.0,
        0.0
    ));
    assert!(common::close(
        bragg_bandwidth(1.5_f32, 1.5).unwrap(),
        0.0,
        0.0
    ));
    let forward = bragg_bandwidth(2.5_f32, 1.5).unwrap();
    let swapped = bragg_bandwidth(1.5_f32, 2.5).unwrap();
    assert!(common::close(forward, swapped, 0.0));
}

/// Route P: no propagating wave is `Error::NoValue`; a negative index names the argument.
#[test]
fn evanescent_thickness_and_a_negative_high_index() {
    assert!(matches!(
        quarter_wave_thickness(1.0_f64, 550.0, 1.2),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bragg_reflectance(-1.0_f64, 1.46, 5, 1.0, 1.52),
        Err(Error::InvalidInput { name: "high", .. })
    ));
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5` on the same binary values.
#[test]
fn f32_agrees_with_f64() {
    let thickness64 = quarter_wave_thickness(1.5_f64, 550.0, 0.5).unwrap();
    let thickness32 = quarter_wave_thickness(1.5_f32, 550.0, 0.5).unwrap();
    assert!(Float::abs(f64::from(thickness32) / thickness64 - 1.0) < 1e-5);
    let mirror64 = bragg_reflectance(2.5_f64, 1.5, 5, 1.0, 1.25).unwrap();
    let mirror32 = bragg_reflectance(2.5_f32, 1.5, 5, 1.0, 1.25).unwrap();
    assert!(Float::abs(f64::from(mirror32) / mirror64 - 1.0) < 1e-5);
    let width64 = bragg_bandwidth(2.5_f64, 1.5).unwrap();
    let width32 = bragg_bandwidth(2.5_f32, 1.5).unwrap();
    assert!(Float::abs(f64::from(width32) / width64 - 1.0) < 1e-5);
}
