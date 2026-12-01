//! Tests of the incoherent thick slab: the replay of every fixture row with the routes O and
//! X, and the route P properties of the internal transmittance, the cascade and a bare slab.

#[cfg(test)]
mod common;

use ricemath_thinfilm::incoherent::{
    cascade_reflectance, cascade_transmittance, internal_transmittance, slab_reflectance,
    slab_transmittance,
};
use ricemath_thinfilm::interface::{interface_reflectance, interface_transmittance};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("internal_transmittance", |_, a| {
        internal_transmittance(common::layer(&a[0..3]), a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (75, 17));
    let r = common::replay::<f64, _>("cascade_reflectance", |_, a| {
        cascade_reflectance(a[0], a[1], a[2], a[3], a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (27, 19));
    let r = common::replay::<f64, _>("cascade_transmittance", |_, a| {
        cascade_transmittance(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (24, 16));
    let r = common::replay::<f64, _>("slab_reflectance", |v, a| {
        slab_reflectance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            a[4],
            a[5],
            a[6],
        )
    });
    assert_eq!((r.rows, r.error_rows), (121, 25));
    let r = common::replay::<f64, _>("slab_transmittance", |v, a| {
        slab_transmittance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            a[4],
            a[5],
            a[6],
        )
    });
    assert_eq!((r.rows, r.error_rows), (121, 25));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("internal_transmittance", |_, a| {
        internal_transmittance(common::layer(&a[0..3]), a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (75, 17));
    let r = common::replay::<f32, _>("cascade_reflectance", |_, a| {
        cascade_reflectance(a[0], a[1], a[2], a[3], a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (27, 19));
    let r = common::replay::<f32, _>("cascade_transmittance", |_, a| {
        cascade_transmittance(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (24, 16));
    let r = common::replay::<f32, _>("slab_reflectance", |v, a| {
        slab_reflectance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            a[4],
            a[5],
            a[6],
        )
    });
    assert_eq!((r.rows, r.error_rows), (121, 25));
    let r = common::replay::<f32, _>("slab_transmittance", |v, a| {
        slab_transmittance(
            common::pol(v),
            a[0],
            common::layer(&a[1..4]),
            a[4],
            a[5],
            a[6],
        )
    });
    assert_eq!((r.rows, r.error_rows), (97, 25));
}

/// Route P: a lossless layer gives internal transmittance 1, and a thicker absorbing layer
/// gives a smaller value.
#[test]
fn lossless_internal_transmittance_is_one_and_absorption_grows() {
    for (n, thickness, xi, wavelength) in [(1.5_f64, 0.0, 0.0, 500.0), (1.5, 1_000.0, 0.5, 550.0)] {
        let layer = Layer::new(Complex::new(n, 0.0), thickness);
        let got = internal_transmittance(layer, xi, wavelength).unwrap();
        assert!(common::close(got, 1.0, 0.0), "{thickness} {xi} {got}");
    }
    let layer32 = Layer::new(Complex::new(1.5_f32, 0.0), 250.0);
    assert!(common::close(
        internal_transmittance(layer32, 0.25, 500.0).unwrap(),
        1.0,
        0.0
    ));
    let thin =
        internal_transmittance(Layer::new(Complex::new(1.5_f64, 0.25), 10.0), 0.0, 500.0).unwrap();
    let thick =
        internal_transmittance(Layer::new(Complex::new(1.5_f64, 0.25), 1_000.0), 0.0, 500.0)
            .unwrap();
    assert!(thick < thin && thin < 1.0, "{thin} {thick}");
}

const POLS: [Polarization; 2] = [Polarization::S, Polarization::P];

/// Route P: a lossless slab gives `R + T = 1` within `1e-14` at 4 angles and both polarizations.
#[test]
fn lossless_slab_conserves_energy() {
    let slab = Layer::new(Complex::new(1.5_f64, 0.0), 1_000.0);
    for polarization in POLS {
        for angle in [0.0_f64, 0.5, 1.0, 1.25] {
            let reflectance = slab_reflectance(polarization, 1.0, slab, 1.0, 550.0, angle).unwrap();
            let transmittance =
                slab_transmittance(polarization, 1.0, slab, 1.0, 550.0, angle).unwrap();
            assert!(
                (reflectance + transmittance - 1.0).abs() < 1e-14,
                "{polarization:?} {angle} {reflectance} {transmittance}"
            );
        }
    }
}

/// Route P: the slab equals the cascade of the interface functions and the internal
/// transmittance, within a relative `1e-14`.
#[test]
fn slab_equals_the_cascade_of_its_interfaces() {
    let (ambient, exit, wavelength, angle) = (1.0_f64, 1.25, 500.0, 0.5);
    let slab = Layer::new(Complex::new(1.5, 0.125), 200.0);
    let xi = ambient * angle.sin();
    let n0 = Complex::real(ambient);
    let ne = Complex::real(exit);
    for polarization in POLS {
        let front_r = interface_reflectance(polarization, n0, slab.index, xi).unwrap();
        let front_t = interface_transmittance(polarization, n0, slab.index, xi).unwrap();
        let reverse_reflectance = interface_reflectance(polarization, slab.index, n0, xi).unwrap();
        let reverse_transmittance =
            interface_transmittance(polarization, slab.index, n0, xi).unwrap();
        let back_r = interface_reflectance(polarization, slab.index, ne, xi).unwrap();
        let back_t = interface_transmittance(polarization, slab.index, ne, xi).unwrap();
        let internal = internal_transmittance(slab, xi, wavelength).unwrap();
        let cascaded_r = cascade_reflectance(
            front_r,
            front_t,
            reverse_reflectance,
            reverse_transmittance,
            back_r,
            internal,
        )
        .unwrap();
        let got_r = slab_reflectance(polarization, ambient, slab, exit, wavelength, angle).unwrap();
        assert!(
            (got_r - cascaded_r).abs() <= 1e-14 * cascaded_r.abs(),
            "{polarization:?} {got_r} {cascaded_r}"
        );
        let cascaded_t = cascade_transmittance(
            front_t,
            reverse_reflectance,
            back_r,
            back_t,
            internal,
        )
        .unwrap();
        let got_t =
            slab_transmittance(polarization, ambient, slab, exit, wavelength, angle).unwrap();
        assert!(
            (got_t - cascaded_t).abs() <= 1e-14 * cascaded_t.abs(),
            "{polarization:?} {got_t} {cascaded_t}"
        );
    }
}

/// Route P: a very thick absorbing slab reflects as its front interface and transmits 0.
#[test]
fn thick_absorbing_slab_is_the_front_interface() {
    let slab = Layer::new(Complex::new(1.5_f64, 1.0), 1_000_000.0);
    let angle = 0.5_f64;
    let xi = angle.sin();
    for polarization in POLS {
        let front =
            interface_reflectance(polarization, Complex::real(1.0), slab.index, xi).unwrap();
        let reflectance = slab_reflectance(polarization, 1.0, slab, 1.0, 550.0, angle).unwrap();
        let transmittance = slab_transmittance(polarization, 1.0, slab, 1.0, 550.0, angle).unwrap();
        assert!(
            (reflectance - front).abs() < 1e-14,
            "{polarization:?} {reflectance} {front}"
        );
        assert!(
            common::close(transmittance, 0.0, 0.0),
            "{polarization:?} {transmittance}"
        );
    }
}

/// Route P: a cascade argument of 1.5 names `front_reflectance`.
#[test]
fn cascade_argument_above_one_names_front_reflectance() {
    assert!(matches!(
        cascade_reflectance(1.5, 0.5, 0.25, 0.25, 0.25, 0.5),
        Err(Error::InvalidInput {
            name: "front_reflectance",
            ..
        })
    ));
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5`.
#[test]
fn f32_agrees_with_f64() {
    let a64 =
        internal_transmittance(Layer::new(Complex::new(1.5_f64, 0.25), 80.0), 0.5, 500.0).unwrap();
    let a32 =
        internal_transmittance(Layer::new(Complex::new(1.5_f32, 0.25), 80.0), 0.5, 500.0).unwrap();
    assert!(Float::abs(f64::from(a32) / a64 - 1.0) < 1e-5, "{a32} {a64}");
    let c64 = cascade_reflectance(0.25, 0.5, 0.125, 0.5, 0.25, 0.5).unwrap();
    let c32 = cascade_reflectance(0.25_f32, 0.5, 0.125, 0.5, 0.25, 0.5).unwrap();
    assert!(Float::abs(f64::from(c32) / c64 - 1.0) < 1e-5, "{c32} {c64}");
    let t64 = cascade_transmittance(0.5, 0.125, 0.25, 0.5, 0.5).unwrap();
    let t32 = cascade_transmittance(0.5_f32, 0.125, 0.25, 0.5, 0.5).unwrap();
    assert!(Float::abs(f64::from(t32) / t64 - 1.0) < 1e-5, "{t32} {t64}");
    let slab64 = Layer::new(Complex::new(1.5_f64, 0.125), 40.0);
    let slab32 = Layer::new(Complex::new(1.5_f32, 0.125), 40.0);
    let r64 = slab_reflectance(Polarization::S, 1.0, slab64, 1.5, 500.0, 0.5).unwrap();
    let r32 = slab_reflectance(Polarization::S, 1.0, slab32, 1.5, 500.0, 0.5).unwrap();
    assert!(Float::abs(f64::from(r32) / r64 - 1.0) < 1e-5, "{r32} {r64}");
    let u64 = slab_transmittance(Polarization::P, 1.0, slab64, 1.5, 500.0, 0.5).unwrap();
    let u32 = slab_transmittance(Polarization::P, 1.0, slab32, 1.5, 500.0, 0.5).unwrap();
    assert!(Float::abs(f64::from(u32) / u64 - 1.0) < 1e-5, "{u32} {u64}");
}
