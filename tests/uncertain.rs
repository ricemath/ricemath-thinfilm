//! Checked uncertainty types, covariance propagation and the scalar optical API.
#[cfg(test)]
mod common;

use ricemath_thinfilm::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn measured_contract_and_display() -> Result<(), UncertainError> {
    let m = Measured::new(f64::NAN, 0.2)?;
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev().to_bits(), 0.2_f64.to_bits());
    for u in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, u),
            Err(num_core::measured::UncertainError::BadStdDev { input: "" })
        ));
    }
    let exact = Measured::exact(2.0_f32);
    assert_eq!(exact.std_dev().to_bits(), 0.0_f32.to_bits());
    let result = Uncertain {
        value: 1.0,
        std_dev: 0.2,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "incident",
        }),
    };
    assert_eq!(
        result.to_string(),
        "1 +/- 0.2 (warning: near_limit: incident)"
    );
    Ok(())
}

use ricemath_thinfilm::uncertain::*;
use ricemath_thinfilm::{Complex, Float, Polarization};

fn reference<const N: usize>(text: &str) -> Result<[f64; N], Box<dyn core::error::Error>> {
    text.split(';')
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "reference dimension".into())
}
fn matrix<const N: usize>(rho: f64) -> [[f64; N]; N] {
    core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { rho }))
}
fn verify<const N: usize>(
    got: Propagated<f64, N>,
    expected: &str,
    sd: f64,
) -> Result<(), Box<dyn core::error::Error>> {
    for (actual, expected) in got.gradient.into_iter().zip(reference::<N>(expected)?) {
        assert!(
            (actual - expected).abs() <= 1e-9 * expected.abs().max(1e-20),
            "slope {actual} != {expected}"
        );
    }
    assert!(
        (got.output.std_dev - sd).abs() <= 1e-9 * sd.abs().max(1e-20),
        "std_dev {} != {sd}",
        got.output.std_dev
    );
    Ok(())
}

