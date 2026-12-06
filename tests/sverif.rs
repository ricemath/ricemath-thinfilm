//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and edge
//! tests of the statements of docs/sverif/dod.md. Expected values are closed forms or the
//! generated file; no reference value is typed here.

#[cfg(test)]
mod common;

use ricemath_thinfilm::angles::{brewster_angle, critical_angle, refraction_angle};
use ricemath_thinfilm::film::{film_reflectance, film_transmittance};
use ricemath_thinfilm::interface::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
};
use ricemath_thinfilm::quarterwave::bragg_bandwidth;
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};
use std::fs;

fn fresh<T: Float>() -> usize {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).unwrap();
    let mut n = 0;
    let mut bad = Vec::new();
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 7, "malformed fresh row: {l}");
        if f[4]
            != if T::MANTISSA_DIGITS == 53 {
                "f64"
            } else {
                "f32"
            }
        {
            continue;
        }
        let a = common::args::<T>(f[2]);
        let c = common::complex::<T>;
        let lay = common::layer::<T>;
        let r = match f[0] {
            "fresnel_reflection" => {
                fresnel_reflection(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
                    .map(|z| common::part(f[1], z))
            }
            "fresnel_transmission" => {
                fresnel_transmission(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
                    .map(|z| common::part(f[1], z))
            }
            "interface_reflectance" => {
                interface_reflectance(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
            }
            "interface_transmittance" => {
                interface_transmittance(common::pol(f[1]), c(&a[0..2]), c(&a[2..4]), a[4])
            }
            "film_reflectance" => film_reflectance(
                common::pol(f[1]),
                a[0],
                lay(&a[1..4]),
                c(&a[4..6]),
                a[6],
                a[7],
            ),
            "film_transmittance" => film_transmittance(
                common::pol(f[1]),
                a[0],
                lay(&a[1..4]),
                c(&a[4..6]),
                a[6],
                a[7],
            ),
            "brewster_angle" => brewster_angle(a[0], a[1]),
            "critical_angle" => critical_angle(a[0], a[1]),
            "refraction_angle" => refraction_angle(a[0], a[1], a[2]),
            "bragg_bandwidth" => bragg_bandwidth(a[0], a[1]),
            name => panic!("unhandled fresh-point function: {name}"),
        };
        if f[3] == "NoValue" {
            assert!(matches!(r, Err(Error::NoValue { .. })), "{l}: {r:?}");
            n += 1;
            continue;
        }
        let o = common::num(f[3]);
        let y = r.map_or(f64::NAN, Float::to_f64);
        let bound = common::num(f[6]) * common::eps::<T>() * common::num(f[5]);
        if !common::within((y - o).abs(), bound) {
            bad.push(format!("{} {} {}: {y} vs {o}", f[0], f[1], f[2]));
        }
        n += 1;
    }
    eprintln!("fresh {}: {n} rows", T::MANTISSA_DIGITS);
    assert!(bad.is_empty(), "failed rows: {bad:?}");
    n
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() > 0);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() > 0);
}

