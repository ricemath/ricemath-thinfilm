//! Tests of the interface functions (seed): the replay of every fixture row with the routes O
//! and X, and the route P properties of the Fresnel relations.

#[cfg(test)]
mod common;

use ricemath_thinfilm::interface::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
    normal_index,
};
use ricemath_thinfilm::{Complex, Error, Float, Polarization};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    let c = common::complex::<T>;
    [
        counts(&common::replay::<T, _>("normal_index", |v, a| {
            normal_index(c(&a[0..2]), a[2]).map(|z| common::part(v, z))
        })),
        counts(&common::replay::<T, _>("fresnel_reflection", |v, a| {
            fresnel_reflection(common::pol(v), c(&a[0..2]), c(&a[2..4]), a[4])
                .map(|z| common::part(v, z))
        })),
        counts(&common::replay::<T, _>("fresnel_transmission", |v, a| {
            fresnel_transmission(common::pol(v), c(&a[0..2]), c(&a[2..4]), a[4])
                .map(|z| common::part(v, z))
        })),
        counts(&common::replay::<T, _>("interface_reflectance", |v, a| {
            interface_reflectance(common::pol(v), c(&a[0..2]), c(&a[2..4]), a[4])
        })),
        counts(&common::replay::<T, _>(
            "interface_transmittance",
            |v, a| interface_transmittance(common::pol(v), c(&a[0..2]), c(&a[2..4]), a[4]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(90, 10), (269, 17), (269, 17), (143, 17), (143, 17)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(90, 10), (269, 17), (269, 17), (143, 17), (143, 17)]
    );
}

const POLS: [Polarization; 2] = [Polarization::S, Polarization::P];

/// Route P: for two lossless media `R + T = 1` at every angle below the critical angle, and
/// `T` is the same in both directions.
#[test]
fn energy_is_conserved_and_transmittance_is_reciprocal() {
    let (air, glass) = (Complex::new(1.0_f64, 0.0), Complex::new(1.5, 0.0));
    for p in POLS {
        for xi in [0.0, 0.2, 0.5, 0.8, 0.99] {
            let r = interface_reflectance(p, air, glass, xi).unwrap();
            let t = interface_transmittance(p, air, glass, xi).unwrap();
            assert!(common::close(r + t, 1.0, 8.0), "{p:?} {xi}");
            let back = interface_transmittance(p, glass, air, xi).unwrap();
            assert!(common::close(back, t, 16.0), "{p:?} {xi}");
        }
    }
}

/// Route P: at normal incidence `r_p = -r_s` and `t_p = t_s`; at the Brewster angle
/// `r_p = 0`; above the critical angle `|r| = 1` and `T = 0`.
#[test]
fn normal_brewster_and_total_reflection() {
    let (air, glass) = (Complex::new(1.0_f64, 0.0), Complex::new(1.5, 0.0));
    let rs = fresnel_reflection(Polarization::S, air, glass, 0.0).unwrap();
    let rp = fresnel_reflection(Polarization::P, air, glass, 0.0).unwrap();
    assert!(common::close(rp.re, -rs.re, 0.0) && Float::abs(rp.im) <= 0.0);
    let ts = fresnel_transmission(Polarization::S, air, glass, 0.0).unwrap();
    let tp = fresnel_transmission(Polarization::P, air, glass, 0.0).unwrap();
    assert!(common::close(tp.re, ts.re, 2.0));
    let xi = Float::sin(Float::atan2(1.5_f64, 1.0));
    let rb = fresnel_reflection(Polarization::P, air, glass, xi).unwrap();
    assert!(rb.abs() < 1e-15);
    for p in POLS {
        let r = interface_reflectance(p, glass, air, 1.2).unwrap();
        assert!(common::close(r, 1.0, 4.0), "{p:?}");
        let t = interface_transmittance(p, glass, air, 1.2).unwrap();
        assert!(Float::abs(t) <= 0.0, "{p:?}");
    }
}

/// Route P: an absorbing medium has `Im q > 0`; a metal reflects more than a dielectric; an
/// evanescent incident wave gives `Error::NoValue` for the transmittance; f32 agrees with f64.
#[test]
fn absorbing_media_and_f32() {
    let gold = Complex::new(0.97_f64, 1.87);
    let air = Complex::new(1.0_f64, 0.0);
    let q = normal_index(gold, 0.5).unwrap();
    assert!(q.im > 0.0 && q.re > 0.0);
    let rg = interface_reflectance(Polarization::S, air, gold, 0.0).unwrap();
    assert!(rg > 0.4 && rg < 0.5);
    let e = interface_transmittance(Polarization::S, air, gold, 1.5);
    assert!(matches!(e, Err(Error::NoValue { .. })));
    let r64 = interface_reflectance(Polarization::P, air, gold, 0.6).unwrap();
    let r32 = interface_reflectance(
        Polarization::P,
        Complex::new(1.0_f32, 0.0),
        Complex::new(0.97, 1.87),
        0.6,
    )
    .unwrap();
    assert!(Float::abs(f64::from(r32) / r64 - 1.0) < 1e-5);
}
