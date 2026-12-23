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
use ricemath_thinfilm::{
    angles, color, ellipsometry, film, incoherent, interface, quarterwave, stack,
};
use std::fs;

type Fresh<T> = Option<Result<T, Error>>;

struct Ctx<T: Float> {
    pol: Polarization,
    component: usize,
    layer: usize,
    end: usize,
    layers: Vec<Layer<T>>,
}

fn fresh_result<T: Float>(name: &str, v: &str, a: &[T]) -> Result<T, Error> {
    let component = match v {
        "im" | "delta" | "y" | "a" | "c" | "inner" | "p" => 1,
        "z" | "b" | "h" => 2,
        "s" if name == "ellipsometric_nsc" => 2,
        _ => 0,
    };
    let layer = v
        .split('.')
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let end = if name == "stack_flux_at" || name == "stack_absorption_density" {
        a.len() - 5
    } else {
        a.len().saturating_sub(4)
    };
    let layers = if name.starts_with("stack_") {
        common::layers(&a[1..end])
    } else {
        Vec::new()
    };
    let x = Ctx {
        pol: if v.split('.').next() == Some("p") {
            Polarization::P
        } else {
            Polarization::S
        },
        component,
        layer,
        end,
        layers,
    };
    fresh_interface(name, v, a, &x)
        .or_else(|| fresh_stack(name, v, a, &x))
        .or_else(|| fresh_stack_layers(name, v, a, &x))
        .or_else(|| fresh_incoherent(name, a, &x))
        .or_else(|| fresh_ellipsometry(name, v, a, &x))
        .or_else(|| fresh_other(name, v, a, &x))
        .unwrap_or_else(|| panic!("unhandled fresh-point function: {name}"))
}

fn fresh_interface<T: Float>(name: &str, v: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let c = common::complex::<T>;
    let lay = common::layer::<T>;
    let pol = x.pol;
    Some(match name {
        "normal_index" => interface::normal_index(c(&a[..2]), a[2]).map(|z| common::part(v, z)),
        "fresnel_reflection" => {
            fresnel_reflection(pol, c(&a[..2]), c(&a[2..4]), a[4]).map(|z| common::part(v, z))
        }
        "fresnel_transmission" => {
            fresnel_transmission(pol, c(&a[..2]), c(&a[2..4]), a[4]).map(|z| common::part(v, z))
        }
        "rough_reflection" => {
            interface::rough_reflection(pol, c(&a[..2]), c(&a[2..4]), a[4], a[5], a[6])
                .map(|z| common::part(v, z))
        }
        "debye_waller_reflection" => {
            interface::debye_waller_reflection(pol, c(&a[..2]), c(&a[2..4]), a[4], a[5], a[6])
                .map(|z| common::part(v, z))
        }
        "rough_transmission" => {
            interface::rough_transmission(pol, c(&a[..2]), c(&a[2..4]), a[4], a[5], a[6])
                .map(|z| common::part(v, z))
        }
        "rough_interface_reflectance" => {
            interface::rough_interface_reflectance(pol, c(&a[..2]), c(&a[2..4]), a[4], a[5], a[6])
        }
        "interface_reflectance" => interface_reflectance(pol, c(&a[..2]), c(&a[2..4]), a[4]),
        "interface_transmittance" => interface_transmittance(pol, c(&a[..2]), c(&a[2..4]), a[4]),
        "film_reflection" => {
            film::film_reflection(pol, a[0], lay(&a[1..4]), c(&a[4..6]), a[6], a[7])
                .map(|z| common::part(v, z))
        }
        "film_transmission" => {
            film::film_transmission(pol, a[0], lay(&a[1..4]), c(&a[4..6]), a[6], a[7])
                .map(|z| common::part(v, z))
        }
        "film_reflectance" => film_reflectance(pol, a[0], lay(&a[1..4]), c(&a[4..6]), a[6], a[7]),
        "film_transmittance" => {
            film_transmittance(pol, a[0], lay(&a[1..4]), c(&a[4..6]), a[6], a[7])
        }
        _ => return None,
    })
}

