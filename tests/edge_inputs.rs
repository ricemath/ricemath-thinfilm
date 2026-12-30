//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_thinfilm::*;
use std::panic::catch_unwind;

// not here: batch_kernel: reports the name of the kernel, no number input
// not here: force_scalar_kernel: switches the kernel, takes a flag and no number
// not here: error_kind: C API helper that maps an error to a code, no number input
// not here: error_kind_name: C API helper that gives a text
// not here: is_finite: C API helper that answers a flag for a number
// not here: uncertain_note_text: C API helper that gives a text
// not here: version: C API helper that gives a text
// not here: abs: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: cis: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: conj: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: norm_sqr: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: real: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: scale: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first
// not here: sqrt: infallible Complex or Float helper with no Result; a non-finite input gives a non-finite value by IEEE rules, and every checked function rejects it first

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn angles_and_ellipsometry() {
    sweeps! {
        brewster_angle(a = 1.8, b = 1.0) => brewster_angle(a, b);
        critical_angle(a = 1.8, b = 1.0) => critical_angle(a, b);
        refraction_angle(a = 1.2, b = 1.0, c = 0.2) => refraction_angle(a, b, c);
        tir_phase_shifts(a = 1.8, b = 1.0, c = 1.0) => angles::tir_phase_shifts(a, b, c);
        tir_phase_difference(a = 1.8, b = 1.0, c = 1.0) => angles::tir_phase_difference(a, b, c);
        penetration_depth(a = 1.8, b = 1.0, c = 1.0, d = 550.0) => angles::penetration_depth(a, b, c, d);
        ellipsometric_angles(a = 0.2, b = 0.1, c = -0.3, d = 0.05) =>
            ellipsometric_angles(Complex::new(a, b), Complex::new(c, d));
        pseudo_dielectric(a = 0.2, b = 0.1, c = -0.3, d = 0.05, e = 1.0, f = 0.2) =>
            pseudo_dielectric(Complex::new(a, b), Complex::new(c, d), e, f);
        stack_ellipsometric_angles(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
            ellipsometry::stack_ellipsometric_angles(
                a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
        rho_from_angles(a = 0.4, b = 0.6) => ellipsometry::rho_from_angles(a, b);
        ellipsometric_nsc(a = 0.4, b = 0.6) => ellipsometry::ellipsometric_nsc(a, b);
        pseudo_dielectric_from_angles(a = 0.4, b = 0.6, c = 1.0, d = 0.2) =>
            ellipsometry::pseudo_dielectric_from_angles(a, b, c, d);
    }
}

#[test]
fn color_functions() {
    sweeps! {
        tristimulus(a = 0.3, b = 0.5, c = 0.7, d = 0.2) =>
            tristimulus(&[a, b, c], &[d, 0.4, 0.3], &[0.3, 0.5, 0.2], &[0.4, 0.2, 0.3]);
        chromaticity(a = 0.3, b = 0.4, c = 0.2) => chromaticity([a, b, c]);
        cielab(a = 0.3, b = 0.4, c = 0.2, d = 0.95, e = 1.0, f = 1.09) =>
            cielab([a, b, c], [d, e, f]);
        xyz_from_cielab(a = 50.0, b = 10.0, c = -5.0, d = 0.95, e = 1.0, f = 1.09) =>
            color::xyz_from_cielab([a, b, c], [d, e, f]);
        cielch(a = 50.0, b = 10.0, c = -5.0) => color::cielch([a, b, c]);
        delta_e76(a = 50.0, b = 10.0, c = -5.0, d = 55.0, e = 5.0, f = 3.0) =>
            color::delta_e76([a, b, c], [d, e, f]);
        delta_e2000(a = 50.0, b = 10.0, c = -5.0, d = 55.0, e = 5.0, f = 3.0) =>
            color::delta_e2000([a, b, c], [d, e, f]);
    }
}

#[test]
fn film_functions() {
    for polarization in [Polarization::S, Polarization::P] {
        sweeps! {
            film_reflection(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                film_reflection(polarization, a, Layer::new(Complex::new(n, k), d), Complex::new(s, t), w, g);
            film_transmission(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                film_transmission(polarization, a, Layer::new(Complex::new(n, k), d), Complex::new(s, t), w, g);
            film_reflectance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                film_reflectance(polarization, a, Layer::new(Complex::new(n, k), d), Complex::new(s, t), w, g);
            film_transmittance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                film_transmittance(polarization, a, Layer::new(Complex::new(n, k), d), Complex::new(s, t), w, g);
        }
    }
    sweeps! {
        film_phase_thickness(a = 1.0, n = 2.0, k = 0.05, d = 100.0, w = 550.0, g = 0.2) =>
            film::film_phase_thickness(a, Layer::new(Complex::new(n, k), d), w, g);
        film_extremum_wavelength(a = 1.0, b = 2.0, c = 100.0, d = 0.2, e = 2.0) =>
            film::film_extremum_wavelength(a, b, c, d, e);
        film_thickness_from_fringes(a = 1.0, b = 2.0, c = 0.2, d = 450.0, e = 650.0) =>
            film::film_thickness_from_fringes(a, b, c, d, e);
    }
}

#[test]
fn incoherent_functions() {
    for polarization in [Polarization::S, Polarization::P] {
        sweeps! {
            slab_reflectance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, e = 1.0, w = 550.0, g = 0.2) =>
                slab_reflectance(polarization, a, Layer::new(Complex::new(n, k), d), e, w, g);
            slab_transmittance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, e = 1.0, w = 550.0, g = 0.2) =>
                slab_transmittance(polarization, a, Layer::new(Complex::new(n, k), d), e, w, g);
            incoherent_stack_reflectance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, e = 1.0, w = 550.0, g = 0.2) =>
                incoherent::incoherent_stack_reflectance(polarization, a, &[Layer::new(Complex::new(n, k), d)], e, w, g);
            incoherent_stack_transmittance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, e = 1.0, w = 550.0, g = 0.2) =>
                incoherent::incoherent_stack_transmittance(polarization, a, &[Layer::new(Complex::new(n, k), d)], e, w, g);
            incoherent_stack_absorptance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, e = 1.0, w = 550.0, g = 0.2) =>
                incoherent::incoherent_stack_absorptance(polarization, a, &[Layer::new(Complex::new(n, k), d)], e, w, g);
        }
    }
    sweeps! {
        internal_transmittance(n = 2.0, k = 0.05, d = 100.0, g = 0.3, w = 550.0) =>
            internal_transmittance(Layer::new(Complex::new(n, k), d), g, w);
        cascade_reflectance(a = 0.2, b = 0.7, c = 0.2, d = 0.7, e = 0.2, f = 0.8) =>
            cascade_reflectance(a, b, c, d, e, f);
        cascade_transmittance(a = 0.7, b = 0.2, c = 0.2, d = 0.7, e = 0.8) =>
            cascade_transmittance(a, b, c, d, e);
    }
}

