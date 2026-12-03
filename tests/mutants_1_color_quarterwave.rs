//! Tests that kill mutants of `src/color.rs`, `src/quarterwave.rs` and `src/film.rs`.
//! The mutants that no test can tell from the real code are listed in
//! `docs/mutants/1-color-quarterwave.md`.

use ricemath_thinfilm::color::{cielab, delta_e2000, xyz_from_cielab};
use ricemath_thinfilm::film::{film_extremum_wavelength, film_phase_thickness};
use ricemath_thinfilm::quarterwave::v_coat_thicknesses;
use ricemath_thinfilm::{Complex, Error, Layer};

const D3: f64 = 216.0 / 24_389.0;

fn near(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1.0),
        "got {got}, want {want}"
    );
}

/// The CIE linear segment `f(t) = t 841/108 + 4/29` and the cube root above `216/24389`.
fn f_ref(t: f64) -> f64 {
    if t > D3 {
        t.cbrt()
    } else {
        t * 841.0 / 108.0 + 4.0 / 29.0
    }
}

#[test]
fn cielab_mixes_the_linear_segment_and_the_cube_root() {
    let w = [1.0_f64; 3];
    // One ratio on the linear segment and one above it, in both orders, then both below.
    for xyz in [
        [0.001, 1.0, 0.001],
        [1.0, 0.001, 1.0],
        [0.001, 0.002, 0.003],
        [0.0, 1.0, 0.0],
    ] {
        let lab = cielab(xyz, w).unwrap();
        near(lab[1], 500.0 * (f_ref(xyz[0]) - f_ref(xyz[1])), 1e-12);
        near(lab[2], 200.0 * (f_ref(xyz[1]) - f_ref(xyz[2])), 1e-12);
    }
    // A ratio exactly at the segment limit uses the linear segment.
    let lab = cielab([D3, 1.0, 1.0], w).unwrap();
    assert_eq!(lab[1].to_bits(), (500.0 * (f_ref(D3) - 1.0)).to_bits());
}

#[test]
fn cielab_lightness_at_the_limit_is_linear() {
    let lab = cielab([0.5, D3, 0.5], [1.0; 3]).unwrap();
    near(lab[0], D3 * 24_389.0 / 27.0, 1e-12);
}

#[test]
fn xyz_from_cielab_at_the_segment_edge_uses_the_linear_branch() {
    // L* = 8 gives fy = 24/116 = 6/29 exactly, the edge of the two branches.
    let xyz = xyz_from_cielab([8.0_f64, 0.0, 0.0], [1.0; 3]).unwrap();
    near(xyz[1], 216.0 / 24_389.0, 1e-12);
}

/// CIEDE2000 in degrees, written from the published steps with `atan2` in degrees.
fn de2000_ref(p: [f64; 3], q: [f64; 3]) -> f64 {
    let p25 = 25.0_f64.powi(7);
    let cb = f64::midpoint(p[1].hypot(p[2]), q[1].hypot(q[2]));
    let g = 0.5 * (1.0 - (cb.powi(7) / (cb.powi(7) + p25)).sqrt());
    let (a1, a2) = ((1.0 + g) * p[1], (1.0 + g) * q[1]);
    let (c1, c2) = (a1.hypot(p[2]), a2.hypot(q[2]));
    let deg = |b: f64, a: f64| {
        let h = b.atan2(a).to_degrees();
        if h < 0.0 { h + 360.0 } else { h }
    };
    let (h1, h2) = (deg(p[2], a1), deg(q[2], a2));
    let mut dh = h2 - h1;
    if dh > 180.0 {
        dh -= 360.0;
    } else if dh < -180.0 {
        dh += 360.0;
    }
    let big_dh = 2.0 * (c1 * c2).sqrt() * (dh.to_radians() / 2.0).sin();
    let hm = if (h1 - h2).abs() <= 180.0 {
        f64::midpoint(h1, h2)
    } else if h1 + h2 < 360.0 {
        (h1 + h2 + 360.0) / 2.0
    } else {
        (h1 + h2 - 360.0) / 2.0
    };
    let c = f64::midpoint(c1, c2);
    let r = |x: f64| x.to_radians();
    let t =
        1.0 - 0.17 * r(hm - 30.0).cos() + 0.24 * r(2.0 * hm).cos() + 0.32 * r(3.0 * hm + 6.0).cos()
            - 0.20 * r(4.0 * hm - 63.0).cos();
    let dtheta = 30.0 * (-((hm - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (c.powi(7) / (c.powi(7) + p25)).sqrt();
    let lm = f64::midpoint(p[0], q[0]) - 50.0;
    let sl = 1.0 + 0.015 * lm * lm / (20.0 + lm * lm).sqrt();
    let (x, y, w) = (
        (q[0] - p[0]) / sl,
        (c2 - c1) / (1.0 + 0.045 * c),
        big_dh / (1.0 + 0.015 * c * t),
    );
    (x * x + y * y + w * w - (2.0 * r(dtheta)).sin() * rc * y * w).sqrt()
}

#[test]
fn delta_e2000_hue_wraps_in_both_directions() {
    // Hue 28 and 315 degrees (sum below 360); hue 115 and 315 degrees (sum above 360).
    let pairs = [
        ([50.0, 40.0, 22.0], [60.0, 30.0, -30.0]),
        ([50.0, -20.0, 40.0], [60.0, 30.0, -30.0]),
        ([55.0, 25.0, 40.0], [50.0, 35.0, -10.0]),
    ];
    for (p, q) in pairs {
        let want = de2000_ref(p, q);
        near(delta_e2000(p, q).unwrap(), want, 1e-9);
        near(delta_e2000(q, p).unwrap(), want, 1e-9);
    }
}

#[test]
fn check_angle_rejects_every_bad_angle() {
    let layer = Layer::new(Complex::real(2.0_f64), 100.0);
    for angle in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.1,
        2.0,
        core::f64::consts::FRAC_PI_2,
    ] {
        let r = film_phase_thickness(1.0, layer, 500.0, angle);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "angle", .. })),
            "angle {angle}"
        );
        let r = film_extremum_wavelength(1.0, 2.0, 100.0, angle, 1.0);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "angle", .. })),
            "angle {angle}"
        );
    }
    assert!(film_phase_thickness(1.0, layer, 500.0, 0.0).is_ok());
    assert!(film_phase_thickness(1.0, layer, 500.0, 1.5).is_ok());
}

fn no_value(r: Result<[f64; 2], Error>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

#[test]
fn v_coat_refuses_a_zero_sign_factor() {
    // b = 0 and c > 0.
    no_value(v_coat_thicknesses(1.0, 1.5, 2.0, 4.0, 550.0));
    // c = 0 and b > 0.
    no_value(v_coat_thicknesses(1.0, 2.0, 2.5, 4.0, 550.0));
}

#[test]
fn v_coat_refuses_a_and_e_of_opposite_sign() {
    // a > 0, e < 0, b > 0, c > 0.
    no_value(v_coat_thicknesses(1.0, 1.2, 3.0, 4.0, 550.0));
    // a < 0, e > 0, b < 0, c < 0.
    no_value(v_coat_thicknesses(4.0, 3.0, 1.0, 1.0, 550.0));
}

#[test]
fn v_coat_accepts_e_equal_to_zero() {
    // a < 0 and e = 0: the outer phase is pi/2, a quarter wave of the outer index.
    let [outer, inner] = v_coat_thicknesses(4.0_f64, 3.0, 1.5, 1.0, 550.0).unwrap();
    near(outer, 550.0 / (4.0 * 3.0), 1e-12);
    assert!(inner > 0.0);
}