#[test]
fn brewster_equal_media_is_quarter_pi() {
    let a = brewster_angle(1.3_f64, 1.3).unwrap();
    assert!((a - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
}

#[test]
fn critical_angle_no_value_when_not_denser_to_rarer() {
    assert!(matches!(
        critical_angle(1.0_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        critical_angle(1.5_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    let a = critical_angle(1.5_f64, 1.0).unwrap();
    assert!((a - (1.0_f64 / 1.5).asin()).abs() < 1e-15);
}

#[test]
fn refraction_beyond_critical_is_no_value_and_right_angle_is_invalid() {
    assert!(matches!(
        refraction_angle(1.5_f64, 1.0, 0.8),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        refraction_angle(1.0_f64, 1.5, core::f64::consts::FRAC_PI_2),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(
        refraction_angle(1.0_f64, 1.5, 0.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn normal_incidence_reflectance_closed_form() {
    let (n1, n2) = (1.0_f64, 1.52_f64);
    let want = ((n1 - n2) / (n1 + n2)).powi(2);
    for p in [Polarization::S, Polarization::P] {
        let r =
            interface_reflectance(p, Complex::new(n1, 0.0), Complex::new(n2, 0.0), 0.0).unwrap();
        assert!((r - want).abs() < 1e-15, "{p:?}");
    }
}

#[test]
fn lossless_interface_conserves_energy() {
    for p in [Polarization::S, Polarization::P] {
        let (a, b) = (Complex::new(1.0_f64, 0.0), Complex::new(1.7, 0.0));
        let r = interface_reflectance(p, a, b, 0.9).unwrap();
        let t = interface_transmittance(p, a, b, 0.9).unwrap();
        assert!((r + t - 1.0).abs() < 1e-14);
    }
}

#[test]
fn zero_thickness_film_is_the_bare_interface() {
    let film = Layer::new(Complex::new(1.38_f64, 0.0), 0.0);
    let sub = Complex::new(1.52, 0.0);
    for p in [Polarization::S, Polarization::P] {
        let f = film_reflectance(p, 1.0, film, sub, 550.0, 0.5).unwrap();
        let i = interface_reflectance(p, Complex::new(1.0, 0.0), sub, 0.5_f64.sin()).unwrap();
        assert!((f - i).abs() < 1e-14, "{p:?} film {f} interface {i}");
    }
}

#[test]
fn film_rejects_negative_thickness_and_zero_wavelength() {
    let sub = Complex::new(1.52_f64, 0.0);
    let neg = Layer::new(Complex::new(1.38, 0.0), -1.0);
    let ok = Layer::new(Complex::new(1.38, 0.0), 100.0);
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, neg, sub, 550.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, ok, sub, 0.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        film_reflectance(Polarization::S, 1.0, ok, sub, f64::NAN, 0.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn bragg_bandwidth_equal_indices_is_zero() {
    assert_eq!(
        bragg_bandwidth(1.7_f64, 1.7).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}

type Signature0<T> = fn(T, T) -> Result<T, Error>;
type Signature1<T> = fn(T, T, T) -> Result<T, Error>;
type Signature2<T> = fn(T, T, T, T, T) -> Result<[T; 2], Error>;
type Signature3<T> = fn(&[T], &[T], &[T], &[T]) -> Result<[T; 3], Error>;
type Signature4<T> = fn([T; 3]) -> Result<[T; 2], Error>;
type Signature5<T> = fn([T; 3], [T; 3]) -> Result<[T; 3], Error>;
type Signature6<T> = fn([T; 3]) -> Result<[T; 3], Error>;
type Signature7<T> = fn([T; 3], [T; 3]) -> Result<T, Error>;
type Signature8<T> = fn(T, &[Layer<T>], Complex<T>, T, T) -> Result<[T; 2], Error>;
type Signature9<T> = fn(T, T) -> Result<Complex<T>, Error>;
type Signature10<T> = fn(T, T) -> Result<[T; 3], Error>;
type Signature11<T> = fn(T, T, T, T) -> Result<Complex<T>, Error>;
type Signature12<T> = fn(Complex<T>, Complex<T>) -> Result<[T; 2], Error>;
type Signature13<T> = fn(Complex<T>, Complex<T>, T, T) -> Result<Complex<T>, Error>;
type Signature14<T> = fn(Polarization, T, Layer<T>, Complex<T>, T, T) -> Result<Complex<T>, Error>;
type Signature15<T> = fn(Polarization, T, Layer<T>, Complex<T>, T, T) -> Result<T, Error>;
type Signature16<T> = fn(T, Layer<T>, T, T) -> Result<Complex<T>, Error>;
type Signature17<T> = fn(T, T, T, T, T) -> Result<T, Error>;
type Signature18<T> = fn(Polarization, T, &[Layer<T>], T, T, T) -> Result<T, Error>;
type Signature19<T> = fn(Layer<T>, T, T) -> Result<T, Error>;
type Signature20<T> = fn(T, T, T, T, T, T) -> Result<T, Error>;
type Signature21<T> = fn(Polarization, T, Layer<T>, T, T, T) -> Result<T, Error>;
type Signature22<T> = fn(Complex<T>, T) -> Result<Complex<T>, Error>;
type Signature23<T> = fn(Polarization, Complex<T>, Complex<T>, T) -> Result<Complex<T>, Error>;
type Signature24<T> = fn(Polarization, Complex<T>, Complex<T>, T) -> Result<T, Error>;
type Signature25<T> = fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, usize) -> Result<T, Error>;
type Signature26<T> =
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, &mut [T]) -> Result<(), Error>;
type Signature27<T> =
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, usize, T) -> Result<T, Error>;
type Signature28<T> = fn(T, T, u32, T, T) -> Result<T, Error>;
type Signature29<T> =
    fn(Polarization, Complex<T>, Complex<T>, T, T, T) -> Result<Complex<T>, Error>;
type Signature30<T> = fn(Polarization, Complex<T>, Complex<T>, T, T, T) -> Result<T, Error>;
type Signature31<T> =
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<Complex<T>, Error>;
type Signature32<T> = fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<T, Error>;
type Signature33<T> = fn(T, T, T) -> Result<[T; 2], Error>;
type Signature34<T> = fn(T, T, T, T) -> Result<T, Error>;

fn signatures_0<T: Float>() {
    let _: Signature0<T> = brewster_angle::<T>;
    let _: Signature0<T> = critical_angle::<T>;
    let _: Signature1<T> = refraction_angle::<T>;
    let _: Signature0<T> = ricemath_thinfilm::quarterwave::ideal_ar_index::<T>;
    let _: Signature1<T> = ricemath_thinfilm::quarterwave::quarter_wave_ar_reflectance::<T>;
    let _: Signature2<T> = ricemath_thinfilm::quarterwave::v_coat_thicknesses::<T>;
    let _: Signature3<T> = ricemath_thinfilm::color::tristimulus::<T>;
    let _: Signature4<T> = ricemath_thinfilm::color::chromaticity::<T>;
    let _: Signature5<T> = ricemath_thinfilm::color::cielab::<T>;
    let _: Signature5<T> = ricemath_thinfilm::color::xyz_from_cielab::<T>;
    let _: Signature6<T> = ricemath_thinfilm::color::cielch::<T>;
    let _: Signature7<T> = ricemath_thinfilm::color::delta_e76::<T>;
    let _: Signature7<T> = ricemath_thinfilm::color::delta_e2000::<T>;
    let _: Signature8<T> = ricemath_thinfilm::ellipsometry::stack_ellipsometric_angles::<T>;
    let _: Signature9<T> = ricemath_thinfilm::ellipsometry::rho_from_angles::<T>;
    let _: Signature10<T> = ricemath_thinfilm::ellipsometry::ellipsometric_nsc::<T>;
    let _: Signature11<T> = ricemath_thinfilm::ellipsometry::pseudo_dielectric_from_angles::<T>;
    let _: Signature12<T> = ricemath_thinfilm::ellipsometry::ellipsometric_angles::<T>;
    let _: Signature13<T> = ricemath_thinfilm::ellipsometry::pseudo_dielectric::<T>;
    let _: Signature14<T> = ricemath_thinfilm::film::film_reflection::<T>;
    let _: Signature14<T> = ricemath_thinfilm::film::film_transmission::<T>;
    let _: Signature15<T> = film_reflectance::<T>;
    let _: Signature15<T> = film_transmittance::<T>;
    let _: Signature16<T> = ricemath_thinfilm::film::film_phase_thickness::<T>;
    let _: Signature17<T> = ricemath_thinfilm::film::film_extremum_wavelength::<T>;
    let _: Signature17<T> = ricemath_thinfilm::film::film_thickness_from_fringes::<T>;
    let _: Signature18<T> = ricemath_thinfilm::incoherent::incoherent_stack_reflectance::<T>;
    let _: Signature18<T> = ricemath_thinfilm::incoherent::incoherent_stack_transmittance::<T>;
    let _: Signature18<T> = ricemath_thinfilm::incoherent::incoherent_stack_absorptance::<T>;
}

fn signatures_1<T: Float>() {
    let _: Signature19<T> = ricemath_thinfilm::incoherent::internal_transmittance::<T>;
    let _: Signature20<T> = ricemath_thinfilm::incoherent::cascade_reflectance::<T>;
    let _: Signature17<T> = ricemath_thinfilm::incoherent::cascade_transmittance::<T>;
    let _: Signature21<T> = ricemath_thinfilm::incoherent::slab_reflectance::<T>;
    let _: Signature21<T> = ricemath_thinfilm::incoherent::slab_transmittance::<T>;
    let _: Signature22<T> = ricemath_thinfilm::interface::normal_index::<T>;
    let _: Signature23<T> = fresnel_reflection::<T>;
    let _: Signature23<T> = fresnel_transmission::<T>;
    let _: Signature24<T> = interface_reflectance::<T>;
    let _: Signature24<T> = interface_transmittance::<T>;
    let _: Signature25<T> = ricemath_thinfilm::stack::stack_layer_absorptance::<T>;
    let _: Signature26<T> = ricemath_thinfilm::stack::stack_layer_absorptances::<T>;
    let _: Signature27<T> = ricemath_thinfilm::stack::stack_flux_at::<T>;
    let _: Signature27<T> = ricemath_thinfilm::stack::stack_absorption_density::<T>;
    let _: Signature1<T> = ricemath_thinfilm::quarterwave::quarter_wave_thickness::<T>;
    let _: Signature28<T> = ricemath_thinfilm::quarterwave::bragg_reflectance::<T>;
    let _: Signature0<T> = bragg_bandwidth::<T>;
    let _: Signature29<T> = ricemath_thinfilm::interface::rough_reflection::<T>;
    let _: Signature29<T> = ricemath_thinfilm::interface::debye_waller_reflection::<T>;
    let _: Signature29<T> = ricemath_thinfilm::interface::rough_transmission::<T>;
    let _: Signature30<T> = ricemath_thinfilm::interface::rough_interface_reflectance::<T>;
    let _: Signature31<T> = ricemath_thinfilm::stack::stack_reflection::<T>;
    let _: Signature31<T> = ricemath_thinfilm::stack::stack_transmission::<T>;
    let _: Signature32<T> = ricemath_thinfilm::stack::stack_reflectance::<T>;
    let _: Signature32<T> = ricemath_thinfilm::stack::stack_transmittance::<T>;
    let _: Signature32<T> = ricemath_thinfilm::stack::stack_absorptance::<T>;
    let _: Signature33<T> = ricemath_thinfilm::angles::tir_phase_shifts::<T>;
    let _: Signature1<T> = ricemath_thinfilm::angles::tir_phase_difference::<T>;
    let _: Signature34<T> = ricemath_thinfilm::angles::penetration_depth::<T>;
}

#[test]
fn all_spec_signatures_in_both_precisions() {
    signatures_0::<f64>();
    signatures_0::<f32>();
    signatures_1::<f64>();
    signatures_1::<f32>();
    assert_eq!(ricemath_thinfilm::VERSION, env!("CARGO_PKG_VERSION"));
}

#[test]
#[ignore = "F2 / D2.17: sqrt overflows a representable root at MAX"]
fn finding_complex_sqrt_large_finite() {
    let root = Complex::new(f64::MAX, 0.0).sqrt();
    assert!(root.is_finite());
    assert!(common::close(root.re, f64::MAX.sqrt(), 4.0));
}

#[test]
#[ignore = "F3 / D3.6: critical angle loses scale invariance at large indices"]
fn finding_critical_angle_large_indices() {
    let angle = critical_angle(f64::MAX, f64::MAX / 2.0).unwrap();
    assert!(common::close(angle, (0.5_f64).asin(), 8.0));
}

#[test]
#[ignore = "F4 / D3.11: zero pairs with extreme high/low produces NoValue"]
fn finding_zero_pairs_extreme_ratio() {
    let r =
        ricemath_thinfilm::quarterwave::bragg_reflectance(f64::MAX, f64::MIN_POSITIVE, 0, 1.0, 1.5)
            .unwrap();
    let amplitude = (1.0_f64 - 1.5) / (1.0 + 1.5);
    assert!(common::close(r, amplitude * amplitude, 8.0));
}

#[test]
#[ignore = "F5 / D6.3: normal_index has no explicit f32 computation rule"]
fn finding_missing_f32_documentation() {
    let source = include_str!("../src/interface.rs");
    let doc = source
        .split("pub fn normal_index")
        .next()
        .unwrap()
        .rsplit("/// The normal index")
        .next()
        .unwrap();
    assert!(doc.contains("f32"));
}

#[test]
#[ignore = "F6 / D2 and D7.5: fresh numerical inventory does not cover all specs"]
fn finding_fresh_inventory_covers_specs() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let names: std::collections::BTreeSet<_> = text
        .lines()
        .skip(2)
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    let mut missing = Vec::new();
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text.lines().filter(|line| line.starts_with("functions: [")) {
            for name in line
                .trim_start_matches("functions: [")
                .trim_end_matches(']')
                .split(", ")
            {
                if !names.contains(name) {
                    missing.push(name.to_owned());
                }
            }
        }
    }
    assert!(missing.is_empty(), "missing fresh functions: {missing:?}");
}

#[test]
#[ignore = "F7 / D6.4: VERSION lacks a compiling example"]
fn finding_version_example() {
    let source = include_str!("../src/lib.rs");
    let doc = source
        .split("pub const VERSION")
        .next()
        .unwrap()
        .rsplit("/// The crate version")
        .next()
        .unwrap();
    assert!(doc.contains("```"));
}

#[test]
#[ignore = "F8 / D6.7: root inventory still says all 30 functions"]
fn finding_current_public_inventory_documentation() {
    assert!(!include_str!("../src/lib.rs").contains("All 30 functions"));
}

#[test]
fn mirror_monotonicity_requires_the_admittance_condition() {
    use ricemath_thinfilm::quarterwave::bragg_reflectance;
    let bare = bragg_reflectance(1.2_f64, 1.0, 0, 1.0, 0.5).unwrap();
    let one = bragg_reflectance(1.2_f64, 1.0, 1, 1.0, 0.5).unwrap();
    assert!(one < bare);
}

#[test]
fn error_variants_have_fields_and_select_first_input() {
    let err = brewster_angle(0.0_f64, f64::NAN).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "incident", reason } if !reason.is_empty()));
    let err = critical_angle(1.0_f64, 1.5).unwrap_err();
    assert!(matches!(err, Error::NoValue { reason } if !reason.is_empty()));
    let object: &dyn core::error::Error = &err;
    assert!(object.to_string().contains("no value"));
}

#[test]
#[ignore = "F9 / D6.2: normal_index rustdoc lacks per-item citation/read status"]
fn finding_per_item_provenance() {
    let source = include_str!("../src/interface.rs");
    let doc = source
        .split("pub fn normal_index")
        .next()
        .unwrap()
        .rsplit("/// The normal index")
        .next()
        .unwrap();
    assert!(doc.contains("read") && doc.contains("missing"));
}

#[test]
#[ignore = "F10 / D7.1: some spec tests do not include the required common helpers"]
fn finding_every_spec_test_uses_common_helpers() {
    for source in [
        include_str!("tir.rs"),
        include_str!("ar_design.rs"),
        include_str!("color2.rs"),
    ] {
        assert!(source.contains("mod common;"));
    }
}

#[test]
#[ignore = "F11 / D7.4: fresh generator does not record a second independent route"]
fn finding_fresh_second_route() {
    let header = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .nth(1)
        .unwrap();
    assert!(header.split('\t').any(|column| column == "s"));
}

#[test]
#[ignore = "F12 / D3.17: matched-index V-coat has physical solutions but returns NoValue"]
fn finding_matched_index_v_coat() {
    let thicknesses =
        ricemath_thinfilm::quarterwave::v_coat_thicknesses(1.0_f64, 1.0, 1.0, 1.0, 550.0).unwrap();
    assert!(thicknesses.into_iter().all(|d| d > 0.0 && d <= 550.0 / 4.0));
}

#[test]
fn input_boundaries_and_error_order_in_both_precisions() {
    for bad in [
        0.0_f64,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        for error in [
            brewster_angle(bad, f64::NAN),
            critical_angle(bad, f64::NAN),
            refraction_angle(bad, f64::NAN, f64::NAN),
        ] {
            assert!(matches!(
                error,
                Err(Error::InvalidInput {
                    name: "incident",
                    ..
                })
            ));
        }
    }
    for bad in [
        0.0_f32,
        -0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        for error in [
            brewster_angle(bad, f32::NAN),
            critical_angle(bad, f32::NAN),
            refraction_angle(bad, f32::NAN, f32::NAN),
        ] {
            assert!(matches!(
                error,
                Err(Error::InvalidInput {
                    name: "incident",
                    ..
                })
            ));
        }
    }
    for xi in [
        f64::from_bits(1.5_f64.to_bits() - 1),
        1.5,
        f64::from_bits(1.5_f64.to_bits() + 1),
    ] {
        let q = ricemath_thinfilm::normal_index(Complex::real(1.5_f64), xi).unwrap();
        assert!(q.re >= 0.0 && q.im >= 0.0 && q.is_finite());
        if xi < 1.5 {
            assert!(q.re > 0.0);
        }
        if xi > 1.5 {
            assert!(q.im > 0.0);
        }
    }
    let half_pi = core::f64::consts::FRAC_PI_2;
    assert!(refraction_angle(1.0_f64, 1.5, f64::from_bits(half_pi.to_bits() - 1)).is_ok());
    assert!(matches!(
        refraction_angle(1.0_f64, 1.5, half_pi),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
}