fn fresh_stack<T: Float>(name: &str, v: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let c = common::complex::<T>;
    let (pol, end, layers) = (x.pol, x.end, &x.layers);
    Some(match name {
        "stack_reflection" => stack::stack_reflection(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        )
        .map(|z| common::part(v, z)),
        "stack_transmission" => stack::stack_transmission(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        )
        .map(|z| common::part(v, z)),
        "stack_reflectance" => stack::stack_reflectance(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        ),
        "stack_transmittance" => stack::stack_transmittance(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        ),
        "stack_absorptance" => stack::stack_absorptance(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        ),
        _ => return None,
    })
}

fn fresh_stack_layers<T: Float>(name: &str, v: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let c = common::complex::<T>;
    let (pol, end, layers, layer, component) = (x.pol, x.end, &x.layers, x.layer, x.component);
    let _ = v;
    Some(match name {
        "stack_layer_absorptance" => stack::stack_layer_absorptance(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
            layer,
        ),
        "stack_flux_at" => stack::stack_flux_at(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
            layer,
            a[a.len() - 1],
        ),
        "stack_absorption_density" => stack::stack_absorption_density(
            pol,
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
            layer,
            a[a.len() - 1],
        ),
        "stack_layer_absorptances" => {
            let mut out = vec![T::ZERO; layers.len()];
            stack::stack_layer_absorptances(
                pol,
                a[0],
                layers,
                c(&a[end..end + 2]),
                a[end + 2],
                a[end + 3],
                &mut out,
            )
            .map(|()| out[layer])
        }
        "stack_ellipsometric_angles" => ellipsometry::stack_ellipsometric_angles(
            a[0],
            layers,
            c(&a[end..end + 2]),
            a[end + 2],
            a[end + 3],
        )
        .map(|values| values[component]),
        _ => return None,
    })
}

