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
            Err(UncertainError::BadStdDev { input: "" })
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
        let rho = rho.parse()?;
        let sd = sd.parse()?;
        macro_rules! scalar {
            ($f:ident, $n:literal) => {
                verify(
                    $f(
                        reference::<$n>(values)?,
                        reference::<$n>(u)?,
                        Some(matrix::<$n>(rho)),
                    )?,
                    gradient,
                    sd,
                )?
            };
            ($f:ident, $n:literal, pol) => {
                verify(
                    $f(
                        pol,
                        reference::<$n>(values)?,
                        reference::<$n>(u)?,
                        Some(matrix::<$n>(rho)),
                    )?,
                    gradient,
                    sd,
                )?
            };
        }
        macro_rules! complex {
            ($f:ident, $n:literal $(, $p:ident)?) => {{
                let x = $f($($p,)? reference::<$n>(values)?, reference::<$n>(u)?, Some(matrix::<$n>(rho)))?;
                verify(if component == "0" { x.re? } else { x.im? }, gradient, sd)?;
            }};
        }
        match name {
            "brewster_angle" => scalar!(brewster_angle_propagate, 2),
            "critical_angle" => scalar!(critical_angle_propagate, 2),
            "refraction_angle" => scalar!(refraction_angle_propagate, 3),
            "tir_phase_difference" => scalar!(tir_phase_difference_propagate, 3),
            "penetration_depth" => scalar!(penetration_depth_propagate, 4),
            "tir_phase_shifts" => {
                let x = tir_phase_shifts_propagate(
                    reference(values)?,
                    reference(u)?,
                    Some(matrix(rho)),
                )?;
                verify(if component == "0" { x.s? } else { x.p? }, gradient, sd)?;
            }
            "normal_index" => complex!(normal_index_propagate, 3),
            "fresnel_reflection" => complex!(fresnel_reflection_propagate, 5, pol),
            "fresnel_transmission" => complex!(fresnel_transmission_propagate, 5, pol),
            "interface_reflectance" => scalar!(interface_reflectance_propagate, 5, pol),
            "interface_transmittance" => scalar!(interface_transmittance_propagate, 5, pol),
            "rough_reflection" => complex!(rough_reflection_propagate, 7, pol),
            "debye_waller_reflection" => complex!(debye_waller_reflection_propagate, 7, pol),
            _ => return Err("unknown reference function".into()),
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
    let n = Complex::new_u(Measured::exact(1.5), Measured::exact(0.0));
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

fn nominal_bits<T: Float>() -> Result<(), UncertainError> {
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
    for sd in [0.0, 0.001] {
        let a = critical_angle_u(m(1.5, sd)?, m(1.0, sd)?)?;
        let b = ricemath_thinfilm::angles::critical_angle(x(1.5), x(1.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    for sd in [0.0, 0.001] {
        let a = refraction_angle_u(m(1.0, sd)?, m(1.5, sd)?, m(0.3, sd)?)?;
        let b = ricemath_thinfilm::angles::refraction_angle(x(1.0), x(1.5), x(0.3))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    for sd in [0.0, 0.001] {
        let a = tir_phase_difference_u(m(1.5, sd)?, m(1.0, sd)?, m(1.0, sd)?)?;
        let b = ricemath_thinfilm::angles::tir_phase_difference(x(1.5), x(1.0), x(1.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
    for sd in [0.0, 0.001] {
        let a = penetration_depth_u(m(1.5, sd)?, m(1.0, sd)?, m(1.0, sd)?, m(550.0, sd)?)?;
        let b = ricemath_thinfilm::angles::penetration_depth(x(1.5), x(1.0), x(1.0), x(550.0))?;
        assert_eq!(a.value.to_f64().to_bits(), b.to_f64().to_bits());
        if sd <= 0.0 {
            assert_eq!(a.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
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
    let measured = |re, im, sd| -> Result<Complex<Measured<T>>, UncertainError> {
        Ok(Complex::new_u(m(re, sd)?, m(im, sd)?))
    };
    for pol in [Polarization::S, Polarization::P] {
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
#[test]
fn nominal_bits_and_exact_uncertainty() -> Result<(), UncertainError> {
    nominal_bits::<f32>()?;
    nominal_bits::<f64>()
}