#[test]
fn interface_functions() {
    for polarization in [Polarization::S, Polarization::P] {
        sweeps! {
            fresnel_reflection(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3) =>
                fresnel_reflection(polarization, Complex::new(a, b), Complex::new(c, d), e);
            fresnel_transmission(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3) =>
                fresnel_transmission(polarization, Complex::new(a, b), Complex::new(c, d), e);
            interface_reflectance(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3) =>
                interface_reflectance(polarization, Complex::new(a, b), Complex::new(c, d), e);
            interface_transmittance(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3) =>
                interface_transmittance(polarization, Complex::new(a, b), Complex::new(c, d), e);
            rough_reflection(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3, w = 550.0, r = 5.0) =>
                interface::rough_reflection(polarization, Complex::new(a, b), Complex::new(c, d), e, w, r);
            debye_waller_reflection(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3, w = 550.0, r = 5.0) =>
                interface::debye_waller_reflection(polarization, Complex::new(a, b), Complex::new(c, d), e, w, r);
            rough_transmission(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3, w = 550.0, r = 5.0) =>
                interface::rough_transmission(polarization, Complex::new(a, b), Complex::new(c, d), e, w, r);
            rough_interface_reflectance(a = 1.8, b = 0.0, c = 1.4, d = 0.1, e = 0.3, w = 550.0, r = 5.0) =>
                interface::rough_interface_reflectance(polarization, Complex::new(a, b), Complex::new(c, d), e, w, r);
        }
    }
    sweeps! {
        normal_index(a = 2.0, b = 0.1, c = 0.3) => normal_index(Complex::new(a, b), c);
    }
}