fn fresh_incoherent<T: Float>(name: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let lay = common::layer::<T>;
    let pol = x.pol;
    Some(match name {
        "internal_transmittance" => incoherent::internal_transmittance(lay(&a[..3]), a[3], a[4]),
        "cascade_reflectance" => {
            incoherent::cascade_reflectance(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "cascade_transmittance" => incoherent::cascade_transmittance(a[0], a[1], a[2], a[3], a[4]),
        "slab_reflectance" => {
            incoherent::slab_reflectance(pol, a[0], lay(&a[1..4]), a[4], a[5], a[6])
        }
        "slab_transmittance" => {
            incoherent::slab_transmittance(pol, a[0], lay(&a[1..4]), a[4], a[5], a[6])
        }
        "incoherent_stack_reflectance" => incoherent::incoherent_stack_reflectance(
            pol,
            a[0],
            &common::layers(&a[1..a.len() - 3]),
            a[a.len() - 3],
            a[a.len() - 2],
            a[a.len() - 1],
        ),
        "incoherent_stack_transmittance" => incoherent::incoherent_stack_transmittance(
            pol,
            a[0],
            &common::layers(&a[1..a.len() - 3]),
            a[a.len() - 3],
            a[a.len() - 2],
            a[a.len() - 1],
        ),
        "incoherent_stack_absorptance" => incoherent::incoherent_stack_absorptance(
            pol,
            a[0],
            &common::layers(&a[1..a.len() - 3]),
            a[a.len() - 3],
            a[a.len() - 2],
            a[a.len() - 1],
        ),
        _ => return None,
    })
}

fn fresh_ellipsometry<T: Float>(name: &str, v: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let c = common::complex::<T>;
    let component = x.component;
    Some(match name {
        "ellipsometric_angles" => ellipsometry::ellipsometric_angles(c(&a[..2]), c(&a[2..4]))
            .map(|values| values[component]),
        "pseudo_dielectric" => ellipsometry::pseudo_dielectric(c(&a[..2]), c(&a[2..4]), a[4], a[5])
            .map(|z| common::part(v, z)),
        "rho_from_angles" => ellipsometry::rho_from_angles(a[0], a[1]).map(|z| common::part(v, z)),
        "ellipsometric_nsc" => {
            ellipsometry::ellipsometric_nsc(a[0], a[1]).map(|values| values[component])
        }
        "pseudo_dielectric_from_angles" => {
            ellipsometry::pseudo_dielectric_from_angles(a[0], a[1], a[2], a[3])
                .map(|z| common::part(v, z))
        }
        _ => return None,
    })
}

fn fresh_other<T: Float>(name: &str, v: &str, a: &[T], x: &Ctx<T>) -> Fresh<T> {
    let lay = common::layer::<T>;
    let component = x.component;
    Some(match name {
        "brewster_angle" => brewster_angle(a[0], a[1]),
        "critical_angle" => critical_angle(a[0], a[1]),
        "refraction_angle" => refraction_angle(a[0], a[1], a[2]),
        "tir_phase_difference" => angles::tir_phase_difference(a[0], a[1], a[2]),
        "tir_phase_shifts" => {
            angles::tir_phase_shifts(a[0], a[1], a[2]).map(|values| values[component])
        }
        "penetration_depth" => angles::penetration_depth(a[0], a[1], a[2], a[3]),
        "bragg_bandwidth" => bragg_bandwidth(a[0], a[1]),
        "ideal_ar_index" => quarterwave::ideal_ar_index(a[0], a[1]),
        "quarter_wave_thickness" => quarterwave::quarter_wave_thickness(a[0], a[1], a[2]),
        "quarter_wave_ar_reflectance" => quarterwave::quarter_wave_ar_reflectance(a[0], a[1], a[2]),
        "bragg_reflectance" => {
            quarterwave::bragg_reflectance(a[0], a[1], common::count(a[2]), a[3], a[4])
        }
        "v_coat_thicknesses" => quarterwave::v_coat_thicknesses(a[0], a[1], a[2], a[3], a[4])
            .map(|values| values[component]),
        "film_phase_thickness" => {
            film::film_phase_thickness(a[0], lay(&a[1..4]), a[4], a[5]).map(|z| common::part(v, z))
        }
        "film_extremum_wavelength" => film::film_extremum_wavelength(a[0], a[1], a[2], a[3], a[4]),
        "film_thickness_from_fringes" => {
            film::film_thickness_from_fringes(a[0], a[1], a[2], a[3], a[4])
        }
        "chromaticity" => color::chromaticity([a[0], a[1], a[2]]).map(|values| values[component]),
        "cielch" => color::cielch([a[0], a[1], a[2]]).map(|values| values[component]),
        "cielab" => {
            color::cielab([a[0], a[1], a[2]], [a[3], a[4], a[5]]).map(|values| values[component])
        }
        "xyz_from_cielab" => color::xyz_from_cielab([a[0], a[1], a[2]], [a[3], a[4], a[5]])
            .map(|values| values[component]),
        "delta_e76" => color::delta_e76([a[0], a[1], a[2]], [a[3], a[4], a[5]]),
        "delta_e2000" => color::delta_e2000([a[0], a[1], a[2]], [a[3], a[4], a[5]]),
        "tristimulus" => {
            let q = common::quarters(a);
            color::tristimulus(q[0], q[1], q[2], q[3]).map(|values| values[component])
        }
        _ => return None,
    })
}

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
        assert_eq!(f.len(), 8, "malformed fresh row: {l}");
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
        let r = fresh_result(f[0], f[1], &a);
        if f[3] == "NoValue" {
            assert!(matches!(r, Err(Error::NoValue { .. })), "{l}: {r:?}");
            assert_eq!(f[7], "NoValue", "S must independently agree on NoValue");
            n += 1;
            continue;
        }
        let o = common::num(f[3]);
        let second = common::num(f[7]);
        assert!(o.is_finite() && second.is_finite());
        let y = r.map_or(f64::NAN, Float::to_f64);
        let bound = common::num(f[6]) * common::eps::<T>() * common::num(f[5]);
        assert!(
            common::within((second - o).abs(), 1e-35 * common::num(f[5])),
            "O/S: {l}"
        );
        if !common::within((y - o).abs(), bound) || !common::within((y - second).abs(), bound) {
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

#[test]
fn finding_complex_sqrt_large_finite() {
    let root = Complex::new(f64::MAX, 0.0).sqrt();
    assert!(root.is_finite());
    assert!(common::close(root.re, f64::MAX.sqrt(), 4.0));
    large_complex_roots::<f64>();
    large_complex_roots::<f32>();
}

#[test]
fn finding_critical_angle_large_indices() {
    let angle = critical_angle(f64::MAX, f64::MAX / 2.0).unwrap();
    assert!(angle.to_bits().abs_diff((0.5_f64).asin().to_bits()) <= 8);
    extreme_critical_angles::<f64>();
    extreme_critical_angles::<f32>();
}

#[test]
fn finding_zero_pairs_extreme_ratio() {
    let r = quarterwave::bragg_reflectance(f64::MAX, f64::MIN_POSITIVE, 0, 1.0, 1.5).unwrap();
    let amplitude = (1.0_f64 - 1.5) / (1.0 + 1.5);
    assert!(common::close(r, amplitude * amplitude, 8.0));
    zero_pairs_ignore_layer_ratio::<f64>();
    zero_pairs_ignore_layer_ratio::<f32>();
}

#[test]
fn finding_matched_index_v_coat() {
    let thicknesses = quarterwave::v_coat_thicknesses(1.0_f64, 1.0, 1.0, 1.0, 550.0).unwrap();
    assert!(thicknesses.into_iter().all(|d| d > 0.0 && d <= 550.0 / 4.0));
    matched_v_coat_is_reflectionless::<f64>();
    matched_v_coat_is_reflectionless::<f32>();
}

// Given large components in every quadrant, the finite principal root squares back to the input.
fn large_complex_roots<T: Float>() {
    for (re, im) in [
        (T::MAX, T::ZERO),
        (T::MAX, -T::ZERO),
        (-T::MAX, T::ZERO),
        (-T::MAX, -T::ZERO),
        (T::MAX, T::MAX),
        (-T::MAX, T::MAX),
        (T::MAX, -T::MAX),
        (-T::MAX, -T::MAX),
        (T::MAX, T::MIN_POSITIVE),
    ] {
        let root = Complex::new(re, im).sqrt();
        assert!(
            root.is_finite() && root.re >= T::ZERO,
            "{re} {im}: {root:?}"
        );
        assert_eq!(root.im.is_sign_negative(), im.is_sign_negative());
        let scaled = root.scale(T::ONE / T::MAX.sqrt());
        let squared = scaled * scaled;
        assert!(common::close(squared.re, re / T::MAX, 8.0));
        assert!(common::close(squared.im, im / T::MAX, 8.0));
    }
}

// Given the same ratio at extreme scales, critical angles retain the ratio's angle.
fn extreme_critical_angles<T: Float>() {
    for incident in [T::MAX, T::MIN_POSITIVE, T::MIN_POSITIVE.sqrt()] {
        let angle = critical_angle(incident, incident * T::HALF).unwrap();
        assert!(common::close(angle, T::HALF.asin(), 8.0));
    }
    let smallest = T::MIN_POSITIVE * T::EPSILON;
    let angle = critical_angle(smallest * T::TWO, smallest).unwrap();
    assert!(common::close(angle, T::HALF.asin(), 8.0));
    let transmitted = T::MAX * (T::ONE - T::EPSILON);
    let angle = critical_angle(T::MAX, transmitted).unwrap();
    assert!(common::close(angle, (transmitted / T::MAX).asin(), 8.0));
}

// Given no pairs, both extreme layer orderings reduce to the scaled bare interface.
fn zero_pairs_ignore_layer_ratio<T: Float>() {
    for (high, low) in [(T::MAX, T::MIN_POSITIVE), (T::MIN_POSITIVE, T::MAX)] {
        for (ambient, substrate) in [
            (T::ONE, T::from_f64(1.5)),
            (T::MAX, T::MAX * T::HALF),
            (T::MIN_POSITIVE, T::MIN_POSITIVE * T::TWO),
            (T::ONE, T::ONE),
        ] {
            let ratio = substrate / ambient;
            let amplitude = (T::ONE - ratio) / (T::ONE + ratio);
            let got = quarterwave::bragg_reflectance(high, low, 0, ambient, substrate).unwrap();
            assert!(common::close(got, amplitude * amplitude, 8.0));
        }
    }
    assert!(matches!(
        quarterwave::bragg_reflectance(T::ZERO, T::ONE, 0, T::ONE, T::ONE),
        Err(Error::InvalidInput { name: "high", .. })
    ));
}

// Given matched indices, returned positive phases produce zero reflection in a real stack.
fn matched_v_coat_is_reflectionless<T: Float>() {
    let wavelength = T::from_f64(550.0);
    for index in [T::ONE, T::from_f64(1.5), T::TWO] {
        let thicknesses =
            quarterwave::v_coat_thicknesses(index, index, index, index, wavelength).unwrap();
        let layers = thicknesses.map(|d| {
            assert!(d > T::ZERO && d <= wavelength / index / T::from_f64(4.0));
            Layer::new(Complex::real(index), d)
        });
        for pol in [Polarization::S, Polarization::P] {
            let reflectance = stack::stack_reflectance(
                pol,
                index,
                &layers,
                Complex::real(index),
                wavelength,
                T::ZERO,
            )
            .unwrap();
            assert!(reflectance <= T::from_f64(16.0) * T::EPSILON * T::EPSILON);
        }
    }
    assert!(matches!(
        quarterwave::v_coat_thicknesses(T::ONE, T::ONE, T::ONE, T::ONE, T::ZERO),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
}

#[test]
fn finding_missing_f32_documentation() {
    assert!(normal_index_doc().contains("f32"));
}

#[test]
fn finding_version_example() {
    {
        let doc = include_str!("../src/lib.rs")
            .split_once("pub const VERSION")
            .unwrap()
            .0
            .rsplit_once("/// The crate version")
            .unwrap()
            .1;
        assert!(doc.contains("```"));
    }
}

#[test]
fn finding_current_public_inventory_documentation() {
    assert!(!include_str!("../src/lib.rs").contains("All 30 functions"));
}

#[test]
fn finding_per_item_provenance() {
    assert!(
        ["read", "missing"]
            .iter()
            .all(|word| normal_index_doc().contains(word))
    );
}

#[test]
fn finding_every_spec_test_uses_common_helpers() {
    {
        for source in [
            include_str!("tir.rs"),
            include_str!("ar_design.rs"),
            include_str!("color2.rs"),
        ] {
            assert!(source.contains("mod common;"));
        }
    }
}

// Every declared signature is checked at both precisions by the same inventory.
macro_rules! signatures {
    ($t:ident; $($signature:ty => [$($function:path),+]),+ $(,)?) => {
        fn signatures<$t: Float>() {
            $({
                type Signature<$t> = $signature;
                $(let _: Signature<$t> = $function;)+
            })+
        }
    };
}

signatures! { T;
    fn(T, T) -> Result<T, Error> => [brewster_angle::<T>, critical_angle::<T>, quarterwave::ideal_ar_index::<T>, bragg_bandwidth::<T>],
    fn(T, T, T) -> Result<T, Error> => [refraction_angle::<T>, quarterwave::quarter_wave_ar_reflectance::<T>, quarterwave::quarter_wave_thickness::<T>, angles::tir_phase_difference::<T>],
    fn(T, T, T, T, T) -> Result<[T; 2], Error> => [quarterwave::v_coat_thicknesses::<T>],
    fn(&[T], &[T], &[T], &[T]) -> Result<[T; 3], Error> => [color::tristimulus::<T>],
    fn([T; 3]) -> Result<[T; 2], Error> => [color::chromaticity::<T>],
    fn([T; 3], [T; 3]) -> Result<[T; 3], Error> => [color::cielab::<T>, color::xyz_from_cielab::<T>],
    fn([T; 3]) -> Result<[T; 3], Error> => [color::cielch::<T>],
    fn([T; 3], [T; 3]) -> Result<T, Error> => [color::delta_e76::<T>, color::delta_e2000::<T>],
    fn(T, &[Layer<T>], Complex<T>, T, T) -> Result<[T; 2], Error> => [ellipsometry::stack_ellipsometric_angles::<T>],
    fn(T, T) -> Result<Complex<T>, Error> => [ellipsometry::rho_from_angles::<T>],
    fn(T, T) -> Result<[T; 3], Error> => [ellipsometry::ellipsometric_nsc::<T>],
    fn(T, T, T, T) -> Result<Complex<T>, Error> => [ellipsometry::pseudo_dielectric_from_angles::<T>],
    fn(Complex<T>, Complex<T>) -> Result<[T; 2], Error> => [ellipsometry::ellipsometric_angles::<T>],
    fn(Complex<T>, Complex<T>, T, T) -> Result<Complex<T>, Error> => [ellipsometry::pseudo_dielectric::<T>],
    fn(Polarization, T, Layer<T>, Complex<T>, T, T) -> Result<Complex<T>, Error> => [film::film_reflection::<T>, film::film_transmission::<T>],
    fn(Polarization, T, Layer<T>, Complex<T>, T, T) -> Result<T, Error> => [film_reflectance::<T>, film_transmittance::<T>],
    fn(T, Layer<T>, T, T) -> Result<Complex<T>, Error> => [film::film_phase_thickness::<T>],
    fn(T, T, T, T, T) -> Result<T, Error> => [film::film_extremum_wavelength::<T>, film::film_thickness_from_fringes::<T>, incoherent::cascade_transmittance::<T>],
    fn(Polarization, T, &[Layer<T>], T, T, T) -> Result<T, Error> => [incoherent::incoherent_stack_reflectance::<T>, incoherent::incoherent_stack_transmittance::<T>, incoherent::incoherent_stack_absorptance::<T>],
    fn(Layer<T>, T, T) -> Result<T, Error> => [incoherent::internal_transmittance::<T>],
    fn(T, T, T, T, T, T) -> Result<T, Error> => [incoherent::cascade_reflectance::<T>],
    fn(Polarization, T, Layer<T>, T, T, T) -> Result<T, Error> => [incoherent::slab_reflectance::<T>, incoherent::slab_transmittance::<T>],
    fn(Complex<T>, T) -> Result<Complex<T>, Error> => [interface::normal_index::<T>],
    fn(Polarization, Complex<T>, Complex<T>, T) -> Result<Complex<T>, Error> => [fresnel_reflection::<T>, fresnel_transmission::<T>],
    fn(Polarization, Complex<T>, Complex<T>, T) -> Result<T, Error> => [interface_reflectance::<T>, interface_transmittance::<T>],
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, usize) -> Result<T, Error> => [stack::stack_layer_absorptance::<T>],
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, &mut [T]) -> Result<(), Error> => [stack::stack_layer_absorptances::<T>],
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T, usize, T) -> Result<T, Error> => [stack::stack_flux_at::<T>, stack::stack_absorption_density::<T>],
    fn(T, T, u32, T, T) -> Result<T, Error> => [quarterwave::bragg_reflectance::<T>],
    fn(Polarization, Complex<T>, Complex<T>, T, T, T) -> Result<Complex<T>, Error> => [interface::rough_reflection::<T>, interface::debye_waller_reflection::<T>, interface::rough_transmission::<T>],
    fn(Polarization, Complex<T>, Complex<T>, T, T, T) -> Result<T, Error> => [interface::rough_interface_reflectance::<T>],
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<Complex<T>, Error> => [stack::stack_reflection::<T>, stack::stack_transmission::<T>],
    fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<T, Error> => [stack::stack_reflectance::<T>, stack::stack_transmittance::<T>, stack::stack_absorptance::<T>],
    fn(T, T, T) -> Result<[T; 2], Error> => [angles::tir_phase_shifts::<T>],
    fn(T, T, T, T) -> Result<T, Error> => [angles::penetration_depth::<T>],
}

#[test]
fn all_spec_signatures_in_both_precisions() {
    signatures::<f64>();
    signatures::<f32>();
    assert_eq!(ricemath_thinfilm::VERSION, env!("CARGO_PKG_VERSION"));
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
fn input_boundaries_and_error_order_in_both_precisions() {
    invalid_angles::<f64>();
    invalid_angles::<f32>();
    for xi in [
        f64::from_bits(1.5_f64.to_bits() - 1),
        1.5,
        f64::from_bits(1.5_f64.to_bits() + 1),
    ] {
        let q = interface::normal_index(Complex::real(1.5_f64), xi).unwrap();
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

fn invalid_angles<T: Float>() {
    for bad in [
        T::ZERO,
        -T::ZERO,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ] {
        for error in [
            brewster_angle(bad, T::NAN),
            critical_angle(bad, T::NAN),
            refraction_angle(bad, T::NAN, T::NAN),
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
}

fn normal_index_doc() -> &'static str {
    include_str!("../src/interface.rs")
        .split_once("pub fn normal_index")
        .unwrap()
        .0
        .rsplit_once("/// The normal index")
        .unwrap()
        .1
}

#[test]
fn finding_fresh_inventory_covers_specs() {
    let fresh = include_str!("sverif/generated/fresh_points.tsv");
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        let functions = text
            .split("functions: [")
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap();
        for name in functions.split(", ") {
            assert!(
                fresh
                    .lines()
                    .any(|row| row.split('\t').next() == Some(name)),
                "missing fresh function: {name}"
            );
        }
    }
}

#[test]
fn finding_fresh_second_route() {
    let header = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .nth(1)
        .unwrap();
    assert!(header.split('\t').any(|column| column == "s"));
}