// One replayed row of the reference table.
#[derive(Clone, Copy)]
struct Row<'a> {
    name: &'a str,
    component: &'a str,
    pol: Polarization,
    values: &'a str,
    u: &'a str,
    rho: f64,
    gradient: &'a str,
    sd: f64,
}
type Replay = Result<bool, Box<dyn core::error::Error>>;
macro_rules! scalar {
    ($r:ident, $f:ident, $n:literal) => {
        verify(
            $f(
                reference::<$n>($r.values)?,
                reference::<$n>($r.u)?,
                Some(matrix::<$n>($r.rho)),
            )?,
            $r.gradient,
            $r.sd,
        )?
    };
    ($r:ident, $f:ident, $n:literal, pol) => {
        verify(
            $f(
                $r.pol,
                reference::<$n>($r.values)?,
                reference::<$n>($r.u)?,
                Some(matrix::<$n>($r.rho)),
            )?,
            $r.gradient,
            $r.sd,
        )?
    };
}
macro_rules! complex {
    ($r:ident, $f:ident, $n:literal $(, $p:ident)?) => {{
        let x = $f($($r.$p,)? reference::<$n>($r.values)?, reference::<$n>($r.u)?, Some(matrix::<$n>($r.rho)))?;
        verify(if $r.component == "0" { x.re? } else { x.im? }, $r.gradient, $r.sd)?;
    }};
}
fn replay_basic(r: &Row<'_>) -> Replay {
    let Row {
        name,
        component,
        values,
        u,
        rho,
        gradient,
        sd,
        ..
    } = *r;
    match name {
        "brewster_angle" => scalar!(r, brewster_angle_propagate, 2),
        "critical_angle" => scalar!(r, critical_angle_propagate, 2),
        "refraction_angle" => scalar!(r, refraction_angle_propagate, 3),
        "tir_phase_difference" => scalar!(r, tir_phase_difference_propagate, 3),
        "penetration_depth" => scalar!(r, penetration_depth_propagate, 4),
        "tir_phase_shifts" => {
            let x =
                tir_phase_shifts_propagate(reference(values)?, reference(u)?, Some(matrix(rho)))?;
            verify(if component == "0" { x.s? } else { x.p? }, gradient, sd)?;
        }
        "normal_index" => complex!(r, normal_index_propagate, 3),
        "fresnel_reflection" => complex!(r, fresnel_reflection_propagate, 5, pol),
        "fresnel_transmission" => complex!(r, fresnel_transmission_propagate, 5, pol),
        "interface_reflectance" => scalar!(r, interface_reflectance_propagate, 5, pol),
        "interface_transmittance" => scalar!(r, interface_transmittance_propagate, 5, pol),
        "rough_reflection" => complex!(r, rough_reflection_propagate, 7, pol),
        "debye_waller_reflection" => complex!(r, debye_waller_reflection_propagate, 7, pol),
        "rough_transmission" => complex!(r, rough_transmission_propagate, 7, pol),
        "rough_interface_reflectance" => scalar!(r, rough_interface_reflectance_propagate, 7, pol),
        _ => return Ok(false),
    }
    Ok(true)
}
fn replay_film(r: &Row<'_>) -> Replay {
    let Row {
        name,
        component,
        values,
        u,
        rho,
        gradient,
        sd,
        ..
    } = *r;
    match name {
        "film_reflection" => complex!(r, film_reflection_propagate, 8, pol),
        "film_transmission" => complex!(r, film_transmission_propagate, 8, pol),
        "film_reflectance" => scalar!(r, film_reflectance_propagate, 8, pol),
        "film_transmittance" => scalar!(r, film_transmittance_propagate, 8, pol),
        "film_phase_thickness" => complex!(r, film_phase_thickness_propagate, 6),
        "film_extremum_wavelength" => verify(
            film_extremum_wavelength_propagate(
                reference::<4>(values)?,
                reference::<4>(u)?,
                4.0,
                Some(matrix::<4>(rho)),
            )?,
            gradient,
            sd,
        )?,
        "film_thickness_from_fringes" => scalar!(r, film_thickness_from_fringes_propagate, 5),
        "internal_transmittance" => scalar!(r, internal_transmittance_propagate, 5),
        "cascade_reflectance" => scalar!(r, cascade_reflectance_propagate, 6),
        "cascade_transmittance" => scalar!(r, cascade_transmittance_propagate, 5),
        "slab_reflectance" => scalar!(r, slab_reflectance_propagate, 7, pol),
        "slab_transmittance" => scalar!(r, slab_transmittance_propagate, 7, pol),
        "quarter_wave_thickness" => scalar!(r, quarter_wave_thickness_propagate, 3),
        "bragg_reflectance" => verify(
            bragg_reflectance_propagate(
                4,
                reference::<4>(values)?,
                reference::<4>(u)?,
                Some(matrix::<4>(rho)),
            )?,
            gradient,
            sd,
        )?,
        "ideal_ar_index" => scalar!(r, ideal_ar_index_propagate, 2),
        "quarter_wave_ar_reflectance" => scalar!(r, quarter_wave_ar_reflectance_propagate, 3),
        "bragg_bandwidth" => scalar!(r, bragg_bandwidth_propagate, 2),
        "v_coat_thicknesses" => {
            let x =
                v_coat_thicknesses_propagate(reference(values)?, reference(u)?, Some(matrix(rho)))?;
            verify(
                if component == "0" { x.outer? } else { x.inner? },
                gradient,
                sd,
            )?;
        }
        "rho_from_angles" => complex!(r, rho_from_angles_propagate, 2),
        "pseudo_dielectric" => complex!(r, pseudo_dielectric_propagate, 6),
        "pseudo_dielectric_from_angles" => {
            complex!(r, pseudo_dielectric_from_angles_propagate, 4);
        }
        "ellipsometric_nsc" => {
            let x =
                ellipsometric_nsc_propagate(reference(values)?, reference(u)?, Some(matrix(rho)))?;
            let k: usize = component.parse()?;
            verify(x[k]?, gradient, sd)?;
        }
        "ellipsometric_angles" => {
            let x = ellipsometric_angles_propagate(
                reference(values)?,
                reference(u)?,
                Some(matrix(rho)),
            )?;
            let k: usize = component.parse()?;
            verify(x[k]?, gradient, sd)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
#[test]
fn mpmath_reference_replay() -> Result<(), Box<dyn core::error::Error>> {
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let [name, component, pol, values, u, rho, gradient, sd] = row
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "reference columns")?;
        let pol = if pol == "S" {
            Polarization::S
        } else {
            Polarization::P
        };
        let r = Row {
            name,
            component,
            pol,
            values,
            u,
            rho: rho.parse()?,
            gradient,
            sd: sd.parse()?,
        };
        if !replay_basic(&r)? && !replay_film(&r)? {
            return Err("unknown reference function".into());
        }
    }
    Ok(())
}

#[test]
fn correlations_and_invalid_inputs() -> Result<(), UncertainError> {
    let v = [1.0, 1.5];
    for r in [
        [[1.0, 0.2], [0.3, 1.0]],
        [[0.9, 0.0], [0.0, 1.0]],
        [[1.0, 1.1], [1.1, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            brewster_angle_propagate(v, [0.01; 2], Some(r)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let r = [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]];
    assert!(matches!(
        refraction_angle_propagate([1.0, 1.5, 0.3], [0.01; 3], Some(r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    for rho in [-1.0, 1.0] {
        let got = brewster_angle_propagate(v, [0.01; 2], Some(matrix(rho)))?;
        let [a, b] = got.gradient;
        assert!((got.output.std_dev - (a + rho * b).abs() * 0.01).abs() < 1e-15);
    }
    let got = brewster_angle_propagate(v, [0.01, 0.015], Some(matrix(1.0)))?;
    assert!(got.output.std_dev < 1e-16);
    for bad in [-0.01, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            brewster_angle_propagate(v, [0.0, bad], None),
            Err(UncertainError::BadStdDev {
                input: "transmitted"
            })
        ));
    }
    assert!(matches!(
        brewster_angle_u(Measured::exact(-1.0), Measured::exact(1.5)),
        Err(UncertainError::Plain(_))
    ));
    Ok(())
}

#[test]
fn no_slope_exact_inputs_and_active_inputs() -> Result<(), UncertainError> {
    let n = Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.0));
    let q = normal_index_u(n, Measured::exact(1.5))?;
    assert_eq!(
        q.re.map_err(UncertainError::from)?.std_dev.to_bits(),
        0.0_f64.to_bits()
    );
    assert!(normal_index_propagate([1.5, 0.0, 1.5], [0.0; 3], None).is_err());
    assert!(normal_index_u(n, Measured::new(1.5, 0.001)?).is_err());
    let x = refraction_angle_u(
        Measured::exact(2.0),
        Measured::exact(1.0),
        Measured::exact(core::f64::consts::FRAC_PI_6),
    )?;
    assert_eq!(x.std_dev.to_bits(), 0.0_f64.to_bits());
    let inside = refraction_angle_u(
        Measured::exact(2.0),
        Measured::exact(1.0),
        Measured::new(core::f64::consts::FRAC_PI_6 - 1e-5, 1e-4)?,
    )?;
    assert!(inside.warning.is_some());
    Ok(())
}

fn nominal_case_0<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let a = brewster_angle_u(m(1.0, sd)?, m(1.5, sd)?)?;
        let b = ricemath_thinfilm::angles::brewster_angle(x(1.0), x(1.5))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    Ok(())
}
fn nominal_case_1<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let a = critical_angle_u(m(1.5, sd)?, m(1.0, sd)?)?;
        let b = ricemath_thinfilm::angles::critical_angle(x(1.5), x(1.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    Ok(())
}
fn nominal_case_2<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let a = refraction_angle_u(m(1.0, sd)?, m(1.5, sd)?, m(0.3, sd)?)?;
        let b = ricemath_thinfilm::angles::refraction_angle(x(1.0), x(1.5), x(0.3))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    Ok(())
}
fn nominal_case_3<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let a = tir_phase_difference_u(m(1.5, sd)?, m(1.0, sd)?, m(1.0, sd)?)?;
        let b = ricemath_thinfilm::angles::tir_phase_difference(x(1.5), x(1.0), x(1.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    Ok(())
}
fn nominal_case_4<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let a = penetration_depth_u(m(1.5, sd)?, m(1.0, sd)?, m(1.0, sd)?, m(550.0, sd)?)?;
        let b = ricemath_thinfilm::angles::penetration_depth(x(1.5), x(1.0), x(1.0), x(550.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    Ok(())
}
fn nominal_case_5<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    for sd in [0.0, 0.001] {
        let got = tir_phase_shifts_u(m(1.5, sd)?, m(1.0, sd)?, m(1.0, sd)?)?;
        let plain = ricemath_thinfilm::angles::tir_phase_shifts(x(1.5), x(1.0), x(1.0))?;
        for (got, plain) in [got.s, got.p].into_iter().zip(plain) {
            let got = got?;
            assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
            if sd <= 0.0 {
                assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
            }
        }
    }
    Ok(())
}
fn nominal_case_6<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for _pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = normal_index_u(measured(1.5, 0.1, sd)?, m(0.3, sd)?)?;
            let plain =
                ricemath_thinfilm::interface::normal_index(Complex::new(x(1.5), x(0.1)), x(0.3))?;
            for (got, plain) in [got.re, got.im].into_iter().zip([plain.re, plain.im]) {
                let got = got?;
                assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
                if sd <= 0.0 {
                    assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
    Ok(())
}
fn nominal_case_7<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = fresnel_reflection_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::fresnel_reflection(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
            )?;
            for (got, plain) in [got.re, got.im].into_iter().zip([plain.re, plain.im]) {
                let got = got?;
                assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
                if sd <= 0.0 {
                    assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
    Ok(())
}
fn nominal_case_8<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = fresnel_transmission_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::fresnel_transmission(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
            )?;
            for (got, plain) in [got.re, got.im].into_iter().zip([plain.re, plain.im]) {
                let got = got?;
                assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
                if sd <= 0.0 {
                    assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
    Ok(())
}
fn nominal_case_9<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = interface_reflectance_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::interface_reflectance(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
            )?;
            assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
            if sd <= 0.0 {
                assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
            }
        }
    }
    Ok(())
}
fn nominal_case_10<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = interface_transmittance_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::interface_transmittance(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
            )?;
            assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
            if sd <= 0.0 {
                assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
            }
        }
    }
    Ok(())
}
fn nominal_case_11<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = rough_reflection_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
                m(550.0, sd)?,
                m(2.0, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::rough_reflection(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
                x(550.0),
                x(2.0),
            )?;
            for (got, plain) in [got.re, got.im].into_iter().zip([plain.re, plain.im]) {
                let got = got?;
                assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
                if sd <= 0.0 {
                    assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
    Ok(())
}
fn nominal_case_12<T: Float>() -> Result<(), UncertainError> {
    let x = |v| T::from_f64(v);
    let m = |v, u| Measured::new(x(v), x(u));
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
        for sd in [0.0, 0.001] {
            let got = debye_waller_reflection_u(
                pol,
                measured(1.0, 0.01, sd)?,
                measured(1.5, 0.1, sd)?,
                m(0.3, sd)?,
                m(550.0, sd)?,
                m(2.0, sd)?,
            )?;
            let plain = ricemath_thinfilm::interface::debye_waller_reflection(
                pol,
                Complex::new(x(1.0), x(0.01)),
                Complex::new(x(1.5), x(0.1)),
                x(0.3),
                x(550.0),
                x(2.0),
            )?;
            for (got, plain) in [got.re, got.im].into_iter().zip([plain.re, plain.im]) {
                let got = got?;
                assert_eq!(got.value.to_f64().to_bits(), plain.to_f64().to_bits());
                if sd <= 0.0 {
                    assert_eq!(got.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
    Ok(())
}
fn nominal_bits<T: Float>() -> Result<(), UncertainError> {
    nominal_case_0::<T>()?;
    nominal_case_1::<T>()?;
    nominal_case_2::<T>()?;
    nominal_case_3::<T>()?;
    nominal_case_4::<T>()?;
    nominal_case_5::<T>()?;
    nominal_case_6::<T>()?;
    nominal_case_7::<T>()?;
    nominal_case_8::<T>()?;
    nominal_case_9::<T>()?;
    nominal_case_10::<T>()?;
    nominal_case_11::<T>()?;
    nominal_case_12::<T>()?;
    Ok(())
}
#[test]
fn nominal_bits_and_exact_uncertainty() -> Result<(), UncertainError> {
    nominal_bits::<f32>()?;
    nominal_bits::<f64>()
}

#[test]
fn each_input_limit_warns() -> Result<(), UncertainError> {
    for i in 0..2 {
        let mut u = [0.0; 2];
        *u.get_mut(i).ok_or(UncertainError::BadStdDev {
            input: "test index",
        })? = 1.0;
        assert!(
            brewster_angle_propagate([1.0, 1.5], u, None)?
                .output
                .warning
                .is_some()
        );
        assert!(
            critical_angle_propagate([1.5, 1.0], u, None)?
                .output
                .warning
                .is_some()
        );
    }
    for i in 0..4 {
        let u = core::array::from_fn(|j| if i == j { 300.0 } else { 0.0 });
        assert!(
            penetration_depth_propagate([1.5, 1.0, 1.0, 550.0], u, None)?
                .output
                .warning
                .is_some()
        );
    }
    for i in 0..7 {
        let u = core::array::from_fn(|j| {
            if i == j {
                if i == 4 { 0.001 } else { 300.0 }
            } else {
                0.0
            }
        });
        let got = rough_reflection_propagate(
            Polarization::S,
            [1.0, 0.01, 1.5, 0.1, 0.0, 550.0, 2.0],
            u,
            None,
        )?;
        assert!(got.re?.output.warning.is_some());
    }
    let grazing = refraction_angle_propagate(
        [1.0, 1.5, core::f64::consts::FRAC_PI_2 - 0.001],
        [0.0, 0.0, 0.01],
        None,
    )?;
    assert!(grazing.output.warning.is_some());
    Ok(())
}

// Deterministic bounded, zero-mean samples with unit variance; no dependency or timing gate.
fn draw(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (f64::from(*seed) / f64::from(u32::MAX) - 0.5) * 12.0_f64.sqrt()
}
#[test]
fn monte_carlo_five_functions_and_correlated_inputs() -> Result<(), UncertainError> {
    use ricemath_thinfilm::angles;
    let measured = [
        brewster_angle_propagate([1.0, 1.5], [0.0001; 2], None)?
            .output
            .std_dev,
        critical_angle_propagate([1.5, 1.0], [0.0001; 2], None)?
            .output
            .std_dev,
        refraction_angle_propagate([1.0, 1.5, 0.3], [0.0001; 3], None)?
            .output
            .std_dev,
        tir_phase_difference_propagate([1.5, 1.0, 1.0], [0.0001; 3], None)?
            .output
            .std_dev,
        penetration_depth_propagate([1.5, 1.0, 1.0, 550.0], [0.0001; 4], None)?
            .output
            .std_dev,
        brewster_angle_propagate([1.0, 1.5], [0.0001; 2], Some(matrix(0.6)))?
            .output
            .std_dev,
    ];
    let mut seed = 7_u32;
    let mut means = [0.0; 6];
    let mut sums = [0.0; 6];
    for count in 1..=30_000 {
        let [a, b, c, d] = core::array::from_fn(|_| draw(&mut seed) * 0.0001);
        let values = [
            angles::brewster_angle(1.0 + a, 1.5 + b)?,
            angles::critical_angle(1.5 + a, 1.0 + b)?,
            angles::refraction_angle(1.0 + a, 1.5 + b, 0.3 + c)?,
            angles::tir_phase_difference(1.5 + a, 1.0 + b, 1.0 + c)?,
            angles::penetration_depth(1.5 + a, 1.0 + b, 1.0 + c, 550.0 + d)?,
            angles::brewster_angle(1.0 + a, 1.5 + 0.6 * a + 0.8 * b)?,
        ];
        for ((mean, sum), value) in means.iter_mut().zip(&mut sums).zip(values) {
            let delta = value - *mean;
            *mean += delta / f64::from(count);
            *sum += delta * (value - *mean);
        }
    }
    for (predicted, sum) in measured.into_iter().zip(sums) {
        let observed = (sum / 29_999.0).sqrt();
        assert!(
            predicted >= 0.99 * observed && predicted <= 1.02 * observed,
            "{predicted} vs {observed}"
        );
    }
    Ok(())
}

#[test]
fn representation_seams_and_roughness_corner() -> Result<(), UncertainError> {
    // Both Smith-division branches and both normal-root regimes retain analytic gradients.
    for xi in [0.3, 1.499, 1.501] {
        let values = [1.5, 0.0, xi];
        let got = normal_index_propagate(values, [0.0001, 0.0, 0.0001], None)?;
        assert!(got.re?.output.std_dev.is_finite());
        assert!(got.im?.output.std_dev.is_finite());
    }
    for roughness in [0.0, 0.0001] {
        let v = [1.0, 0.01, 1.5, 0.1, 0.3, 550.0, roughness];
        let u = [0.0001, 0.0001, 0.0001, 0.0001, 0.0001, 0.001, 0.001];
        let linked = rough_reflection_propagate(Polarization::P, v, u, Some(matrix(0.4)))?;
        assert!(linked.re?.output.warning.is_some());
        assert!(linked.im?.output.warning.is_some());
    }
    Ok(())
}

#[test]
fn part2_bits_exact_inputs_and_near_limit() -> Result<(), UncertainError> {
    use ricemath_thinfilm::{Layer, film, incoherent, interface};
    let p = Polarization::P;
    for sd in [0.0, 1e-4] {
        let m = |v: f64| Measured::new(v, sd);
        let layer = Layer::new_u(Complex::new_u(m(1.4)?, m(0.01)?), m(100.0)?);
        let sub = Complex::new_u(m(1.5)?, m(0.1)?);
        let plain_layer = Layer::new(Complex::new(1.4, 0.01), 100.0);
        let plain_sub = Complex::new(1.5, 0.1);
        let r = film_reflectance_u(p, m(1.1)?, layer, sub, m(550.0)?, m(0.3)?)?;
        let want = film::film_reflectance(p, 1.1_f64, plain_layer, plain_sub, 550.0, 0.3)?;
        assert_eq!(r.value.to_bits(), want.to_bits());
        let t = film_transmittance_u(p, m(1.1)?, layer, sub, m(550.0)?, m(0.3)?)?;
        let want = film::film_transmittance(p, 1.1_f64, plain_layer, plain_sub, 550.0, 0.3)?;
        assert_eq!(t.value.to_bits(), want.to_bits());
        let c = cascade_reflectance_u(m(0.04)?, m(0.96)?, m(0.04)?, m(0.96)?, m(0.04)?, m(0.9)?)?;
        let want = incoherent::cascade_reflectance(0.04_f64, 0.96, 0.04, 0.96, 0.04, 0.9)?;
        assert_eq!(c.value.to_bits(), want.to_bits());
        let s = slab_reflectance_u(p, m(1.1)?, layer, m(1.0)?, m(550.0)?, m(0.3)?)?;
        let want = incoherent::slab_reflectance(p, 1.1_f64, plain_layer, 1.0, 550.0, 0.3)?;
        assert_eq!(s.value.to_bits(), want.to_bits());
        let inc = Complex::new_u(m(1.1)?, m(0.0)?);
        let w = rough_interface_reflectance_u(p, inc, sub, m(0.3)?, m(550.0)?, m(2.0)?)?;
        let plain_inc = Complex::new(1.1, 0.0);
        let want =
            interface::rough_interface_reflectance(p, plain_inc, plain_sub, 0.3_f64, 550.0, 2.0)?;
        assert_eq!(w.value.to_bits(), want.to_bits());
        if sd == 0.0 {
            for x in [r, t, c, s, w] {
                assert_eq!(x.std_dev.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
    // near_limit: a cascade input within 2 sd of 1, and a thickness within 2 sd of 0.
    let m = |v: f64, u: f64| Measured::new(v, u);
    let e = m(0.04, 0.0)?;
    let c = cascade_transmittance_u(m(0.96, 0.0)?, e, e, m(0.96, 0.0)?, m(0.99, 0.01)?)?;
    assert!(c.warning.is_some());
    let index = Complex::new_u(m(1.5, 0.0)?, m(0.01, 0.0)?);
    let layer = Layer::new_u(index, m(0.001, 0.01)?);
    let i = internal_transmittance_u(layer, m(0.2, 0.0)?, m(550.0, 0.0)?)?;
    assert!(i.warning.is_some());
    let x = film_extremum_wavelength_u(
        m(1.0, 0.0)?,
        m(1.01, 0.01)?,
        m(275.0, 0.0)?,
        m(1.5, 0.0)?,
        4.0,
    )?;
    assert!(x.warning.is_some());
    Ok(())
}

#[test]
fn part3_bits_exact_inputs_and_near_limit() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_thinfilm::{Layer, ellipsometry, incoherent, quarterwave};
    let m = Measured::<f64>::exact;
    let slab = Layer::new_u(Complex::new_u(m(1.5), m(0.001)), m(1000.0));
    let t = slab_transmittance_u(Polarization::P, m(1.0), slab, m(1.0), m(550.0), m(0.3))?;
    let plain = incoherent::slab_transmittance(
        Polarization::P,
        1.0_f64,
        Layer::new(Complex::new(1.5, 0.001), 1000.0),
        1.0_f64,
        550.0,
        0.3,
    )?;
    assert_eq!(t.value.to_bits(), plain.to_bits());
    assert_eq!(t.std_dev.to_bits(), 0.0_f64.to_bits());
    let q = quarter_wave_thickness_u(m(2.0), m(550.0), m(0.4))?;
    assert_eq!(
        q.value.to_bits(),
        quarterwave::quarter_wave_thickness(2.0_f64, 550.0, 0.4)?.to_bits()
    );
    let b = bragg_reflectance_u(m(2.3), m(1.45), 0, m(1.0), m(1.52))?;
    assert_eq!(
        b.value.to_bits(),
        quarterwave::bragg_reflectance(2.3_f64, 1.45, 0, 1.0, 1.52)?.to_bits()
    );
    let r = rho_from_angles_u(m(0.5), m(1.0))?;
    assert_eq!(
        r.re?.value.to_bits(),
        ellipsometry::rho_from_angles(0.5_f64, 1.0)?.re.to_bits()
    );
    // near_limit: thickness input within two standard deviations of zero; index near the tangential index.
    let w = quarter_wave_thickness_u(
        Measured::new(2.0, 0.01)?,
        Measured::new(550.0, 1.0)?,
        Measured::new(1.99, 0.01)?,
    )?;
    assert!(w.warning.is_some());
    let w = ideal_ar_index_u(Measured::new(1.0, 0.6)?, m(2.25))?;
    assert_eq!(w.warning.map(|x| x.input), Some("ambient"));
    // Corner of the bandwidth at equal indices: at least 0.99 of a fixed-seed Monte Carlo deviation.
    let (su, sd_in) = (0.01, 0.01_f64);
    let c = bragg_bandwidth_u(Measured::new(1.8, su)?, Measured::new(1.8, sd_in)?)?;
    assert!(c.warning.is_some());
    let mut seed = 11_u32;
    let (mut mean, mut sum) = (0.0, 0.0);
    for count in 1..=30_000 {
        let (a, b) = (draw(&mut seed) * su, draw(&mut seed) * sd_in);
        let v = quarterwave::bragg_bandwidth(1.8 + a, 1.8 + b)?;
        let delta = v - mean;
        mean += delta / f64::from(count);
        sum += delta * (v - mean);
    }
    assert!(c.std_dev >= 0.99 * (sum / 29_999.0).sqrt());
    // Invalid standard deviation names itself; a V coat at the all-equal point is unavailable.
    assert!(bragg_bandwidth_propagate([2.0, 1.0], [-1.0, 0.0], None).is_err());
    let flat = v_coat_thicknesses_u(Measured::new(1.5, 0.01)?, m(1.5), m(1.5), m(1.5), m(550.0));
    assert!(matches!(flat, Err(UncertainError::Unavailable(_))));
    let exact = v_coat_thicknesses_u(m(1.5), m(1.5), m(1.5), m(1.5), m(550.0))?;
    assert_eq!(exact.outer?.std_dev.to_bits(), 0.0_f64.to_bits());
    Ok(())
}

/// Monte Carlo check of `ellipsometric_angles_propagate`: the psi standard deviation of 20000
/// draws of the four real inputs agrees with the propagated one within 3 percent.
#[test]
fn ellipsometric_angles_monte_carlo_psi() -> Result<(), UncertainError> {
    use ricemath_thinfilm::{Complex, uncertain::ellipsometric_angles_propagate};
    const N: u32 = 20_000;
    let values = [-0.2_f64, 0.1, -0.4, 0.05];
    let sd = [0.002_f64, 0.002, 0.002, 0.002];
    let [psi, _] = ellipsometric_angles_propagate(values, sd, None)?;
    let propagated = psi?.output.std_dev;
    // Deterministic LCG and Box-Muller; no external crate.
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut uniform = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // 24 high bits of the state: exact in f64.
        (f64::from((state >> 40) as u32) + 0.5) / f64::from(1_u32 << 24)
    };
    let (mut sum, mut sum_sq) = (0.0_f64, 0.0_f64);
    for _ in 0..N {
        let mut x = [0.0_f64; 4];
        for k in 0..4 {
            let (u1, u2) = (uniform(), uniform());
            let z = (-2.0 * u1.ln()).sqrt() * (core::f64::consts::TAU * u2).cos();
            x[k] = values[k] + sd[k] * z;
        }
        let angles = ricemath_thinfilm::ellipsometry::ellipsometric_angles(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3]),
        )?;
        sum += angles[0];
        sum_sq += angles[0] * angles[0];
    }
    let mean = sum / f64::from(N);
    let monte_carlo = (sum_sq / f64::from(N) - mean * mean).sqrt();
    assert!(
        (monte_carlo - propagated).abs() <= 0.03 * propagated,
        "monte carlo {monte_carlo} vs propagated {propagated}"
    );
    Ok(())
}