#[test]
fn quarterwave_functions() {
    for pairs in [0, 1, 4, u32::MAX] {
        sweeps! {
            bragg_reflectance(a = 2.1, b = 1.4, c = 1.0, d = 1.5) =>
                bragg_reflectance(a, b, pairs, c, d);
        }
    }
    sweeps! {
        quarter_wave_thickness(a = 2.0, b = 550.0, c = 0.3) => quarter_wave_thickness(a, b, c);
        ideal_ar_index(a = 1.0, b = 1.5) => quarterwave::ideal_ar_index(a, b);
        quarter_wave_ar_reflectance(a = 1.0, b = 2.0, c = 1.5) => quarterwave::quarter_wave_ar_reflectance(a, b, c);
        v_coat_thicknesses(a = 1.0, b = 2.2, c = 1.38, d = 4.0, e = 550.0) =>
            quarterwave::v_coat_thicknesses(a, b, c, d, e);
        bragg_bandwidth(a = 2.1, b = 1.4) => bragg_bandwidth(a, b);
    }
}

#[test]
fn stack_functions() {
    for polarization in [Polarization::S, Polarization::P] {
        sweeps! {
            stack_reflection(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack_reflection(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
            stack_transmission(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack_transmission(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
            stack_reflectance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack_reflectance(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
            stack_transmittance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack_transmittance(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
            stack_absorptance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack_absorptance(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g);
            stack_layer_absorptance(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) =>
                stack::stack_layer_absorptance(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g, 0);
            stack_layer_absorptances(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2) => {
                let mut out = [0.0];
                stack::stack_layer_absorptances(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g, &mut out)
                    .map(|()| out)
            };
            stack_flux_at(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2, z = 20.0) =>
                stack::stack_flux_at(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g, 0, z);
            stack_absorption_density(a = 1.0, n = 2.0, k = 0.05, d = 100.0, s = 1.5, t = 0.1, w = 550.0, g = 0.2, z = 20.0) =>
                stack::stack_absorption_density(polarization, a, &[Layer::new(Complex::new(n, k), d)], Complex::new(s, t), w, g, 0, z);
        }
    }
}

#[test]
fn wrong_lengths_and_integers_give_no_panic() {
    let one = Layer::new(Complex::new(2.0_f64, 0.05), 100.0);
    let substrate = Complex::new(1.5, 0.1);
    for layer in [0, 1, 2, usize::MAX] {
        run("stack_layer_absorptance", &[], || {
            stack::stack_layer_absorptance(
                Polarization::S,
                1.0,
                &[one],
                substrate,
                550.0,
                0.2,
                layer,
            )
        });
        run("stack_flux_at", &[], || {
            stack::stack_flux_at(
                Polarization::S,
                1.0,
                &[one],
                substrate,
                550.0,
                0.2,
                layer,
                20.0,
            )
        });
        run("stack_absorption_density", &[], || {
            stack::stack_absorption_density(
                Polarization::P,
                1.0,
                &[one],
                substrate,
                550.0,
                0.2,
                layer,
                20.0,
            )
        });
    }
    for length in [0, 1, 2, 3, 5] {
        let mut out = vec![0.0_f64; length];
        run("stack_layer_absorptances", &[], || {
            stack::stack_layer_absorptances(
                Polarization::S,
                1.0,
                &[one],
                substrate,
                550.0,
                0.2,
                &mut out,
            )
        });
        run("stack_layer_absorptances", &[], || {
            stack::stack_layer_absorptances(
                Polarization::S,
                1.0,
                &[],
                substrate,
                550.0,
                0.2,
                &mut out,
            )
        });
    }
}

#[test]
fn wrong_list_lengths_give_no_panic() {
    let one = Layer::new(Complex::new(2.0_f64, 0.05), 100.0);
    let substrate = Complex::new(1.5, 0.1);
    for length in [0, 1, 2, 3, 4] {
        let list = vec![0.5_f64; length];
        run("tristimulus", &[], || {
            tristimulus(&list, &[0.3; 3], &[0.3; 3], &[0.3; 3])
        });
        run("tristimulus", &[], || {
            tristimulus(&[0.5; 3], &list, &[0.3; 3], &[0.3; 3])
        });
        run("tristimulus", &[], || {
            tristimulus(&[0.5; 3], &[0.3; 3], &list, &list)
        });
    }
    let empty: [Layer<f64>; 0] = [];
    for polarization in [Polarization::S, Polarization::P] {
        run("stack_reflectance", &[], || {
            stack_reflectance(polarization, 1.0, &empty, substrate, 550.0, 0.2)
        });
        run("incoherent_stack_reflectance", &[], || {
            incoherent::incoherent_stack_reflectance(polarization, 1.0, &empty, 1.5, 550.0, 0.2)
        });
        run("stack_ellipsometric_angles", &[], || {
            ellipsometry::stack_ellipsometric_angles(1.0, &empty, substrate, 550.0, 0.2)
        });
    }
}
